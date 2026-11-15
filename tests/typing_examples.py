"""A representative consumer type-checks without running a real terminal."""

from pytatui import (
    AsyncTerminal,
    Buffer,
    CalendarDate,
    Canvas,
    CompletedFrame,
    Event,
    Frame,
    Monthly,
    Painter,
    Rect,
    Span,
    Style,
    Terminal,
    TestBackend,
    managed_input_modes,
)


def draw_shape(painter: Painter) -> None:
    painter.print(0.0, 0.0, Span("label"))


def calendar_style(date: CalendarDate) -> Style | None:
    return Style().red() if date.day == 1 else None


def draw(frame: Frame) -> None:
    canvas = Canvas(10, 4).paint(draw_shape)
    calendar = Monthly(CalendarDate.from_ymd(2024, 3, 1), calendar_style)
    frame.render_widget(canvas, frame.area)
    frame.render_widget(calendar, frame.area)


def render_headless() -> CompletedFrame:
    terminal = Terminal.with_backend(TestBackend(20, 10))
    try:
        buffer = Buffer.empty(Rect(0, 0, 20, 10))
        end: tuple[int, int] = buffer.set_span(0, 0, Span("text"))
        width: int = Span("text").rendered_width()
        assert end == (4, 0)
        assert width == 4
        return terminal.draw(draw)
    finally:
        terminal.restore()


async def collect_events(terminal: AsyncTerminal) -> list[Event]:
    return await terminal.poll_events(0)


def enable_input_modes() -> None:
    with managed_input_modes(mouse=True, bracketed_paste=True):
        pass
