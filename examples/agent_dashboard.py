"""A richer pytatui sample: layout, widgets, state, events and commands.

Requires a real terminal (TTY).

Keys: ``Up``/``Down`` (or ``k``/``j``) select, ``Space`` changes the gauge,
``m`` toggles mouse capture, ``q``/``Esc`` quits.

Usage::

    python examples/agent_dashboard.py
"""

from __future__ import annotations

import pytatui as rt

ITEMS = ["Alpha", "Bravo", "Charlie", "Delta", "Echo", "Foxtrot"]


class App:
    def __init__(self) -> None:
        self.list_state = rt.ListState()
        self.list_state.select(0)
        self.percent = 35
        self.mouse = False
        self.quit = False
        self.status = "ready"

    # ------------------------------------------------------------------ events
    def handle(self, term: rt.Terminal) -> None:
        for event in term.poll_events(timeout_ms=50):
            if event.is_key_press():
                self.on_key(event.as_key_event())
            elif event.as_resize_event() is not None:
                self.status = "resized"

    def on_key(self, key: rt.KeyEvent) -> None:
        code = key.code
        if code in {"q", "Esc"}:
            self.quit = True
        elif code in {"Up", "k"}:
            self.list_state.select_previous()
        elif code in {"Down", "j"}:
            self.list_state.select_next()
        elif code == " ":
            self.percent = (self.percent + 15) % 101
        elif code == "m":
            self.mouse = not self.mouse
            if self.mouse:
                rt.EnableMouseCapture().execute()
            else:
                rt.DisableMouseCapture().execute()
            self.status = f"mouse capture: {self.mouse}"

    # ------------------------------------------------------------------- frame
    def render(self, frame: rt.Frame) -> None:
        area = frame.area
        rows = rt.Layout.vertical(
            [rt.Constraint.length(3), rt.Constraint.fill(1), rt.Constraint.length(1)]
        ).split(area)
        header_area, body_area, status_area = rows

        header = rt.Paragraph.from_string("PyTatui dashboard").block(
            rt.Block().bordered().title(" header ")
        )
        frame.render_widget(header, header_area)

        left, right = rt.Layout.horizontal(
            [rt.Constraint.percentage(40), rt.Constraint.fill(1)]
        ).split(body_area)

        items = [rt.ListItem(f" {index + 1}. {item}") for index, item in enumerate(ITEMS)]
        items_list = (
            rt.List(items)
            .block(rt.Block().bordered().title(" items "))
            .highlight_symbol("> ")
            .highlight_style(rt.Style().fg(rt.Color.black()).bg(rt.Color.cyan()))
        )
        frame.render_stateful_list(items_list, left, self.list_state)

        gauge = (
            rt.Gauge()
            .block(rt.Block().bordered().title(" progress "))
            .percent(self.percent)
            .label(f"{self.percent}%")
            .gauge_style(rt.Style().fg(rt.Color.green()))
        )
        spark = (
            rt.Sparkline()
            .block(rt.Block().bordered().title(" sparkline "))
            .data([1, 2, 3, 5, 8, 13, 21, 13, 8, 5, 3, 2, 1])
            .style(rt.Style().fg(rt.Color.magenta()))
        )
        right_rows = rt.Layout.vertical([rt.Constraint.length(3), rt.Constraint.fill(1)]).split(right)
        frame.render_widget(gauge, right_rows[0])
        frame.render_widget(spark, right_rows[1])

        status = rt.Paragraph.from_string(
            f"{self.status} · selected={self.list_state.selected} · space=progress m=mouse q=quit"
        )
        frame.render_widget(status.style(rt.Style().fg(rt.Color.dark_gray())), status_area)


def main() -> None:
    app = App()
    with rt.Terminal() as term:
        try:
            while not app.quit:
                term.draw(app.render)
                app.handle(term)
        finally:
            if app.mouse:
                rt.DisableMouseCapture().execute()
    print("bye")


if __name__ == "__main__":
    main()
