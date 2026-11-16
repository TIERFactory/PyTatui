"""Build the compact reference from the public declarations and installed API."""

from __future__ import annotations

import argparse
import ast
import copy
import inspect
import re
from collections.abc import Mapping
from pathlib import Path

import pytatui

ROOT = Path(__file__).resolve().parents[1]
DOCS = ROOT / "documentation"
STUB = ROOT / "python" / "pytatui" / "_pytatui.pyi"

# Each exported class, alias, and function belongs to exactly one topic.
TOPICS = {
    "terminal.md": (
        "Terminal and backends",
        """
        Terminal Frame CompletedFrame TerminalOptions Viewport DefaultTerminal
        TestBackend CrosstermBackend WindowSize BackendClearType AsyncTerminal
        """,
        """
        init init_with_options try_init try_init_with_options restore try_restore run
        run_app run_app_async managed_input_modes cursor_position terminal_size
        window_size enable_raw_mode disable_raw_mode is_raw_mode_enabled is_tty
        """,
    ),
    "events.md": (
        "Events and input",
        """
        KeyEvent Event KeyCode KeyModifiers KeyEventKind KeyEventState MediaKeyCode
        ModifierKeyCode MouseButton MouseEventKind MouseEvent KeyboardEnhancementFlags
        EventStream
        """,
        "poll read supports_keyboard_enhancement",
    ),
    "commands.md": (
        "Terminal commands and ANSI",
        """
        PushKeyboardEnhancementFlags PopKeyboardEnhancementFlags EnableMouseCapture
        DisableMouseCapture EnableBracketedPaste DisableBracketedPaste
        EnableFocusChange DisableFocusChange MoveTo MoveToColumn MoveToRow
        MoveToNextLine MoveToPreviousLine MoveUp MoveDown MoveLeft MoveRight SavePosition
        RestorePosition Hide Show EnableBlinking DisableBlinking SetCursorStyle
        ClearTerminal ClearType TerminalClearType ScrollUp ScrollDown SetTitle SetSize
        EnterAlternateScreen LeaveAlternateScreen EnableLineWrap DisableLineWrap
        BeginSynchronizedUpdate EndSynchronizedUpdate CopyToClipboard ClipboardSelection
        ClipboardType AnsiColor AnsiColors AnsiContentStyle Colored StyledContent
        TextAttribute Attributes Print PrintStyledContent SetForegroundColor
        SetBackgroundColor SetUnderlineColor SetColors SetStyle ResetColor SetAttribute
        SetAttributes
        """,
        "flush supports_ansi available_color_count force_color_output style command_ansi queue execute",
    ),
    "text-style.md": (
        "Text and styling",
        "Color Modifier Style Span Line Text StyledGrapheme Masked",
        "",
    ),
    "layout-buffer.md": (
        "Layout and buffers",
        """
        Rect Constraint Direction Alignment HorizontalAlignment VerticalAlignment Layout
        Flex Margin Offset Position Size Spacing Columns Positions Rows Buffer BufferCell
        BufferDiff CellDiffOption
        """,
        "",
    ),
    "widgets.md": (
        "Widgets",
        """
        Block Paragraph Wrap Borders BorderType Padding Shadow Dimmed TitlePosition Fill
        Clear RatatuiLogo RatatuiLogoSize RatatuiMascot MascotEyeColor List ListState
        ListItem ListDirection Table TableState Row Cell HighlightSpacing Tabs Gauge
        LineGauge BarChart BarGroup Bar Sparkline SparklineBar RenderDirection Scrollbar
        ScrollbarState ScrollbarOrientation ScrollDirection
        """,
        "dimmed",
    ),
    "graphics-calendar.md": (
        "Charts, canvas, and calendar",
        """
        Chart Axis Dataset GraphType LegendPosition Marker Canvas CanvasLine Circle
        Rectangle Points FilledLine Label Painter Context Map MapResolution Monthly
        CalendarDate CalendarEventStore
        """,
        "",
    ),
    "symbols-palettes.md": (
        "Symbols and palettes",
        """
        BorderSet BarSet ScrollbarSet BlockSet LineSet Palette AccentedPalette
        NonAccentedPalette MergeStrategy
        """,
        "",
    ),
    "prompts-errors.md": (
        "Prompts and errors",
        """
        TextPrompt PasswordPrompt TextState TextRenderStyle PromptStatus PytatuiError
        BackendError LayoutError RenderError AsyncError StyleError ParseColorError
        """,
        "prompt_text prompt_password",
    ),
}

