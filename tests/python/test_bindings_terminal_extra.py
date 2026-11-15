import pytest
from pytatui import (
    BackendClearType,
    BufferCell,
    Color,
    KeyCode,
    KeyEvent,
    KeyEventKind,
    KeyEventState,
    KeyModifiers,
    Line,
    Position,
    Rect,
    Shadow,
    Span,
    Style,
    Terminal,
    TerminalOptions,
    Text,
    Viewport,
)
from pytatui import (
    TestBackend as MemoryBackend,
)


def test_persistent_terminal_completed_frames_and_diffs():
    backend = MemoryBackend(5, 1)
    terminal = Terminal.with_backend(backend)
    seen = []

    first = terminal.draw(
        lambda frame: (seen.append(frame.count()), frame.render_widget("hello", frame.area))
    )
    second = terminal.draw(
        lambda frame: (seen.append(frame.count()), frame.render_widget("hi", frame.area))
    )

    assert seen == [0, 1]
    assert (first.count, second.count) == (0, 1)
    assert first.buffer.get_string(0, 0, 5) == "hello"
    assert second.buffer.get_string(0, 0, 5) == "hi   "
    terminal.backend().assert_buffer_lines(["hi   "])
    backend.assert_buffer_lines(["     "])  # the supplied backend was copied
    assert len(first.buffer.diff(second.buffer)) == 4


def test_try_draw_rolls_back_failed_callback_and_expires_frame():
    terminal = Terminal.with_backend(MemoryBackend(4, 1))
    terminal.draw(lambda frame: frame.render_widget("old", frame.area))
    saved = []

    def fail(frame):
        saved.append(frame)
        frame.render_widget("bad", frame.area)
        raise ValueError("render failed")

    with pytest.raises(ValueError, match="render failed"):
        terminal.try_draw(fail)
    terminal.backend().assert_buffer_lines(["old "])
    with pytest.raises(RuntimeError, match="no longer active"):
        saved[0].buffer_mut()

    completed = terminal.try_draw(lambda frame: None)
    assert completed.count == 1
    terminal.backend().assert_buffer_lines(["    "])


def test_draw_keeps_legacy_error_flush_behavior():
    terminal = Terminal.with_backend(MemoryBackend(4, 1))

    def fail(frame):
        frame.render_widget("new", frame.area)
        raise ValueError("render failed")

    with pytest.raises(ValueError, match="render failed"):
        terminal.draw(fail)
    terminal.backend().assert_buffer_lines(["new "])
    assert terminal.draw(lambda frame: None).count == 1


def test_frame_buffer_copy_and_exception_safe_edit():
    terminal = Terminal.with_backend(MemoryBackend(5, 1))
    saved = []

    def render(frame):
        copy = frame.buffer_mut()
        copy.set_string(0, 0, "a")
        assert frame.buffer_mut().get_string(0, 0, 5) == "     "
        frame.set_buffer(copy)

        def edit(buffer):
            saved.append(buffer)
            buffer.set_string(1, 0, "b")

        frame.edit_buffer(edit)

        def fail(buffer):
            buffer.set_string(2, 0, "x")
            raise ValueError("edit failed")

        with pytest.raises(ValueError, match="edit failed"):
            frame.edit_buffer(fail)
        with pytest.raises(ValueError, match="original area"):
            frame.edit_buffer(lambda buffer: buffer.resize(Rect(0, 0, 1, 1)))
        assert frame.buffer_mut().get_string(0, 0, 5) == "ab   "

    terminal.draw(render)
    saved[0].set_string(2, 0, "z")
    terminal.backend().assert_buffer_lines(["ab   "])


