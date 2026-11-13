"""Minimal pytatui application — the 20-line quickstart.

Requires a real terminal (TTY); press ``q`` or ``Esc`` to quit.

Usage::

    python examples/agent_quickstart.py
"""

from __future__ import annotations

import pytatui as rt


def ui(frame: rt.Frame) -> None:
    hello = (
        rt.Paragraph.from_string("Hello from PyTatui!\n\nPress q to quit.")
        .block(rt.Block().bordered().title(" quickstart "))
        .style(rt.Style().fg(rt.Color.cyan()))
    )
    frame.render_widget(hello, frame.area)


def main() -> None:
    with rt.Terminal() as term:
        while True:
            term.draw(ui)
            event = term.poll_event(timeout_ms=100)
            if event is not None and event.code in {"q", "Esc"}:
                break
    print("bye")


if __name__ == "__main__":
    main()