CLASS_NOTES = {
    "Terminal": (
        "Thread-affine: create and use on the same thread. A real terminal needs a TTY. "
        "`with_backend` copies the supplied `TestBackend`; inspect or edit the terminal's "
        "own backend. `draw` can flush partial output when a callback fails; `try_draw` "
        "discards failed callback buffer edits."
    ),
    "AsyncTerminal": (
        "Use as an async context manager. Operations require an active terminal and "
        "run on the event-loop thread; do not share it between threads. `inline_height` "
        "and `options` are mutually exclusive."
    ),
    "Frame": (
        "Valid only during its draw callback. Built-in stateful pairs are "
        "`List`/`ListState`, `Table`/`TableState`, and `Scrollbar`/`ScrollbarState`. "
        "Custom widgets implement `render(area, buffer)` or "
        "`render(area, buffer, state)`."
    ),
    "TestBackend": (
        "In-memory backend; `draw` is a single-frame helper. For persistent frame "
        "state, use `Terminal.with_backend` and inspect its own backend copy."
    ),
    "Buffer": (
        "`get`, `get_mut`, `cell_mut`, and `content` expose detached cells. "
        "Commit edits with `set_cell` or the appropriate edit method. "
        "Dimensions and coordinates are terminal cells."
    ),
    "BufferCell": "Cells retrieved from a buffer are detached copies; commit changes to the buffer.",
    "EventStream": "Use only one Crossterm event reader at a time.",
    "KeyEvent": "`code` is a string, not a `KeyCode` instance.",
    "Block": (
        "`Block()` has no borders or titles. Builder methods return a new block. "
        "Titles accept `str`, `Span`, `Line`, or single-line `Text`; "
        "multiple titles are accumulated."
    ),
    "Paragraph": (
        "`text` must be `Text`; use `from_string` for plain strings. Builder methods "
        "return a new paragraph. Wrapping is disabled until enabled."
    ),
    "Style": (
        "Style builders return new styles. Named color methods set the foreground; "
        "`on_*` methods set the background; `not_*` methods remove modifiers."
    ),
    "Wrap": "`Wrap()` defaults to `trim=False`; `Paragraph.wrap()` defaults to `trim=True`.",
    "List": "Builder methods return a new list widget; selection state is held separately.",
    "ListState": (
        "Selection and scroll methods mutate state; `with_*` methods return copies. "
        "`select(None)` resets the offset, unlike assigning `selected = None`."
    ),
    "Table": "Builder methods return a new table widget; selection state is held separately.",
    "TableState": (
        "Selection and scroll methods mutate state; `with_*` methods return copies. "
        "Rows, columns, and cells have separate selection accessors."
    ),
    "ListItem": "Builder methods return a new item.",
    "Row": "Builder methods return a new row.",
    "Cell": "Builder methods return a new cell.",
    "Bar": "Builder methods return a new bar.",
    "BarGroup": "Builder methods return a new group.",
    "BarChart": "Builder methods return a new chart.",
    "Sparkline": "Builder methods return a new sparkline.",
    "Scrollbar": (
        "Builder methods return a new scrollbar. Default orientation is `VerticalRight`. "
        "A scrollbar is rendered with `ScrollbarState`."
    ),
    "ScrollbarState": (
        "`content_length`, `position`, and `viewport_content_length` return copies; "
        "scroll and navigation methods mutate the current state. A viewport content "
        "length of zero uses the rendered track length."
    ),
    "Gauge": (
        "Builder methods return a new gauge. Accepted `percent` values above 100 "
        "are clamped at 100; `ratio` is clamped "
        "to 0–1 and NaN raises `ValueError`. "
        "`label` accepts at most one styled span."
    ),
    "LineGauge": "Builder methods return a new gauge. `ratio` is clamped to 0–1; NaN raises `ValueError`.",
    "Tabs": "Builder methods return new tabs. `divider` accepts at most one styled span.",
    "Shadow": "`custom` and `new` accept `Dimmed`, not arbitrary Python cell-effect callbacks.",
    "Canvas": (
        "Shape additions via `draw`/`draw_line`/`draw_point`/`draw_rect` mutate the canvas. "
        "`print` also appends a label. Configuration methods including `paint` return a "
        "new canvas. Callbacks are invoked during rendering and their exceptions propagate. "
        "The default marker is `Braille`; unset bounds are `[0, max(width, 1)]` and "
        "`[0, max(height, 1)]`."
    ),
    "Map": "Builder methods return new maps. Default resolution is `Low` and default color is white.",
    "CalendarDate": "`today` uses UTC; `today_local` uses local time with UTC fallback.",
    "CalendarEventStore": (
        "`add_today` uses UTC; `add_today_local` uses local time. `today` and "
        "`today_highlighted` use local time; `today_utc` is explicit."
    ),
    "Monthly": (
        "A store remains live between renders and is snapshotted once per render. "
        "A callable or object with `get_style(date)` may supply date styles."
    ),
    "Axis": "Builder methods return a new axis.",
    "Dataset": "Builder methods return a new dataset.",
    "Chart": "Builder methods return a new chart.",
    "Color": (
        "`from_hsl` uses hue in degrees and saturation/lightness in 0–1; "
        "`from_hsluv` uses hue in degrees and saturation/lightness in 0–100. "
        "Both wrap hue and clamp saturation/lightness. "
        "`rgb_components` is `None` for non-RGB colors."
    ),
    "Line": (
        "Text builders return new lines; `push_span` and `set_span` mutate the line. "
        "`width` uses upstream Unicode string-width semantics; `rendered_width` "
        "measures non-control buffer cells."
    ),
    "Text": (
        "Text builders return new values; `push_*` and `set_line` mutate the text. "
        "`width` uses upstream Unicode string-width semantics; `rendered_width` "
        "measures non-control buffer cells."
    ),
    "Span": (
        "Text builders return new spans. `width` uses upstream Unicode string-width "
        "semantics; `rendered_width` measures non-control buffer cells."
    ),
    "Layout": (
        "Builder methods return new layouts. An integer constraint is treated as "
        "`Constraint.length`; the default direction is vertical."
    ),
    "Constraint": (
        "Solver priorities are `min`, `max`, `length`, `percentage`, `ratio`, then `fill`. "
        "Percentages and ratios apply to the whole available space, not just the remainder."
    ),
}

