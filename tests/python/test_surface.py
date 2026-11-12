"""Smoke tests for the complete pytatui bindings surface.

These tests are intentionally shallow and headless: they import every name the
native extension exports, construct one representative of each new binding
family, and exercise the helpers that do not require a real terminal.  Deeper
behavioural coverage of the pre-existing API lives in ``test_pytatui.py``.

The extension must be importable as ``pytatui`` (build the debug DLL and copy
it to ``python/pytatui/_pytatui.pyd``, or install the package with maturin).
"""

from __future__ import annotations

import pytest

EXPECTED_VERSION = "1.0.0"
EXPECTED_RATATUI_VERSION = "0.30.2"


class TestModuleSurface:
    def test_version(self) -> None:
        import pytatui

        assert pytatui.__version__ == EXPECTED_VERSION
        assert pytatui.__ratatui_version__ == EXPECTED_RATATUI_VERSION

    def test_all_has_no_duplicates(self) -> None:
        import pytatui

        assert len(pytatui.__all__) == len(set(pytatui.__all__))

    def test_every_name_in_all_is_accessible(self) -> None:
        import pytatui

        missing = sorted(name for name in pytatui.__all__ if not hasattr(pytatui, name))
        assert missing == []

    def test_all_covers_the_native_extension(self) -> None:
        import pytatui
        import pytatui._pytatui as native

        public = {name for name in dir(native) if not name.startswith("_")}
        missing = sorted(public - set(pytatui.__all__))
        assert missing == []
        assert "__version__" in pytatui.__all__

    def test_aliases(self) -> None:
        import pytatui

        assert pytatui.DefaultTerminal is pytatui.Terminal
        assert pytatui.TerminalClearType is pytatui.ClearType


class TestEventBindings:
    def test_event_key_constructor(self) -> None:
        from pytatui import Event, KeyCode, KeyModifiers

        event = Event.key(KeyCode.char("a"), KeyModifiers.control())
        assert event.name == "key"
        assert event.is_key_press()

        key = event.as_key_event()
        assert key is not None
        assert key.code == "a"
        assert key.ctrl is True
        assert key.alt is False
        assert key.kind == "press"
        assert key.is_press()

    def test_event_focus_paste_resize(self) -> None:
        from pytatui import Event

        assert Event.focus_gained().name == "focus_gained"
        assert Event.focus_lost().name == "focus_lost"
        assert Event.paste("hello").as_paste_event() == "hello"
        assert Event.resize(80, 24).as_resize_event() == (80, 24)

    def test_mouse_event_constructor(self) -> None:
        from pytatui import Event, KeyModifiers, MouseButton, MouseEvent, MouseEventKind

        mouse = MouseEvent(MouseEventKind.down(MouseButton.Left), 3, 4)
        assert mouse.column == 3
        assert mouse.row == 4
        assert mouse.kind.name == "down"
        assert mouse.kind.button == MouseButton.Left
        assert isinstance(mouse.modifiers, KeyModifiers)

        event = Event.mouse(mouse)
        assert event.name == "mouse"
        round_tripped = event.as_mouse_event()
        assert round_tripped is not None
        assert round_tripped.column == 3

    def test_key_code_helpers(self) -> None:
        from pytatui import KeyCode, MediaKeyCode

        assert KeyCode.char("x").as_char() == "x"
        assert KeyCode.f(5).function_key == 5
        assert KeyCode.enter().label == "Enter"
        assert KeyCode.enter() == KeyCode.enter()
        assert KeyCode.char("a") != KeyCode.char("b")
        assert KeyCode.media(MediaKeyCode.Play).media_key == MediaKeyCode.Play

    def test_key_modifiers_combine(self) -> None:
        from pytatui import KeyModifiers

        modifiers = KeyModifiers.control() | KeyModifiers.shift()
        assert modifiers.contains(KeyModifiers.control())
        assert modifiers.contains(KeyModifiers.shift())
        assert not modifiers.is_empty()
        assert KeyModifiers.none().is_empty()

    def test_key_event_constructor(self) -> None:
        from pytatui import KeyCode, KeyEvent, KeyEventKind, KeyModifiers

        event = KeyEvent(KeyCode.enter())
        assert event.code == "Enter"
        assert event.ctrl is False
        assert event.is_press()

        release = KeyEvent.new_with_kind(
            KeyCode.esc(), KeyModifiers.none(), KeyEventKind.Release
        )
        assert release.kind == "release"
        assert release.is_release()