def test_custom_widget_and_stateful_widget_protocols():
    terminal = Terminal.with_backend(MemoryBackend(5, 2))
    saved = []
    state = {"renders": 0}

    class Widget:
        def render(self, area, buffer):
            saved.append(buffer)
            buffer.set_string(area.x, area.y, "ok")

    class Stateful:
        def render(self, area, buffer, state):
            state["renders"] += 1
            buffer.set_string(area.x, area.y, "yes")

    class Failing:
        def render(self, area, buffer, state):
            state["renders"] += 1
            buffer.set_string(area.x, area.y, "bad")
            raise ValueError("widget failed")

    def render(frame):
        frame.render_widget(Widget(), Rect(0, 0, 5, 1))
        frame.render_stateful_widget(Stateful(), Rect(0, 1, 5, 1), state)
        with pytest.raises(ValueError, match="widget failed"):
            frame.render_stateful_widget(Failing(), Rect(0, 1, 5, 1), state)

    terminal.draw(render)
    assert state == {"renders": 2}  # Python state is not transactional
    terminal.backend().assert_buffer_lines(["ok   ", "yes  "])
    saved[0].set_string(0, 0, "xx")
    terminal.backend().assert_buffer_lines(["ok   ", "yes  "])


def test_render_text_types_with_style():
    terminal = Terminal.with_backend(MemoryBackend(6, 4))
    red = Style().fg(Color.red())

    def render(frame):
        frame.render_widget("string", Rect(0, 0, 6, 1))
        frame.render_widget(Span("span", red), Rect(0, 1, 6, 1))
        frame.render_widget(Line.from_string("line"), Rect(0, 2, 6, 1))
        frame.render_widget(Text.from_string("text"), Rect(0, 3, 6, 1))

    result = terminal.draw(render)
    terminal.backend().assert_buffer_lines(
        ["string", Line([Span("span", red), Span("  ")]), "line  ", "text  "]
    )
    assert result.buffer.get(0, 1).fg == Color.red()


def test_render_shadow_directly():
    terminal = Terminal.with_backend(MemoryBackend(4, 2))
    terminal.draw(lambda frame: frame.render_widget(Shadow.symbol("+"), Rect(0, 0, 2, 1)))
    terminal.backend().assert_buffer_lines(["    ", " ++ "])


def test_manual_buffer_and_cursor_apis():
    terminal = Terminal.with_backend(MemoryBackend(4, 2))
    saved = []
    terminal.get_frame(
        lambda frame: (
            saved.append(frame),
            frame.edit_buffer(lambda buffer: buffer.set_string(0, 0, "a")),
        )
    )
    terminal.backend().assert_buffer_lines(["    ", "    "])
    terminal.flush()
    terminal.backend().assert_buffer_lines(["a   ", "    "])
    terminal.swap_buffers()
    terminal.flush_backend()
    with pytest.raises(RuntimeError, match="no longer active"):
        saved[0].count()

    terminal.edit_current_buffer(lambda buffer: buffer.set_string(0, 1, "b"))
    completed = terminal.apply_buffer_with_cursor(Position(2, 1))
    assert completed.count == 0
    terminal.backend().assert_buffer_lines(["    ", "b   "])
    assert terminal.backend().cursor_visible
    assert terminal.get_cursor_position() == Position(2, 1)
    terminal.set_cursor(1, 0)
    assert terminal.get_cursor() == (1, 0)

    buffer = terminal.current_buffer_mut()
    buffer.set_string(0, 0, "c")
    terminal.set_current_buffer(buffer)
    assert terminal.apply_buffer().count == 1
    assert not terminal.backend().cursor_visible


def test_backend_edit_resize_and_detached_snapshots():
    terminal = Terminal.with_backend(MemoryBackend(3, 2))
    saved = []

    def resize(backend):
        saved.append(backend)
        backend.resize(4, 3)

    terminal.edit_backend(resize)
    saved[0].resize(9, 9)
    terminal.autoresize()
    frame = terminal.draw(lambda frame: frame.render_widget("x", frame.area))
    assert frame.buffer.area == Rect(0, 0, 4, 3)
    terminal.backend().assert_buffer_lines(["x   ", "    ", "    "])

    def fail(backend):
        backend.resize(2, 2)
        raise ValueError("resize failed")

    with pytest.raises(ValueError, match="resize failed"):
        terminal.edit_backend(fail)
    assert terminal.backend().buffer.area == Rect(0, 0, 4, 3)