MEMBER_NOTES = {
    ("Block", "title"): "Add a title and return a new block; the original is unchanged.",
    ("Paragraph", "wrap"): (
        "Enable or disable word wrapping. `trim` controls leading whitespace "
        "on wrapped lines. Returns a new paragraph."
    ),
    ("Paragraph", "from_string"): "Create a paragraph from a plain string.",
    ("Paragraph", "block"): "Return a paragraph with the given enclosing block.",
    ("Paragraph", "style"): "Return a paragraph with the given style.",
    ("Paragraph", "scroll"): "Return a paragraph scrolled by `y` rows and `x` columns.",
    ("Paragraph", "alignment"): (
        "Set text alignment: `center` or `right`; other strings fall back to left."
    ),
    ("Paragraph", "left_aligned"): "Return a left-aligned paragraph.",
    ("Paragraph", "centered"): "Return a centered paragraph.",
    ("Paragraph", "right_aligned"): "Return a right-aligned paragraph.",
    ("Colored", "foreground"): "Create a foreground color value.",
    ("Colored", "background"): "Create a background color value.",
    ("Colored", "underline"): "Create an underline color value; terminal support varies.",
    ("Colored", "parse_ansi"): (
        "Parse color parameters inside an ANSI SGR sequence, without `ESC[` or `m`; "
        "return `None` for invalid or unsupported values."
    ),
    (
        "Colored",
        "ansi_color_disabled",
    ): "Return whether the `NO_COLOR` environment variable is nonempty.",
    ("Colored", "ansi_color_disabled_memoized"): (
        "Return the cached color-disabled flag, initially derived from `NO_COLOR`."
    ),
    ("Colored", "set_ansi_color_disabled"): "Override the cached color-disabled flag process-wide.",
    ("Colored", "kind"): "`foreground`, `background`, or `underline`.",
    ("Colored", "color"): "The associated ANSI color.",
    ("Rect", "area"): "Return the rectangle's width multiplied by its height, in cells.",
    ("Rect", "is_empty"): "Return whether the rectangle has zero area.",
    ("Rect", "intersection"): "Return the overlapping rectangle, or `None` if there is no overlap.",
    ("Rect", "union"): "Return the smallest rectangle covering both rectangles.",
    ("Constraint", "length"): "Request a fixed length in cells.",
    ("Constraint", "percentage"): "Request a percentage of the available length.",
    ("Constraint", "fill"): "Share excess space in proportion to this fill weight.",
    ("Constraint", "min"): "Request at least this many cells.",
    ("Constraint", "max"): "Request at most this many cells.",
    (
        "Constraint",
        "ratio",
    ): "Request the given numerator/denominator fraction of the available length.",
    ("Constraint", "apply"): (
        "Resolve one constraint against `length`; unlike layout `fill`, this treats fill as a length. "
        "A zero ratio denominator is treated as one."
    ),
    ("Layout", "constraints"): "Replace constraints; plain integers represent fixed lengths.",
    ("Layout", "direction"): "Set the split direction.",
    ("Layout", "flex_mode"): (
        "Set `legacy`, `start`, `end`, `center`, `space_between`, `space_evenly`, or "
        "`space_around`; unrecognized strings use `start`."
    ),
    ("Layout", "spacing"): (
        "Set a gap (positive), overlap (negative), or `Spacing`. Magnitude above 32767 "
        "raises `ValueError`."
    ),
    ("Span", "style"): "A copy of the explicitly assigned style, or `None`.",
    ("Line", "from_string"): "Create a line from the string; embedded newlines are removed.",
    ("Text", "from_string"): "Create text by splitting the string into lines.",
    ("Text", "height"): "Number of lines.",
    ("ListItem", "from_text"): "Create a list item from a copy of the given styled text.",
    (
        "ListState",
        "select",
    ): "Select an index, or clear the selection and reset the offset with `None`.",
    ("TableState", "select"): "Select a row index, or clear row selection with `None`.",
    ("TableState", "select_cell"): (
        "Select a `(row, column)` cell; `None` clears both selections and resets the row offset."
    ),
    ("Tabs", "select"): "Select a tab index, or deselect with `None`.",
    ("Tabs", "divider"): "Set the divider between tabs; it may contain at most one styled span.",
    ("Tabs", "padding"): "Set the text drawn to the left and right of each tab title.",
    ("Table", "column_widths"): "Replace the column width constraints; alias of `widths`.",
    ("Table", "column_spacing"): "Set the number of cells between columns.",
    ("Row", "height"): "Set the content height in terminal rows.",
    ("Row", "from_strings"): "Create a row with one cell for each string.",
    ("BarChart", "data"): "Append a non-empty bar group; an empty group is ignored.",
    ("BarChart", "bar_width"): "Set the width of each bar in terminal cells.",
    ("BarChart", "bar_gap"): "Set the gap between bars in terminal cells.",
    ("BarChart", "group_gap"): "Set the gap between groups in terminal cells.",
    ("Bar", "text_value"): "Set the displayed value text without changing the numeric value.",
    ("Gauge", "percent"): "Set progress in percent; accepted values above 100 are clamped.",
    ("Gauge", "ratio"): "Set progress as a ratio, clamped to 0–1; NaN raises `ValueError`.",
    ("Gauge", "use_unicode"): "Enable or disable Unicode block symbols for finer progress.",
    ("LineGauge", "percent"): "Set progress in percent; accepted values above 100 are clamped.",
    ("LineGauge", "ratio"): "Set progress as a ratio, clamped to 0–1; NaN raises `ValueError`.",
    ("Scrollbar", "orientation"): (
        "Set orientation and restore visible symbols to its defaults; explicitly hidden parts remain hidden."
    ),
    ("Scrollbar", "thumb_style"): "Return a scrollbar with the specified thumb style.",
    ("Scrollbar", "track_style"): "Return a scrollbar with the specified track style.",
    ("Scrollbar", "begin_style"): "Return a scrollbar with the specified begin-symbol style.",
    ("Scrollbar", "end_style"): "Return a scrollbar with the specified end-symbol style.",
    (
        "Canvas",
        "draw_line",
    ): "Append a white line between the two canvas coordinates; mutates the canvas.",
    ("Canvas", "draw_point"): "Append a white point at the canvas coordinates; mutates the canvas.",
    (
        "Canvas",
        "draw_rect",
    ): "Append a white rectangle at the canvas coordinates; mutates the canvas.",
    (
        "Canvas",
        "clear",
    ): "Remove recorded shapes and labels; the paint callback remains configured.",
    ("Canvas", "len"): "Number of recorded shapes and labels; excludes the paint callback.",
    (
        "Canvas",
        "x_bounds",
    ): "Set the horizontal coordinate range; `bounds` must contain exactly two values.",
    (
        "Canvas",
        "y_bounds",
    ): "Set the vertical coordinate range; `bounds` must contain exactly two values.",
    ("Axis", "title"): "Set the axis title.",
    ("Axis", "bounds"): "Set the minimum and maximum axis values.",
    ("Axis", "labels"): "Replace the axis labels.",
    ("Axis", "labels_alignment"): (
        "Set label alignment. Strings must be `left`, `center`, or `right`; "
        "invalid strings raise `ValueError`."
    ),
    ("Dataset", "data"): "Replace the dataset's `(x, y)` points.",
    ("Dataset", "name"): "Set the dataset name shown in the legend.",
    ("Dataset", "marker"): "Set the marker used to draw dataset points.",
    ("Dataset", "graph_type"): "Set the dataset's graph type.",
    ("Chart", "add_dataset"): "Append a dataset.",
    ("Chart", "datasets"): "Replace all datasets.",
    ("Chart", "hidden_legend_constraints"): (
        "Set the width and height constraints used to decide when the legend is hidden."
    ),
    ("Chart", "legend_position"): "Set legend position, or hide the legend with `None`.",
    ("Chart", "x_axis"): "Set the horizontal axis.",
    ("Chart", "y_axis"): "Set the vertical axis.",
    ("Map", "resolution"): "Return a map with the specified resolution.",
    ("Map", "color"): "Return a map with the specified color.",
    ("Color", "from_str"): (
        "Parse named colors, decimal indexes, `#RRGGBB`, `#RGB`, `indexed:<n>`, or "
        "`rgb:<r>,<g>,<b>`; invalid text raises `ParseColorError`."
    ),
    ("LineGauge", "line_set"): (
        "Set both symbols from a `LineSet` or a string: `double` and `thick` select "
        "those sets; other strings select the normal set."
    ),
    (
        "Frame",
        "buffer_mut",
    ): "Return a detached buffer copy; commit with `set_buffer` or `edit_buffer`.",
    ("Terminal", "current_buffer_mut"): (
        "Return a detached buffer copy; commit with `set_current_buffer` or `edit_current_buffer`."
    ),
    ("Terminal", "draw"): (
        "Render a frame and return its snapshot. A callback error propagates after "
        "partially rendered output can be flushed."
    ),
    ("Terminal", "try_draw"): (
        "Render a frame and return its snapshot; discard callback buffer edits if the callback fails."
    ),
    ("Terminal", "poll_event"): "Poll for a key press only; other event types are not returned.",
    ("Terminal", "poll_events"): "Poll and return all pending event types.",
    ("AsyncTerminal", "poll_event"): "Asynchronously poll for a key press only.",
    ("AsyncTerminal", "poll_events"): "Asynchronously poll all pending event types.",
    ("ListState", "selected"): (
        "Selected index; assignment does not reset the offset. `select(None)` does."
    ),
    (None, "managed_input_modes"): (
        "Returns a context manager, despite the generator annotation. Use inside an "
        "active terminal; it disables the modes it enabled on exit. Do not overlap guards."
    ),
    (None, "run_app"): (
        "`ui_fn` renders each frame. `on_key` receives key presses; `on_event` receives "
        "all events. Return `True` from a handler to stop. `fps=0` raises `ZeroDivisionError`."
    ),
    (None, "run_app_async"): (
        "Async counterpart of `run_app`; handlers return `True` to stop. "
        "`ui_fn` is synchronous and runs on the event-loop thread."
    ),
}