class TestCommandBindings:
    def test_command_classes_construct(self) -> None:
        from pytatui import (
            ClearTerminal,
            ClearType,
            DisableBracketedPaste,
            DisableFocusChange,
            DisableMouseCapture,
            EnableBracketedPaste,
            EnableFocusChange,
            EnableMouseCapture,
            Hide,
            MoveDown,
            MoveLeft,
            MoveRight,
            MoveTo,
            MoveToColumn,
            MoveToNextLine,
            MoveToPreviousLine,
            MoveToRow,
            MoveUp,
            PopKeyboardEnhancementFlags,
            Print,
            ResetColor,
            RestorePosition,
            SavePosition,
            ScrollDown,
            ScrollUp,
            SetCursorStyle,
            SetSize,
            SetTitle,
            Show,
        )

        commands = [
            MoveTo(1, 2),
            MoveToColumn(3),
            MoveToRow(4),
            MoveToNextLine(1),
            MoveToPreviousLine(1),
            MoveUp(1),
            MoveDown(1),
            MoveLeft(1),
            MoveRight(1),
            SavePosition(),
            RestorePosition(),
            Hide(),
            Show(),
            SetCursorStyle(),
            ClearTerminal(ClearType.All),
            ScrollUp(2),
            ScrollDown(2),
            SetTitle("pytatui"),
            SetSize(80, 24),
            Print("hello"),
            ResetColor(),
            EnableMouseCapture(),
            DisableMouseCapture(),
            EnableBracketedPaste(),
            DisableBracketedPaste(),
            EnableFocusChange(),
            DisableFocusChange(),
            PopKeyboardEnhancementFlags(),
        ]
        assert all(isinstance(command, object) for command in commands)
        assert all(repr(command) for command in commands)

    def test_command_payloads(self) -> None:
        from pytatui import (
            AnsiColor,
            ClearTerminal,
            ClearType,
            CopyToClipboard,
            Print,
            SetForegroundColor,
            SetSize,
            SetTitle,
        )

        assert SetTitle("pytatui").title == "pytatui"
        size = SetSize(80, 24)
        assert (size.columns, size.rows) == (80, 24)
        assert isinstance(ClearTerminal(ClearType.All).clear_type, ClearType)
        assert Print("hello").text == "hello"
        assert SetForegroundColor(AnsiColor.red()).color == AnsiColor.red()
        assert CopyToClipboard("abc").content == "abc"

    def test_ansi_style_helpers(self) -> None:
        from pytatui import (
            AnsiColor,
            AnsiContentStyle,
            Attributes,
            StyledContent,
            TextAttribute,
        )

        styled = StyledContent("x")
        assert styled.content == "x"

        style = AnsiContentStyle().fg(AnsiColor.red())
        assert style.foreground_color == AnsiColor.red()
        assert AnsiColor.red().sgr if hasattr(AnsiColor.red(), "sgr") else True
        assert TextAttribute.Bold.sgr() == "1"
        assert Attributes.none().is_empty()


