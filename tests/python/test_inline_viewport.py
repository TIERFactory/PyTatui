"""tests for the inline viewport of Terminal and AsyncTerminal"""

import os
import sys
import textwrap

import pytest
from pytatui import AsyncTerminal, Terminal

ALT_SCREEN_ON = b"\x1b[?1049h"
ALT_SCREEN_OFF = b"\x1b[?1049l"
CURSOR_REPORT = b"\x1b[6n"

APP = """
    import pytatui as rt

    print("BEFORE-THE-APP")
    with rt.Terminal({height}) as term:
        for _ in range(2):
            term.draw(
                lambda frame: frame.render_widget(
                    rt.Paragraph.from_string("INSIDE-THE-APP"), frame.area
                )
            )
    print("AFTER-THE-APP")
"""

ASYNC_APP = """
    import asyncio
    import pytatui as rt

    async def main():
        async with rt.AsyncTerminal(inline_height=4) as term:
            async for _ in term.events(fps=30):
                term.draw(
                    lambda frame: frame.render_widget(
                        rt.Paragraph.from_string("ASYNC-INLINE"), frame.area
                    )
                )
                break

    asyncio.run(main())
"""

posix_only = pytest.mark.skipif(os.name != "posix", reason="needs a pty")


def pty_termios():
    import select
    import termios

    # macOS sets PENDIN on raw-to-canonical transitions until input is checked.
    select.select([0], [], [], 0)
    return termios.tcgetattr(0)


def assert_pty_termios(expected):
    actual = pty_termios()
    assert actual == expected, f"termios changed: expected {expected!r}, got {actual!r}"


def run_in_pty(
    source: str,
    rows: int = 24,
    cols: int = 80,
    timeout: float = 20.0,
    send_on: bytes | None = None,
) -> bytes:
    """Run source in a child process on a pty and return everything it drew."""
    import fcntl
    import pty
    import select
    import signal
    import struct
    import termios
    import time

    pid, fd = pty.fork()
    if pid == 0:
        os.environ["TERM"] = "xterm-256color"
        os.environ["PYTHONPATH"] = os.pathsep.join(sys.path)
        os.execv(sys.executable, [sys.executable, "-c", textwrap.dedent(source)])

    chunks = []
    reaped = False
    status = 0
    try:
        # A pty starts out 0x0, and a backend with no room to draw in fails
        fcntl.ioctl(fd, termios.TIOCSWINSZ, struct.pack("HHHH", rows, cols, 0, 0))
        os.set_blocking(fd, False)
        sent = False
        deadline = time.monotonic() + timeout
        while time.monotonic() < deadline:
            ready, _, _ = select.select(
                [fd], [], [], max(0, min(0.2, deadline - time.monotonic()))
            )
            if not ready:
                waited, status = os.waitpid(pid, os.WNOHANG)
                if waited:
                    reaped = True
                    break
                continue
            try:
                data = os.read(fd, 65536)
            except OSError:
                break
            if not data:
                break
            chunks.append(data)
            if send_on is not None and not sent and send_on in b"".join(chunks):
                os.write(fd, b"\r")
                sent = True
            if CURSOR_REPORT in data:
                # An inline viewport asks where the cursor is before its first frame
                os.write(fd, b"\x1b[20;1R")

        while not reaped:
            waited, status = os.waitpid(pid, os.WNOHANG)
            if waited:
                reaped = True
                break
            remaining = deadline - time.monotonic()
            if remaining <= 0:
                raise TimeoutError(f"PTY child timed out; output: {b''.join(chunks)!r}")
            time.sleep(min(0.01, remaining))
    finally:
        os.close(fd)
        if not reaped:
            try:
                os.kill(pid, signal.SIGKILL)
            except ProcessLookupError:
                pass
            try:
                os.waitpid(pid, 0)
            except ChildProcessError:
                pass
    if status:
        raise AssertionError(
            f"PTY child failed with exit code {os.waitstatus_to_exitcode(status)}; "
            f"output: {b''.join(chunks)!r}"
        )
    return b"".join(chunks)


class TestInlineHeightArgument:
    def test_terminal_takes_an_inline_height(self) -> None:
        assert "active=false" in repr(Terminal(inline_height=5))

    def test_terminal_still_defaults_to_fullscreen(self) -> None:
        assert "active=false" in repr(Terminal())

    def test_async_terminal_takes_an_inline_height(self) -> None:
        assert "active=False" in repr(AsyncTerminal(inline_height=5))

    def test_the_height_may_be_given_by_position(self) -> None:
        assert repr(Terminal(5)) == repr(Terminal(inline_height=5))