ALIASES = {"DefaultTerminal": "Terminal", "TerminalClearType": "ClearType"}
VERSION_EXPORTS = {"__version__", "__ratatui_version__"}

COMMON_METHOD_NOTES = {
    "block": "Return a copy with the specified enclosing block.",
    "style": "Return a copy with the specified style.",
    "styled": "Return a copy with the specified style.",
    "highlight_style": "Set the style used for the selection highlight.",
    "highlight_symbol": "Set the symbol displayed with the selection.",
    "direction": "Set the rendering direction.",
    "repeat_highlight_symbol": "Control whether the highlight symbol repeats on multi-line items.",
    "select_next": "Move the selection to the next item; mutates the state.",
    "select_previous": "Move the selection to the previous item; mutates the state.",
    "select_first": "Move the selection to the first item; mutates the state.",
    "select_last": "Move the selection to the last item; mutates the state.",
    "header": "Set the table header row.",
    "footer": "Set the table footer row.",
    "max": "Set the maximum value used to scale the data.",
    "gauge_style": "Set the style used for the progress indicator.",
    "label": "Set the displayed label.",
    "bar_style": "Set the style used for bars.",
    "value_style": "Set the style used for displayed values.",
    "label_style": "Set the style used for labels.",
    "left_aligned": "Return a copy aligned to the left.",
    "centered": "Return a centered copy.",
    "right_aligned": "Return a copy aligned to the right.",
    "area": "Return the current terminal area.",
    "size": "Return the underlying terminal size.",
    "window_size": "Return the terminal window size.",
    "resize": "Resize the terminal viewport to the specified area.",
    "get_cursor_position": "Return the current cursor position.",
    "set_cursor_position": "Move the cursor to the specified position.",
    "clear": "Clear the terminal display.",
    "hide_cursor": "Hide the terminal cursor.",
    "show_cursor": "Show the terminal cursor.",
}