class TestSymbolsAndPalettes:
    def test_symbol_constants_exist(self) -> None:
        import pytatui

        assert pytatui.BAR_FULL
        assert pytatui.BLOCK_FULL
        assert pytatui.LINE_NORMAL
        assert pytatui.SHADE_DARK
        assert pytatui.HALF_BLOCK_UPPER
        assert pytatui.DOT

        assert isinstance(pytatui.BORDER_PLAIN, pytatui.BorderSet)
        assert isinstance(pytatui.BORDER_PLAIN.top_left, str)
        assert isinstance(pytatui.BAR_THREE_LEVELS, pytatui.BarSet)
        assert isinstance(pytatui.LINE_DOUBLE, pytatui.LineSet)
        assert isinstance(pytatui.SCROLLBAR_VERTICAL, pytatui.ScrollbarSet)

        assert len(pytatui.BRAILLE) == 256
        assert len(pytatui.PIXEL_QUADRANTS) == 16

    def test_palette_constants_exist(self) -> None:
        import pytatui

        assert isinstance(pytatui.TAILWIND_BLUE, pytatui.Palette)
        assert isinstance(pytatui.TAILWIND_BLUE.c500, pytatui.Color)
        assert isinstance(pytatui.MATERIAL_RED, pytatui.AccentedPalette)
        assert isinstance(pytatui.MATERIAL_RED.a100, pytatui.Color)
        assert isinstance(pytatui.MATERIAL_BROWN, pytatui.NonAccentedPalette)
        assert isinstance(pytatui.MATERIAL_BROWN.c50, pytatui.Color)
        assert isinstance(pytatui.TAILWIND_BLACK, pytatui.Color)

    def test_merge_strategy(self) -> None:
        from pytatui import MergeStrategy

        assert MergeStrategy.Exact.merge("prev", "next") == "next"


class TestBackendAndBuffer:
    def test_test_backend_buffer_surface(self) -> None:
        from pytatui import Position, Rect, TestBackend

        backend = TestBackend(8, 2)
        assert backend.buffer.area == Rect(0, 0, 8, 2)
        assert backend.cursor_position == Position(0, 0)
        assert backend.cursor_visible is False

    def test_test_backend_renders_lines_into_its_buffer(self) -> None:
        from pytatui import TestBackend

        backend = TestBackend.with_lines(["ab", "cd"])
        assert backend.to_string() == "ab\ncd"
        backend.assert_buffer_lines(["ab", "cd"])

    def test_test_backend_assertions_detect_mismatches(self) -> None:
        from pytatui import Position, TestBackend

        with pytest.raises(AssertionError):
            TestBackend(4, 1).assert_buffer_lines(["zzzz"])
        with pytest.raises(AssertionError):
            TestBackend(4, 1).assert_cursor_position(Position(1, 1))

    def test_test_backend_resize_and_clear(self) -> None:
        from pytatui import Rect, TestBackend

        backend = TestBackend(8, 2)
        backend.resize(4, 1)
        assert backend.buffer.area == Rect(0, 0, 4, 1)
        backend.clear()
        assert backend.to_string() == "    "

    def test_widget_output_written_into_a_buffer(self) -> None:
        from pytatui import Buffer, Canvas, Line, Rect, Span

        buffer = Buffer.empty(Rect(0, 0, 8, 2))
        buffer.set_line(0, 0, Line.from_string("hello"))
        buffer.set_span(0, 1, Span("xy"))
        assert buffer.get_string(0, 0, 8) == "hello   "
        assert buffer.get_string(0, 1, 8) == "xy      "

        canvas = Canvas(10, 5)
        canvas.draw_line(0.0, 0.0, 5.0, 5.0)
        canvas.draw_point(1.0, 1.0)
        assert canvas.len == 2

    def test_buffer_cell_roundtrip(self) -> None:
        from pytatui import BufferCell, Color, Style

        cell = BufferCell()
        assert cell.symbol == " "
        assert cell.skip is False

        cell.set_symbol("x")
        assert cell.symbol == "x"
        cell.set_char("y")
        assert cell.symbol == "y"

        cell.set_fg(Color.red())
        assert cell.fg == Color.red()
        assert isinstance(cell.style(), Style)

        cell.set_skip(True)
        assert cell.skip is True

    def test_buffer_cell_equality(self) -> None:
        from pytatui import BufferCell

        assert BufferCell("a") == BufferCell("a")
        assert BufferCell("a") != BufferCell("b")

    def test_buffer_get_returns_cells(self) -> None:
        from pytatui import Buffer, BufferCell, Rect

        buffer = Buffer.empty(Rect(0, 0, 4, 2))
        assert isinstance(buffer.get(0, 0), BufferCell)
        assert buffer.cell(99, 99) is None
        with pytest.raises(IndexError):
            buffer.get(99, 99)