@pytest.fixture(scope="module")
def inline() -> bytes:
    return run_in_pty(APP.format(height="inline_height=5"))


@pytest.fixture(scope="module")
def fullscreen() -> bytes:
    return run_in_pty(APP.format(height=""))


@posix_only
class TestDrawingInline:
    def test_inline_stays_out_of_the_alternate_screen(self, inline: bytes) -> None:
        assert ALT_SCREEN_ON not in inline
        assert ALT_SCREEN_OFF not in inline

    def test_inline_draws_what_it_was_told_to(self, inline: bytes) -> None:
        assert b"INSIDE-THE-APP" in inline

    def test_inline_keeps_what_was_printed_around_it(self, inline: bytes) -> None:
        assert b"BEFORE-THE-APP" in inline
        assert b"AFTER-THE-APP" in inline

    def test_the_default_still_takes_over_the_screen(self, fullscreen: bytes) -> None:
        assert ALT_SCREEN_ON in fullscreen
        assert ALT_SCREEN_OFF in fullscreen

    def test_the_screen_it_took_over_is_given_back(self, fullscreen: bytes) -> None:
        assert fullscreen.index(ALT_SCREEN_ON) < fullscreen.index(ALT_SCREEN_OFF)

    def test_async_terminal_draws_inline_too(self) -> None:
        drawn = run_in_pty(ASYNC_APP)

        assert b"ASYNC-INLINE" in drawn
        assert ALT_SCREEN_ON not in drawn

    def test_saved_frames_are_invalid_after_both_draw_methods(self) -> None:
        output = run_in_pty("""
            import pytatui as rt
            saved = []
            with rt.Terminal() as term:
                term.draw(lambda frame: saved.append(frame))
                term.try_draw(lambda frame: saved.append(frame))
                for frame in saved:
                    try:
                        frame.area
                    except RuntimeError:
                        print("EXPIRED-FRAME")
                    else:
                        raise AssertionError("saved frame was still active")
        """)
        assert output.count(b"EXPIRED-FRAME") == 2

    def test_poll_releases_python_interpreter_lock(self) -> None:
        output = run_in_pty("""
            import threading
            import time
            import pytatui as rt
            observed = []
            with rt.Terminal():
                worker = threading.Thread(target=lambda: (time.sleep(0.05), observed.append(time.monotonic())))
                worker.start()
                rt.poll(300)
                ended = time.monotonic()
                worker.join()
                assert observed[0] < ended
            print("THREAD-RAN")
        """)
        assert b"THREAD-RAN" in output

    def test_fullscreen_restores_cursor_before_returning(self) -> None:
        output = run_in_pty("""
            import pytatui as rt
            with rt.Terminal() as terminal:
                terminal.draw(lambda frame: None)
            print("AFTER-CONTEXT", flush=True)
        """)
        assert b"AFTER-CONTEXT" in output
        assert b"\x1b[?25h" in output[:output.index(b"AFTER-CONTEXT")]

    def test_blocking_prompt_allows_other_python_threads(self) -> None:
        output = run_in_pty("""
            import threading
            import time
            import pytatui as rt
            def worker():
                time.sleep(0.1)
                print("THREAD-READY", flush=True)
            thread = threading.Thread(target=worker)
            thread.start()
            rt.prompt_text("Prompt")
            thread.join()
            print("PROMPT-DONE", flush=True)
        """, timeout=5.0, send_on=b"THREAD-READY")
        assert b"THREAD-READY" in output
        assert b"PROMPT-DONE" in output

    def test_prompt_start_failure_restores_raw_mode(self) -> None:
        output = run_in_pty("""
            import os
            import pytatui as rt
            from tests.python.test_inline_viewport import assert_pty_termios, pty_termios
            original = pty_termios()
            stdout = os.dup(1)
            os.close(1)
            failed = False
            try:
                rt.prompt_text("Prompt")
            except RuntimeError:
                failed = True
            finally:
                os.dup2(stdout, 1)
                os.close(stdout)
            assert failed
            assert_pty_termios(original)
            print("MODE-RESTORED", flush=True)
        """)
        assert b"MODE-RESTORED" in output