COMMON_METHOD_OWNERS = {
    "block": "Chart List Table Tabs Gauge LineGauge BarChart Sparkline",
    "style": "Chart Axis Dataset List ListItem Table Row Cell Tabs Gauge LineGauge BarChart Bar Sparkline",
    "styled": "Span Line Text",
    "highlight_style": "List Table Tabs",
    "highlight_symbol": "List Table",
    "direction": "List BarChart",
    "repeat_highlight_symbol": "List",
    "select_next": "ListState TableState",
    "select_previous": "ListState TableState",
    "select_first": "ListState TableState",
    "select_last": "ListState TableState",
    "header": "Table",
    "footer": "Table",
    "max": "BarChart Sparkline",
    "gauge_style": "Gauge LineGauge",
    "label": "Gauge LineGauge",
    "bar_style": "BarChart",
    "value_style": "BarChart Bar",
    "label_style": "BarChart",
    "left_aligned": "Line Text",
    "centered": "Line Text",
    "right_aligned": "Line Text",
    "area": "AsyncTerminal",
    "size": "AsyncTerminal",
    "window_size": "AsyncTerminal",
    "resize": "AsyncTerminal",
    "get_cursor_position": "AsyncTerminal",
    "set_cursor_position": "AsyncTerminal",
    "clear": "Terminal AsyncTerminal",
    "hide_cursor": "Terminal AsyncTerminal",
    "show_cursor": "Terminal AsyncTerminal",
}