class TestLayoutAndGeometry:
    def test_layout_vertical_and_horizontal_splits(self) -> None:
        from pytatui import Constraint, Layout, Rect

        area = Rect(0, 0, 10, 4)
        rows = Layout.vertical([Constraint.length(1), Constraint.fill(1)]).split(area)
        assert [rect.height for rect in rows] == [1, 3]

        columns = Layout.horizontal(
            [Constraint.percentage(50), Constraint.percentage(50)]
        ).split(area)
        assert [rect.width for rect in columns] == [5, 5]

    def test_layout_flex_and_spacers(self) -> None:
        from pytatui import Constraint, Flex, Layout, Rect

        area = Rect(0, 0, 10, 4)
        layout = Layout.vertical([Constraint.fill(1), Constraint.fill(1)])
        layout = layout.flex(Flex.SpaceEvenly).spacing(1)
        assert len(layout.split(area)) == 2
        areas, spacers = layout.split_with_spacers(area)
        assert len(areas) == 2
        assert len(spacers) == 3

    def test_rect_helpers(self) -> None:
        from pytatui import Constraint, Margin, Offset, Position, Rect, Size

        rect = Rect(0, 0, 10, 4)
        assert len(rect.rows()) == 4
        assert len(rect.columns()) == 10
        assert len(rect.positions()) == 40
        assert rect.as_position() == Position(0, 0)
        assert rect.as_size() == Size(10, 4)

        assert isinstance(rect.outer(Margin(1, 1)), Rect)
        assert rect.offset(Offset(1, 2)) == Rect(1, 2, 10, 4)
        assert rect.resize(Size(5, 2)) == Rect(0, 0, 5, 2)
        assert isinstance(
            rect.centered(Constraint.percentage(50), Constraint.percentage(50)), Rect
        )
        assert rect.intersects(Rect(5, 0, 10, 4))
        assert rect.contains(Position(1, 1))
        assert rect.intersection(Rect(20, 0, 2, 2)) is None
        assert rect.union(Rect(20, 0, 2, 2)) == Rect(0, 0, 22, 4)

    def test_direction_constraint_spacing_helpers(self) -> None:
        from pytatui import (
            Constraint,
            Direction,
            Layout,
            Margin,
            Offset,
            Position,
            Rect,
            Size,
            Spacing,
        )

        assert Direction.Vertical.perpendicular() == Direction.Horizontal
        assert Constraint.percentage(50).apply(10) == 5
        assert len(Constraint.from_lengths([1, 2])) == 2
        assert Spacing.space(1).is_space()
        assert Spacing.overlap(1).is_overlap()
        assert (Margin(1, 2).horizontal, Margin(1, 2).vertical) == (1, 2)
        assert (Offset(3, 4).x, Offset(3, 4).y) == (3, 4)
        assert (Position(3, 4).x, Position(3, 4).y) == (3, 4)
        assert Size(3, 4).area() == 12
        assert Size.zero().width == 0
        assert len(Layout.vertical([Constraint.fill(1)]).split(Rect(0, 0, 4, 2))) == 1


class TestBootstrapTypes:
    def test_viewport_and_terminal_options(self) -> None:
        from pytatui import Rect, TerminalOptions, Viewport

        assert Viewport.fullscreen().name == "fullscreen"
        assert Viewport.inline(3).name == "inline"
        assert Viewport.inline(3).height == 3
        assert Viewport.fixed(Rect(0, 0, 4, 2)).area == Rect(0, 0, 4, 2)

        options = TerminalOptions()
        assert options.viewport.name == "fullscreen"
        assert options.with_viewport(Viewport.inline(2)).viewport.name == "inline"

    def test_window_size_and_backend_clear_type(self) -> None:
        from pytatui import BackendClearType, CrosstermBackend, Size, WindowSize

        window = WindowSize(100, 40)
        assert (window.width, window.height) == (100, 40)
        assert (window.columns, window.rows) == (100, 40)
        assert window.columns_rows == Size(100, 40)
        assert WindowSize(1, 2, 3, 4).pixels == Size(3, 4)

        assert BackendClearType.All.name == "All"
        assert isinstance(CrosstermBackend(), CrosstermBackend)


