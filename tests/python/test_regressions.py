import asyncio
import time

import pytest
from pytatui import (
    AsyncTerminal,
    Buffer,
    Canvas,
    Color,
    Event,
    KeyCode,
    KeyEvent,
    KeyModifiers,
    Line,
    Marker,
    MediaKeyCode,
    Painter,
    Paragraph,
    Rect,
    Span,
    Text,
    TextState,
)
from pytatui import (
    TestBackend as MemoryBackend,
)


def test_buffer_rejects_coordinates_before_nonzero_origin():
    buffer = Buffer(Rect(10, 10, 3, 2))
    with pytest.raises(IndexError):
        buffer.get_string(0, 0, 1)
    with pytest.raises(IndexError):
        buffer.set_span(0, 0, Span("x"))
    with pytest.raises(IndexError):
        buffer.set_string(0, 0, "x")


def test_async_poll_respects_timeout_and_yields():
    class FakeTerminal:
        def poll_event(self, timeout_ms):
            assert timeout_ms == 0
            return None

    async def check():
        terminal = AsyncTerminal()
        terminal._term = FakeTerminal()
        ran = False

        async def background():
            nonlocal ran
            await asyncio.sleep(0.005)
            ran = True

        task = asyncio.create_task(background())
        start = time.monotonic()
        assert await terminal.poll_event(40) is None
        assert time.monotonic() - start >= 0.03
        await task
        assert ran

    asyncio.run(check())


def test_password_state_repr_does_not_expose_value():
    state = TextState("password-for-test")
    assert "password-for-test" not in repr(state)
    assert state.value() == "password-for-test"


def test_unicode_widths_and_buffer_rendering():
    span = Span("界")
    assert span.width() == 2
    assert Span("e\u0301").width() == 1
    assert Line([span]).width() == 2
    buffer = Buffer(Rect(0, 0, 4, 1))
    buffer.set_span(0, 0, span)
    assert buffer.get_string(0, 0, 1) == "界"


def test_rect_constructor_clamps_dimensions():
    rect = Rect(65534, 65534, 10, 10)
    assert (rect.width, rect.height, rect.area()) == (1, 1, 1)
    assert len(rect.positions()) == 1


def test_empty_text_is_one_line():
    assert Text.from_string("").height == 1
    assert Paragraph.from_string("").wrap().line_count(10) == 1


def test_extended_key_codes_and_modifiers_are_preserved():
    modifiers = KeyModifiers.super() | KeyModifiers.hyper()
    event = KeyEvent(KeyCode.media(MediaKeyCode.Play), modifiers)
    assert event.code == "Media(Play)"
    assert event.key_code.media_key == MediaKeyCode.Play
    assert event.modifiers.contains(modifiers)
    assert KeyEvent(KeyCode.caps_lock()).code == "CapsLock"
    read_event = Event.key(KeyCode.media(MediaKeyCode.Play), modifiers).as_key_event()
    assert read_event.key_code.media_key == MediaKeyCode.Play
    assert read_event.modifiers.contains(modifiers)


def test_painter_and_context_share_marker():
    painter = Painter(10, 10, marker=Marker.Braille)
    context = painter.context()
    context.marker(Marker.Dot)
    assert painter.get_point(10.0, 0.0) == context.painter().get_point(10.0, 0.0) == (9, 9)


def test_headless_draw_renders_and_expires_frame():
    backend = MemoryBackend(10, 2)
    saved = []

    def draw(frame):
        saved.append(frame)
        frame.render_widget(Paragraph.from_string("hello"), frame.area)

    backend.draw(draw)
    backend.assert_buffer_lines(["hello     ", "          "])
    with pytest.raises(RuntimeError, match="no longer active"):
        _ = saved[0].area

    backend.draw(lambda frame: frame.render_widget(Paragraph.from_string("x"), frame.area))
    backend.assert_buffer_lines(["x         ", "          "])


def test_headless_draw_expires_frame_even_when_callback_raises():
    backend = MemoryBackend(4, 1)
    saved = []

    def draw(frame):
        saved.append(frame)
        raise ValueError("draw failed")

    with pytest.raises(ValueError, match="draw failed"):
        backend.draw(draw)
    with pytest.raises(RuntimeError, match="no longer active"):
        _ = saved[0].area


def test_canvas_direct_paint_renders_without_explicit_layer():
    backend = MemoryBackend(10, 4)
    canvas = Canvas(10, 4).marker(Marker.Dot).paint(lambda painter: painter.paint(0, 0, Color.red()))
    backend.draw(lambda frame: frame.render_widget(canvas, frame.area))
    assert backend.buffer.get_string(0, 0, 1) != " "