def _parse(path: Path) -> ast.Module:
    return ast.parse(path.read_text(encoding="utf-8"), filename=str(path))


def _clean_doc(value: object) -> str:
    """Use the first prose paragraph, excluding examples and Rust-only links."""
    text = inspect.getdoc(value) or ""
    paragraphs = text.split("\n\n")
    first = paragraphs[0].strip() if paragraphs else ""
    if not first or first.startswith(("```", ">>>", "Args:", "Parameters:")):
        return ""
    first = re.sub(r"\s+", " ", first)
    first = re.sub(r"\[`([^`]+)`\]\([^)]+\)", r"`\1`", first)
    first = re.sub(r"\[`([^`]+)`\]", r"`\1`", first)
    first = re.sub(r":(?:class|meth|func|attr):`([^`]+)`", r"`\1`", first)
    return first.replace("``", "`")


def _literal(value: object) -> ast.expr | None:
    if value is None or isinstance(value, (bool, int, float, str, bytes, tuple)):
        try:
            return ast.parse(repr(value), mode="eval").body
        except SyntaxError:
            return None
    return None


def _signature(
    node: ast.FunctionDef | ast.AsyncFunctionDef,
    runtime: object,
    *,
    constructor: str | None = None,
    drop_self: bool = False,
) -> str:
    """Keep stub types and substitute actual runtime defaults for stub ellipses."""
    item = copy.deepcopy(node)
    item.decorator_list = []
    item.body = [ast.Pass()]
    parameters: Mapping[str, inspect.Parameter] = {}
    try:
        if callable(runtime):
            parameters = inspect.signature(runtime).parameters
    except (TypeError, ValueError):
        pass

    positional = item.args.posonlyargs + item.args.args
    start = len(positional) - len(item.args.defaults)
    for index, default in enumerate(item.args.defaults):
        name = positional[start + index].arg
        parameter = parameters.get(name)
        if (
            isinstance(default, ast.Constant)
            and default.value is Ellipsis
            and parameter is not None
            and parameter.default is not inspect.Parameter.empty
        ):
            item.args.defaults[index] = _literal(parameter.default) or default
    for index, kw_default in enumerate(item.args.kw_defaults):
        name = item.args.kwonlyargs[index].arg
        parameter = parameters.get(name)
        if (
            isinstance(kw_default, ast.Constant)
            and kw_default.value is Ellipsis
            and parameter is not None
            and parameter.default is not inspect.Parameter.empty
        ):
            item.args.kw_defaults[index] = _literal(parameter.default) or kw_default

    if drop_self:
        for args in (item.args.posonlyargs, item.args.args):
            if args and args[0].arg in {"self", "cls"}:
                del args[0]
                break
    if constructor:
        item.name = constructor
        item.returns = None
    header = ast.unparse(item).split(":\n    pass", 1)[0]
    return header.removeprefix("async def ").removeprefix("def ")