class TestPollReadAndTerminalHelpers:
    def test_poll_and_read_are_exported(self) -> None:
        import pytatui

        assert callable(pytatui.poll)
        assert callable(pytatui.read)
        # Non-blocking poll: must return a bool without waiting for input.
        # Headless environments (e.g. CI without a TTY) cannot open an input
        # reader; crossterm reports that as BackendError, which is accepted.
        try:
            result = pytatui.poll(0)
        except pytatui.BackendError:
            return
        assert isinstance(result, bool)

    def test_terminal_helpers_are_exported(self) -> None:
        import pytatui

        helpers = [
            "init",
            "init_with_options",
            "try_init",
            "try_init_with_options",
            "restore",
            "try_restore",
            "run",
            "terminal_size",
            "window_size",
            "cursor_position",
            "enable_raw_mode",
            "disable_raw_mode",
            "is_raw_mode_enabled",
            "flush",
            "force_color_output",
            "supports_keyboard_enhancement",
            "supports_ansi",
            "is_tty",
            "available_color_count",
            "style",
        ]
        missing = [name for name in helpers if not callable(getattr(pytatui, name, None))]
        assert missing == []

    def test_safe_terminal_queries(self) -> None:
        import pytatui

        assert isinstance(pytatui.is_raw_mode_enabled(), bool)
        assert isinstance(pytatui.supports_ansi(), bool)
        assert isinstance(pytatui.is_tty(), bool)
        assert isinstance(pytatui.available_color_count(), int)

        styled = pytatui.style("hello")
        assert styled.content == "hello"


class TestColorSpaces:
    def test_from_hsl_known_values(self) -> None:
        from pytatui import Color

        assert Color.from_hsl(0.0, 1.0, 0.5) == Color.rgb(255, 0, 0)
        assert Color.from_hsl(120.0, 1.0, 0.5) == Color.rgb(0, 255, 0)
        assert Color.from_hsl(240.0, 1.0, 0.5) == Color.rgb(0, 0, 255)
        assert Color.from_hsl(0.0, 0.0, 0.0) == Color.rgb(0, 0, 0)
        assert Color.from_hsl(0.0, 0.0, 1.0) == Color.rgb(255, 255, 255)
        assert Color.from_hsl(0.0, 0.0, 0.5) == Color.rgb(128, 128, 128)
        assert Color.from_hsl(120.0, 0.5, 0.75) == Color.rgb(159, 223, 159)

    def test_from_hsl_wraps_hue_and_clamps_components(self) -> None:
        from pytatui import Color

        green = Color.from_hsl(120.0, 1.0, 0.5)
        assert Color.from_hsl(480.0, 1.0, 0.5) == green
        assert Color.from_hsl(-240.0, 1.0, 0.5) == green
        assert Color.from_hsl(0.0, 2.0, 0.5) == Color.rgb(255, 0, 0)
        assert Color.from_hsl(0.0, -1.0, 0.5) == Color.rgb(128, 128, 128)
        assert Color.from_hsl(0.0, 0.5, 1.5) == Color.rgb(255, 255, 255)
        assert Color.from_hsl(0.0, 0.5, -1.0) == Color.rgb(0, 0, 0)

    def test_from_hsluv_known_values(self) -> None:
        from pytatui import Color

        assert Color.from_hsluv(0.0, 0.0, 0.0) == Color.rgb(0, 0, 0)
        assert Color.from_hsluv(0.0, 0.0, 100.0) == Color.rgb(255, 255, 255)
        assert Color.from_hsluv(0.0, 0.0, 50.0) == Color.rgb(119, 119, 119)
        assert Color.from_hsluv(0.0, 0.0, 75.0) == Color.rgb(185, 185, 185)
        # Pure red/blue live at these HSLuv hues; the values are the ones
        # upstream ratatui documents for `Color::from_hsluv`.
        assert Color.from_hsluv(12.18, 100.0, 53.2) == Color.rgb(255, 0, 0)
        assert Color.from_hsluv(-94.13, 100.0, 32.3) == Color.rgb(0, 0, 255)
        assert Color.from_hsluv(120.0, 50.0, 75.0) == Color.rgb(147, 198, 129)
        assert Color.from_hsluv(0.0, 100.0, 75.0) == Color.rgb(255, 156, 177)
        # HSLuv separates lightness from saturation: hue 0/120 at L=50 are a
        # pink-red and a dark green, not pure red/green (those are at 12.18°
        # with L~53 and at ~127.7° with L~88 respectively).
        assert Color.from_hsluv(0.0, 100.0, 50.0) == Color.rgb(234, 0, 100)
        assert Color.from_hsluv(120.0, 100.0, 50.0) == Color.rgb(63, 135, 0)

    def test_from_hsluv_wraps_hue_and_clamps_components(self) -> None:
        from pytatui import Color

        expected = Color.from_hsluv(120.0, 50.0, 75.0)
        assert Color.from_hsluv(480.0, 50.0, 75.0) == expected
        assert Color.from_hsluv(-240.0, 50.0, 75.0) == expected
        assert Color.from_hsluv(0.0, 150.0, 75.0) == Color.rgb(255, 156, 177)
        assert Color.from_hsluv(0.0, -50.0, 75.0) == Color.rgb(185, 185, 185)


