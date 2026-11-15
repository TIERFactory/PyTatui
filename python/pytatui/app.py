"""Async terminal driver and small application loop helpers."""

from __future__ import annotations

import asyncio
import time
from collections import deque
from collections.abc import AsyncIterator, Callable

from ._pytatui import (
    Buffer,
    CompletedFrame,
    Event,
    EventStream,
    Frame,
    KeyEvent,
    Position,
    Rect,
    Size,
    Terminal,
    TerminalOptions,
    WindowSize,
)
from ._terminal_modes import _report_cleanup_error


class _AsyncEventStream:
    """Async adapter for the native event stream on the current thread."""

    def __init__(self, stream: EventStream) -> None:
        self._stream = stream

    def __aiter__(self) -> _AsyncEventStream:
        return self

    async def __anext__(self) -> Event:
        await asyncio.sleep(0)
        while True:
            event = self._stream.next_event(0)
            if event is not None:
                return event
            await asyncio.sleep(0.01)


class AsyncTerminal:
    """Asyncio-compatible wrapper around :class:`Terminal`.

    All calls into the native terminal happen on the asyncio event-loop
    thread. ``run_in_executor`` is deliberately never used: ``Terminal`` is
    a PyO3 ``unsendable`` object and calling it from a thread-pool thread
    panics.

    Polling is non-blocking; frame pacing comes from ``await
    asyncio.sleep`` between ticks, which also lets background coroutines run.

    ```python
    async with AsyncTerminal() as term:
        async for event in term.events(fps=30):
            term.draw(lambda f: f.render_widget(widget, f.area))
            if event and event.code == "q":
                break
    ```
    """

    def __init__(
        self,
        inline_height: int | None = None,
        *,
        options: TerminalOptions | None = None,
    ) -> None:
        """Wrap a terminal driver.

        Args:
            inline_height: Draw in a block of that many lines inside the
                normal buffer instead of taking over the screen. ``None``
                (the default) uses the alternate screen.
            options: Explicit viewport options; cannot be combined with
                ``inline_height``.
        """
        if inline_height is not None and options is not None:
            raise ValueError("inline_height and options cannot be combined")
        self._term: Terminal | None = None
        self._inline_height = inline_height
        self._options = options
        self._pending_events: deque[Event] = deque()

    async def __aenter__(self) -> AsyncTerminal:
        if self._term is not None:
            raise RuntimeError("AsyncTerminal is already active")
        term = (
            Terminal.with_options(self._options)
            if self._options is not None
            else Terminal(self._inline_height)
        )
        try:
            term.__enter__()
        except BaseException:
            try:
                term.restore()
            except BaseException as error:
                self._term = term
                _report_cleanup_error(error)
            raise
        self._term = term
        return self

    async def __aexit__(self, *args: object) -> bool:
        try:
            self.restore()
        except BaseException as error:
            if len(args) < 2 or args[1] is None:
                raise
            _report_cleanup_error(error)
        return False

    def restore(self) -> None:
        """Restore the driver; a failed restore can be retried."""
        if self._term is not None:
            try:
                self._term.restore()
            finally:
                self._pending_events.clear()
            self._term = None

    def draw(self, draw_fn: Callable[[Frame], None]) -> CompletedFrame:
        """Render one frame on the event-loop thread."""
        if self._term is None:
            raise RuntimeError("AsyncTerminal is not active — use `async with`")
        return self._term.draw(draw_fn)

    def try_draw(self, draw_fn: Callable[[Frame], None]) -> CompletedFrame:
        """Render a frame and return its completed buffer snapshot."""
        if self._term is None:
            raise RuntimeError("AsyncTerminal is not active")
        return self._term.try_draw(draw_fn)

    def insert_before(self, height: int, draw_fn: Callable[[Buffer], None]) -> None:
        """Insert lines above an inline viewport."""
        if self._term is None:
            raise RuntimeError("AsyncTerminal is not active")
        self._term.insert_before(height, draw_fn)

    def _poll_key(self) -> KeyEvent | None:
        if self._term is None:
            raise RuntimeError("AsyncTerminal is not active")
        if self._pending_events:
            return self._pending_events.popleft().as_key_press_event()
        return self._term.poll_event(0)

    async def poll_event(self, timeout_ms: int = 0) -> KeyEvent | None:
        """Poll for a key event without leaving the event-loop thread."""
        if self._term is None:
            raise RuntimeError("AsyncTerminal is not active")
        if timeout_ms < 0:
            raise ValueError("timeout_ms must be non-negative")
        deadline = time.monotonic() + timeout_ms / 1000
        await asyncio.sleep(0)
        while True:
            event = self._poll_key()
            if event is not None:
                return event
            remaining = deadline - time.monotonic()
            if remaining <= 0:
                return None
            await asyncio.sleep(min(remaining, 0.01))

    async def poll_events(self, timeout_ms: int = 0) -> list[Event]:
        """Poll all pending event types without blocking the event loop.

        Do not use another Crossterm event reader concurrently with this one.
        """
        if self._term is None:
            raise RuntimeError("AsyncTerminal is not active")
        if timeout_ms < 0:
            raise ValueError("timeout_ms must be non-negative")
        deadline = time.monotonic() + timeout_ms / 1000
        await asyncio.sleep(0)
        while True:
            events = list(self._pending_events)
            self._pending_events.clear()
            events.extend(self._term.poll_events(0))
            if events:
                return events
            remaining = deadline - time.monotonic()
            if remaining <= 0:
                return []
            await asyncio.sleep(min(remaining, 0.01))

    async def read_event(self) -> Event:
        """Wait for one event of any type without blocking the event loop."""
        if self._term is None:
            raise RuntimeError("AsyncTerminal is not active")
        while not self._pending_events:
            self._pending_events.extend(await self.poll_events(10))
        return self._pending_events.popleft()

    async def event_stream(self) -> AsyncIterator[Event]:
        """Yield mouse, focus, paste, resize, and all keyboard events."""
        while True:
            yield await self.read_event()

    async def events(
        self,
        fps: float = 30.0,
        *,
        stop_on_quit: bool = False,
    ) -> AsyncIterator[KeyEvent | None]:
        """Yield one tick per frame at the requested rate.

        Each tick polls for an event (or yields ``None``) and then sleeps
        for the rest of the frame interval.

        Args:
            fps: Target frames per second.
            stop_on_quit: Stop iteration on ``q`` or Ctrl+C when enabled.
        """
        if self._term is None:
            raise RuntimeError("AsyncTerminal is not active")

        frame_interval = 1.0 / max(1.0, fps)

        while True:
            start = time.monotonic()
            ev = self._poll_key()

            if stop_on_quit and ev is not None and (ev.code == "q" or (ev.code == "c" and ev.ctrl)):
                return

            yield ev

            elapsed = time.monotonic() - start
            await asyncio.sleep(max(0.0, frame_interval - elapsed))

    def area(self) -> Rect:
        if self._term is None:
            raise RuntimeError("AsyncTerminal is not active")
        return self._term.area()

    def size(self) -> Size:
        if self._term is None:
            raise RuntimeError("AsyncTerminal is not active")
        return self._term.size()

    def resize(self, area: Rect) -> None:
        if self._term is None:
            raise RuntimeError("AsyncTerminal is not active")
        self._term.resize(area)

    def window_size(self) -> WindowSize:
        if self._term is None:
            raise RuntimeError("AsyncTerminal is not active")
        return self._term.window_size()

    def get_cursor_position(self) -> Position:
        if self._term is None:
            raise RuntimeError("AsyncTerminal is not active")
        return self._term.get_cursor_position()

    def set_cursor_position(self, position: Position) -> None:
        if self._term is None:
            raise RuntimeError("AsyncTerminal is not active")
        self._term.set_cursor_position(position)

    def clear(self) -> None:
        if self._term is None:
            raise RuntimeError("AsyncTerminal is not active")
        self._term.clear()

    def hide_cursor(self) -> None:
        if self._term is None:
            raise RuntimeError("AsyncTerminal is not active")
        self._term.hide_cursor()

    def show_cursor(self) -> None:
        if self._term is None:
            raise RuntimeError("AsyncTerminal is not active")
        self._term.show_cursor()

    def __repr__(self) -> str:
        return f"AsyncTerminal(active={self._term is not None})"