def _has_decorator(node: ast.FunctionDef | ast.AsyncFunctionDef, name: str) -> bool:
    return any(isinstance(item, ast.Name) and item.id == name for item in node.decorator_list)


def _is_setter(node: ast.FunctionDef | ast.AsyncFunctionDef) -> bool:
    return any(
        isinstance(item, ast.Attribute) and item.attr == "setter" for item in node.decorator_list
    )


def _member_description(owner: str, name: str, target: object) -> str:
    command_classes = TOPICS["commands.md"][1].split()
    if owner in command_classes and name == "queue":
        return "Write to stdout without explicitly flushing; stdout may flush independently."
    if owner in command_classes and name == "execute":
        return "Write to stdout and flush."
    if description := MEMBER_NOTES.get((owner, name)) or _clean_doc(target):
        return description
    if owner in {"Color", "Modifier"}:
        if owner == "Color":
            return "Return the named terminal color."
        if name == "is_empty":
            return "Return whether no modifier flags are set."
        if name == "is_all":
            return "Return whether all modifier flags are set."
        return "Return a set containing this modifier."
    if owner == "Style":
        if name.startswith("not_"):
            return "Return a style that removes this modifier."
        if name.startswith("on_"):
            return "Return a style with this background color."
        colors = {
            "black",
            "red",
            "green",
            "yellow",
            "blue",
            "magenta",
            "cyan",
            "gray",
            "dark_gray",
            "light_red",
            "light_green",
            "light_yellow",
            "light_blue",
            "light_magenta",
            "light_cyan",
            "white",
        }
        return (
            "Return a style with this foreground color."
            if name in colors
            else "Return a style that adds this modifier."
        )
    if owner in COMMON_METHOD_OWNERS.get(name, "").split():
        return COMMON_METHOD_NOTES[name]
    return ""


def _class_reference(node: ast.ClassDef) -> list[str]:
    runtime = getattr(pytatui, node.name)
    lines = [f"## `{node.name}`", ""]
    description = _clean_doc(runtime)
    if description:
        lines.extend([description, ""])
    if note := CLASS_NOTES.get(node.name):
        lines.extend([f"**Behavior:** {note}", ""])

    setters = {
        member.name
        for member in node.body
        if isinstance(member, (ast.FunctionDef, ast.AsyncFunctionDef)) and _is_setter(member)
    }
    for member in node.body:
        if isinstance(member, ast.AnnAssign) and isinstance(member.target, ast.Name):
            if not member.target.id.startswith("_"):
                lines.append(
                    f"- `{member.target.id}: {ast.unparse(member.annotation)}` — class attribute."
                )
            continue
        if not isinstance(member, (ast.FunctionDef, ast.AsyncFunctionDef)):
            continue
        if member.name.startswith("_") and not (
            member.name.startswith("__") and member.name.endswith("__")
        ):
            continue
        if _is_setter(member):
            continue
        if _has_decorator(member, "property"):
            type_name = ast.unparse(member.returns) if member.returns else "object"
            access = "read/write" if member.name in setters else "read-only"
            description = MEMBER_NOTES.get((node.name, member.name)) or _clean_doc(
                getattr(runtime, member.name, None)
            )
            suffix = f" {description}" if description else ""
            lines.append(f"- `{member.name}: {type_name}` — {access} property.{suffix}")
            continue

        constructor = node.name if member.name == "__init__" else None
        target = runtime if constructor else getattr(runtime, member.name, None)
        static = _has_decorator(member, "staticmethod")
        sig = _signature(member, target, constructor=constructor, drop_self=not static)
        prefix = "async " if isinstance(member, ast.AsyncFunctionDef) else ""
        kind = "static" if static else "constructor" if constructor else ""
        description = _member_description(node.name, member.name, target)
        if constructor:
            # The class docstring already describes construction; avoid repeating it.
            description = ""
        details = "; ".join(part for part in (kind, description) if part)
        lines.append(f"- `{prefix}{sig}`" + (f" — {details}" if details else ""))
    if lines[-1]:
        lines.append("")
    return lines


def _function_reference(node: ast.FunctionDef | ast.AsyncFunctionDef) -> str:
    runtime = getattr(pytatui, node.name)
    signature = _signature(node, runtime)
    prefix = "async " if isinstance(node, ast.AsyncFunctionDef) else ""
    description = MEMBER_NOTES.get((None, node.name)) or _clean_doc(runtime)
    return f"- `{prefix}{signature}`" + (f" — {description}" if description else "")