class TestColorParsing:
    def test_from_str_named_colors_and_aliases(self) -> None:
        from pytatui import Color

        assert Color.from_str("red") == Color.red()
        assert Color.from_str("RED") == Color.red()
        assert Color.from_str("light red") == Color.light_red()
        assert Color.from_str("light-red") == Color.light_red()
        assert Color.from_str("light_red") == Color.light_red()
        assert Color.from_str("bright red") == Color.light_red()
        assert Color.from_str("dark_grey") == Color.dark_gray()
        assert Color.from_str("lightblack") == Color.dark_gray()
        assert Color.from_str("silver") == Color.gray()
        assert Color.from_str("lightwhite") == Color.white()
        assert Color.from_str("reset") == Color.reset()

    def test_from_str_indexed_and_rgb_forms(self) -> None:
        from pytatui import Color

        assert Color.from_str("196") == Color.indexed(196)
        assert Color.from_str("#FF8000") == Color.rgb(255, 128, 0)
        assert Color.from_str("#ff8000") == Color.rgb(255, 128, 0)
        assert Color.from_str("#F80") == Color.rgb(255, 136, 0)
        assert Color.from_str("indexed:196") == Color.indexed(196)
        assert Color.from_str("rgb:255,128,0") == Color.rgb(255, 128, 0)

    def test_parse_is_an_alias_of_from_str(self) -> None:
        from pytatui import Color

        for text in ("blue", "bright-white", "42", "#00FF00", "indexed:7"):
            assert Color.parse(text) == Color.from_str(text)

    def test_invalid_input_raises_parse_color_error(self) -> None:
        from pytatui import Color, ParseColorError, PytatuiError

        assert issubclass(ParseColorError, PytatuiError)
        for bad in ("invalid_color", "abcdef0", "#abcdef00", "#1🦀2", "resets", ""):
            with pytest.raises(ParseColorError, match="Failed to parse Colors"):
                Color.from_str(bad)
            with pytest.raises(ParseColorError):
                Color.parse(bad)

    def test_parse_color_error_is_exported(self) -> None:
        import pytatui

        assert "ParseColorError" in pytatui.__all__
        assert pytatui.ParseColorError.__name__ == "ParseColorError"


class TestEventStream:
    def test_stream_is_a_non_blocking_iterator(self) -> None:
        from pytatui import BackendError, Event, EventStream

        stream = EventStream()
        assert repr(stream) == "EventStream()"
        assert iter(stream) is stream
        try:
            event = stream.next_event(0)
        except BackendError:
            return  # headless environment: no input reader available
        assert event is None or isinstance(event, Event)

    def test_next_event_with_short_timeout_never_hangs(self) -> None:
        from pytatui import BackendError, Event, EventStream

        try:
            event = EventStream().next_event(1)
        except BackendError:
            return  # headless environment: no input reader available
        assert event is None or isinstance(event, Event)

