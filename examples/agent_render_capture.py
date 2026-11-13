"""Capture what a pytatui app actually renders, without a human terminal.

Spawns the app in a pseudo-terminal (POSIX only), captures the escape-code
stream it writes, and returns the visible screen text.  This is the technique
the project's own tests use to assert rendering output; copy it when you need
to verify a frame headlessly.

Usage::

    python examples/agent_render_capture.py
"""

from __future__ import annotations

import os
import re
import sys
import textwrap

APP = """
import pytatui as rt

with rt.Terminal(inline_height=3) as term:
    term.draw(
        lambda frame: frame.render_widget(
            rt.Paragraph.from_string("CAPTURED-FRAME").block(
                rt.Block().bordered()
            ),
            frame.area,
        )
    )
"""

ANSI = re.compile(rb"\x1b\[[0-9;?]*[a-zA-Z]|\x1b\][^\x07]*\x07|\x1b[()][0-9A-B]")


def capture(source: str, rows: int = 24, cols: int = 80, timeout: float = 20.0) -> bytes:
    """Run ``source`` in a child process on a pty and return everything it drew."""
    if os.name != "posix":  # pty is POSIX-only; Windows has no portable pty module
        raise RuntimeError("render capture needs a POSIX pty (Linux/macOS)")
    import fcntl
    import pty
    import select
    import struct
    import termios
    import time

    pid, fd = pty.fork()
    if pid == 0:  # child
        os.environ["TERM"] = "xterm-256color"
        os.environ["PYTHONPATH"] = os.pathsep.join(sys.path)
        os.execv(sys.executable, [sys.executable, "-c", textwrap.dedent(source)])

    # a fresh pty starts at 0x0; give it a real size before the app draws
    fcntl.ioctl(fd, termios.TIOCSWINSZ, struct.pack("HHHH", rows, cols, 0, 0))
    os.set_blocking(fd, False)

    chunks: list[bytes] = []
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        ready, _, _ = select.select([fd], [], [], 0.2)
        if not ready:
            if os.waitpid(pid, os.WNOHANG)[0]:
                break
            continue
        try:
            data = os.read(fd, 65536)
        except OSError:
            break
        if not data:
            break
        chunks.append(data)
        if b"\x1b[6n" in data:  # inline viewport asks the cursor position
            os.write(fd, b"\x1b[20;1R")
    os.close(fd)
    try:
        os.waitpid(pid, 0)
    except ChildProcessError:
        pass
    return b"".join(chunks)


def visible_text(raw: bytes) -> str:
    """Strip ANSI escape sequences so the rendered characters can be asserted."""
    return ANSI.sub(b"", raw).decode("utf-8", errors="replace")


def main() -> None:
    if os.name != "posix":
        print("render capture requires Linux/macOS (no pty on Windows) - skipped")
        return
    drawn = capture(APP)
    text = visible_text(drawn)
    assert "CAPTURED-FRAME" in text, f"frame not captured: {text!r}"
    print("captured frame (ANSI-stripped):")
    for line in text.splitlines():
        if line.strip():
            print("   ", line)
    print("\nOK — the app rendered and the output was captured")


if __name__ == "__main__":
    main()