def build_reference() -> dict[str, str]:
    project = (ROOT / "pyproject.toml").read_text(encoding="utf-8")
    match = re.search(r'^version\s*=\s*"([^"]+)"', project, re.MULTILINE)
    if match is None or pytatui.__version__ != match.group(1):
        raise ValueError("Install the current project version before building its reference")
    stub = _parse(STUB)
    classes = {
        node.name: node
        for node in stub.body
        if isinstance(node, ast.ClassDef) and not node.name.startswith("_")
    }
    functions = {
        node.name: node
        for node in stub.body
        if isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef))
        and not node.name.startswith("_")
    }
    for path in (
        ROOT / "python" / "pytatui" / "app.py",
        ROOT / "python" / "pytatui" / "_terminal_modes.py",
    ):
        for node in _parse(path).body:
            if isinstance(node, ast.ClassDef) and node.name == "AsyncTerminal":
                classes[node.name] = node
            elif isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef)) and node.name in {
                "run_app",
                "run_app_async",
                "managed_input_modes",
            }:
                functions[node.name] = node

    constants = {
        node.target.id: node
        for node in stub.body
        if isinstance(node, ast.AnnAssign)
        and isinstance(node.target, ast.Name)
        and not node.target.id.startswith("_")
    }
    assigned_classes = [name for _, names, _ in TOPICS.values() for name in names.split()]
    assigned_functions = [name for _, _, names in TOPICS.values() for name in names.split()]
    if len(assigned_classes) != len(set(assigned_classes)):
        raise ValueError("A class is assigned to more than one topic")
    if len(assigned_functions) != len(set(assigned_functions)):
        raise ValueError("A function is assigned to more than one topic")
    if set(assigned_classes) != set(classes) | set(ALIASES):
        raise ValueError(
            f"Class topic mismatch: {set(assigned_classes) ^ (set(classes) | set(ALIASES))}"
        )
    if set(assigned_functions) != set(functions):
        raise ValueError(f"Function topic mismatch: {set(assigned_functions) ^ set(functions)}")
    documented = set(classes) | set(ALIASES) | set(functions) | set(constants) | VERSION_EXPORTS
    if documented != set(pytatui.__all__):
        raise ValueError(f"Package export mismatch: {documented ^ set(pytatui.__all__)}")

    result: dict[str, str] = {}
    for filename, (title, class_names, function_names) in TOPICS.items():
        lines = [f"# {title}", "", "[Index](README.md) · [Behavior and limits](behavior.md)", ""]
        if function_names.strip():
            lines.extend(["## Module functions", ""])
            for name in function_names.split():
                lines.append(_function_reference(functions[name]))
            lines.append("")
        for name in class_names.split():
            if name in ALIASES:
                lines.extend([f"## `{name}`", "", f"Alias of `{ALIASES[name]}`.", ""])
            else:
                lines.extend(_class_reference(classes[name]))
        if filename == "symbols-palettes.md":
            lines.extend(
                [
                    "## Constants",
                    "",
                    "Names are exported from `pytatui`. String values are shown literally; "
                    "symbol sets and palettes expose their fields through their respective classes. "
                    "Pixel tables are lists indexed by their pattern bit mask.",
                    "",
                ]
            )
            for name, node in constants.items():
                value = getattr(pytatui, name)
                annotation = ast.unparse(node.annotation)
                extra = f" = {value!r}" if isinstance(value, str) else ""
                if isinstance(value, list):
                    extra = f"; length {len(value)}"
                lines.append(f"- `{name}: {annotation}{extra}`")
            lines.append("")
        result[filename] = "\n".join(lines)
    return result


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="fail if generated files differ")
    parser.add_argument("--output", type=Path, default=DOCS, help="output directory")
    args = parser.parse_args()
    documents = build_reference()
    if args.check:
        stale = [
            name
            for name, text in documents.items()
            if not (args.output / name).is_file()
            or (args.output / name).read_text(encoding="utf-8") != text
        ]
        if stale:
            print("Missing or stale reference files: " + ", ".join(stale))
            return 1
        print(f"Reference is current: {len(documents)} topic files.")
        return 0
    args.output.mkdir(parents=True, exist_ok=True)
    for name, text in documents.items():
        with (args.output / name).open("w", encoding="utf-8", newline="\n") as stream:
            stream.write(text)
    print(f"Wrote {len(documents)} topic files to {args.output}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
