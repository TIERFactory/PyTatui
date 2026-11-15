import asyncio

import pytest
from pytatui import AsyncTerminal, Event, KeyCode, KeyEventKind, KeyModifiers, TerminalOptions, app
from pytatui.app import _AsyncEventStream


class FakeTerminal:
    def __init__(self, events=()):
        self.events = list(events)

    def poll_events(self, timeout_ms):
        assert timeout_ms == 0
        events, self.events = self.events, []
        return events

    def poll_event(self, timeout_ms):
        assert timeout_ms == 0
        if not self.events:
            return None
        return self.events.pop(0).as_key_press_event()


def test_async_poll_events_preserves_non_key_events():
    async def check():
        term = AsyncTerminal()
        term._term = FakeTerminal(
            [
                Event.resize(80, 24),
                Event.focus_gained(),
                Event.paste("text"),
                Event.key(KeyCode.char("x"), KeyModifiers.none(), KeyEventKind.Release),
            ]
        )
        events = await term.poll_events()
        assert [event.name for event in events] == ["resize", "focus_gained", "paste", "key"]
        assert events[-1].is_key_release()
        assert await term.poll_events() == []

    asyncio.run(check())


def test_async_read_event_keeps_the_rest_of_a_batch():
    async def check():
        term = AsyncTerminal()
        term._term = FakeTerminal([Event.resize(80, 24), Event.paste("text")])
        assert (await term.read_event()).name == "resize"
        assert [event.name for event in await term.poll_events()] == ["paste"]

    asyncio.run(check())


def test_async_event_stream_and_key_poll_share_pending_events():
    async def check():
        term = AsyncTerminal()
        term._term = FakeTerminal([Event.resize(80, 24), Event.key(KeyCode.char("x"))])
        stream = term.event_stream()
        assert (await anext(stream)).name == "resize"
        assert (await term.poll_event()).code == "x"
        await stream.aclose()

    asyncio.run(check())


def test_async_events_validate_timeout_and_options():
    async def check():
        term = AsyncTerminal()
        term._term = FakeTerminal()
        with pytest.raises(ValueError):
            await term.poll_events(-1)

    asyncio.run(check())
    with pytest.raises(ValueError):
        AsyncTerminal(3, options=TerminalOptions())


def test_async_event_stream_adapter_yields_and_waits():
    class FakeStream:
        def __init__(self):
            self.events = [None, Event.focus_lost()]

        def next_event(self, timeout_ms):
            assert timeout_ms == 0
            return self.events.pop(0)

    async def check():
        stream = _AsyncEventStream(FakeStream())
        assert (await anext(stream)).name == "focus_lost"

    asyncio.run(check())


def test_run_app_dispatches_all_event_types(monkeypatch):
    class FakeDriver:
        def __enter__(self):
            return self

        def __exit__(self, *args):
            return False

        def draw(self, callback):
            pass

        def poll_events(self, timeout_ms):
            return [Event.key(KeyCode.char("x")), Event.resize(80, 24)]

    monkeypatch.setattr(app, "Terminal", FakeDriver)
    events, keys = [], []

    def on_event(event):
        events.append(event.name)
        return event.name == "resize"

    app.run_app(lambda frame: None, on_event=on_event, on_key=lambda key: keys.append(key.code))
    assert events == ["key", "resize"]
    assert keys == ["x"]


def test_run_app_async_dispatches_all_event_types(monkeypatch):
    class FakeDriver:
        async def __aenter__(self):
            return self

        async def __aexit__(self, *args):
            return False

        def draw(self, callback):
            pass

        async def poll_events(self):
            return [Event.focus_lost(), Event.paste("text")]

    monkeypatch.setattr(app, "AsyncTerminal", FakeDriver)
    events = []

    def on_event(event):
        events.append(event.name)
        return event.name == "paste"

    asyncio.run(app.run_app_async(lambda frame: None, on_event=on_event))
    assert events == ["focus_lost", "paste"]