def test_fixed_and_inline_viewports_and_insert_failure():
    fixed = Terminal.with_backend(
        MemoryBackend(6, 3), TerminalOptions(Viewport.Fixed(Rect(2, 1, 3, 1)))
    )
    fixed.draw(lambda frame: frame.render_widget("x", frame.area))
    fixed.backend().assert_buffer_lines(["      ", "  x   ", "      "])

    backend = MemoryBackend.with_lines([".....", "     ", "     ", "     "])
    backend.set_cursor_position(Position(0, 1))
    inline = Terminal.with_backend(backend, TerminalOptions(Viewport.Inline(2)))
    areas = []
    inline.draw(lambda frame: (areas.append(frame.area), frame.render_widget("UI", frame.area)))
    assert areas == [Rect(0, 1, 5, 2)]
    before = inline.backend().to_string()

    def fail(buffer):
        buffer.set_string(0, 0, "bad")
        raise ValueError("insertion failed")

    with pytest.raises(ValueError, match="insertion failed"):
        inline.insert_before(1, fail)
    assert inline.backend().to_string() == before
    inline.insert_before(1, lambda buffer: buffer.set_string(0, 0, "log"))
    assert inline.backend().buffer.get_string(0, 1, 5) == "log  "
    inline.draw(lambda frame: areas.append(frame.area))
    assert areas[-1] == Rect(0, 2, 5, 2)


def test_backend_low_level_operations_and_bounds():
    backend = MemoryBackend.with_lines(["ab", "cd"])
    backend.draw_cells([(0, 0, BufferCell("z"))])
    backend.set_cursor_position(Position(1, 0))
    backend.clear_region(BackendClearType.AfterCursor)
    backend.assert_buffer_lines(["z ", "  "])
    backend.show_cursor()
    assert backend.cursor_visible
    backend.hide_cursor()
    assert not backend.cursor_visible
    assert backend.query_cursor_position() == Position(1, 0)
    assert backend.window_size().columns_rows == backend.size()
    with pytest.raises(IndexError):
        backend.draw_cells([(0, 0, BufferCell("q")), (9, 0, BufferCell("x"))])
    backend.assert_buffer_lines(["z ", "  "])
    backend.set_cursor_position(Position(0, 1))
    backend.append_lines(1)
    backend.assert_scrollback_lines(["z "])
    backend.flush()


def test_key_event_kind_enum_and_value_equality():
    event = KeyEvent.new_with_kind(KeyCode.char("a"), KeyModifiers.shift(), KeyEventKind.Repeat)
    equivalent = KeyEvent.new_with_kind(KeyCode.char("A"), KeyModifiers.none(), KeyEventKind.Repeat)
    assert event.kind == "repeat"
    assert event.kind_enum == KeyEventKind.Repeat
    assert event == equivalent
    assert event != KeyEvent(KeyCode.char("a"), KeyModifiers.shift())
    changed_state = KeyEvent.new_with_kind_and_state(
        KeyCode.char("A"), KeyModifiers.none(), KeyEventKind.Repeat, KeyEventState.keypad()
    )
    assert event != changed_state


def test_headless_backend_validation_and_close():
    with pytest.raises(ValueError, match="non-empty"):
        Terminal.with_backend(MemoryBackend(0, 1))
    with pytest.raises(ValueError, match="outside"):
        Terminal.with_backend(
            MemoryBackend(4, 2), TerminalOptions(Viewport.Fixed(Rect(3, 1, 2, 1)))
        )
    terminal = Terminal.with_backend(MemoryBackend(2, 1))
    with pytest.raises(RuntimeError, match="do not read"):
        terminal.poll_event()
    terminal.restore()
    with pytest.raises(RuntimeError):
        terminal.__enter__()