def run_app(
    ui_fn: Callable[[Frame], None],
    *,
    fps: float = 30.0,
    on_key: Callable[[KeyEvent], bool] | None = None,
    on_event: Callable[[Event], bool] | None = None,
) -> None:
    """Run a simple synchronous TUI application.

    Args:
        ui_fn: Renders the UI each tick; receives the current ``Frame``.
        fps: Target frames per second.
        on_key: Called with each key event; return ``True`` to quit.
        on_event: Called with every terminal event; return ``True`` to quit.

    ```python
    from pytatui import Paragraph, run_app

    def ui(frame):
        frame.render_widget(
            Paragraph.from_string("Hello! Press q to quit."),
            frame.area,
        )

    run_app(ui, on_key=lambda ev: ev.code == "q")
    ```
    """
    timeout_ms = max(1, int(1000 / fps))
    with Terminal() as term:
        while True:
            term.draw(ui_fn)
            if on_event is None:
                ev = term.poll_event(timeout_ms=timeout_ms)
                if ev is not None and on_key is not None and on_key(ev):
                    break
            elif _handle_events(term.poll_events(timeout_ms), on_event, on_key):
                break


def _handle_events(
    events: list[Event],
    on_event: Callable[[Event], bool],
    on_key: Callable[[KeyEvent], bool] | None,
) -> bool:
    for event in events:
        if on_event(event):
            return True
        key = event.as_key_press_event()
        if key is not None and on_key is not None and on_key(key):
            return True
    return False


async def run_app_async(
    ui_fn: Callable[[Frame], None],
    *,
    fps: float = 30.0,
    on_key: Callable[[KeyEvent], bool] | None = None,
    on_event: Callable[[Event], bool] | None = None,
) -> None:
    """Run a simple async TUI application.

    Args:
        ui_fn: Renders the UI each tick; receives the current ``Frame``.
        fps: Target frames per second.
        on_key: Called with each key event; return ``True`` to quit.
        on_event: Called with every terminal event; return ``True`` to quit.

    ```python
    import asyncio
    from pytatui import Paragraph, run_app_async

    async def main():
        def ui(frame):
            frame.render_widget(Paragraph.from_string("Hi!"), frame.area)

        await run_app_async(ui, on_key=lambda ev: ev.code == "q")

    asyncio.run(main())
    ```
    """
    async with AsyncTerminal() as term:
        if on_event is not None:
            frame_interval = 1.0 / max(1.0, fps)
            while True:
                start = time.monotonic()
                term.draw(ui_fn)
                if _handle_events(await term.poll_events(), on_event, on_key):
                    return
                await asyncio.sleep(max(0.0, frame_interval - (time.monotonic() - start)))
        async for ev in term.events(fps=fps, stop_on_quit=False):
            term.draw(ui_fn)
            if ev is not None and on_key is not None and on_key(ev):
                break
