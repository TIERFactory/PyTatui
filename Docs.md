# PyTatui — the AI agent's complete usage guide

> **API reference:** Use [documentation/README.md](documentation/README.md)
> for the compact, current reference. This guide's API index is an older snapshot.

> **What this file is.** A reference for AI coding agents and humans writing PyTatui code. It covers the mental model, examples, pitfalls, and an API index for the [ratatui](https://ratatui.rs) 0.30.2 bindings using **crossterm**.
>
> **Canonical companion files:** `python/pytatui/_pytatui.pyi` (type declarations), `examples/agent_*.py` (tested examples), `MISSING_BINDINGS.md` (coverage and limitations).

**TL;DR for an agent with 60 seconds:**

```python
import pytatui as rt

def ui(frame: rt.Frame) -> None:
    frame.render_widget(
        rt.Paragraph.from_string("Hello!").block(rt.Block().bordered().title(" App ")),
        frame.area,                      # always pass an area
    )

with rt.Terminal() as term:              # real TTY required
    while True:
        term.draw(ui)
        event = term.poll_event(timeout_ms=100)
        if event and event.code == "q":
            break
```

---

## 1. What you are working with

| | |
|---|---|
| Package | `pytatui` — one import, one native module (`pytatui._pytatui`), no optional runtime extras |
| Version | `pytatui.__version__ == "1.0.0"`, `pytatui.__ratatui_version__ == "0.30.2"` |
| Upstream API | ratatui 0.30.2 (core/widgets; Rust macros disabled) + crossterm 0.29 |
| Backend | **crossterm only** — Windows, Linux, macOS; termion/termwiz/termina are not supported |
| Python | 3.10+ (`abi3` wheels), single wheel per OS/arch |
| Exports | Public names are re-exported at the package root; see `pytatui.__all__` |
| Threading | The terminal driver is **thread-affine** (PyO3 `unsendable`): create and use it on one thread, normally the main thread |
| Not bound | Rust traits (`Widget`, `Backend`, `Stylize`, …) and iterator/borrow internals — see §9 |

Two namespaces only:

```python
import pytatui as rt          # everything: widgets, terminal, events, commands, symbols…
from pytatui import app       # Python-side helpers: AsyncTerminal, run_app, run_app_async
```

---

## 2. Install and import

**From the repository (private):**

```bash
# requires Rust 1.88+ and a C toolchain (maturin build backend)
python -m venv .venv && . .venv/bin/activate     # Windows: .venv\Scripts\activate
pip install maturin
maturin develop            # or: maturin build --release && pip install target/wheels/*.whl
```

**From a prebuilt wheel** (CI builds wheels for Linux x86_64/ARM64 gnu+musl, macOS Intel/Apple Silicon, Windows x86_64/ARM64):

```bash
pip install pytatui-1.0.0-cp310-abi3-<platform>.whl
```

**Sanity check:**

```python
# runnable
import pytatui as rt
assert rt.__version__ == "1.0.0"
assert rt.__ratatui_version__ == "0.30.2"
assert "Terminal" in rt.__all__
print(rt.__version__)
```

**Environment used while writing code/tests:** PyTatui runs a real terminal. In CI or a sandbox there is no TTY, so:
* pure data APIs (layout, style, buffer, widget construction, events, commands, symbols, calendars) work everywhere;
* rendering to a real terminal needs a TTY; for headless rendering use
  `Terminal.with_backend(TestBackend(...))` or `TestBackend.draw` (§4.12 B).

---

## 3. Mental model (read before writing code)

### 3.1 Immediate-mode rendering

There is no retained widget tree. Every frame you redraw everything:

1. You hold **application state** in ordinary Python objects.
2. For each tick, you call `term.draw(render_fn)`.
3. `render_fn(frame)` paints the full screen with `frame.render_widget(...)`.
4. PyTatui diffs the new buffer against the previous one and writes only changes to the terminal.

`Frame` is valid **only inside** the `draw` callback. Never store it.

### 3.2 The four ways to run an app

| Pattern | Code | When |
|---|---|---|
| Context manager (recommended) | `with rt.Terminal() as term: …` | custom event loops, full control |
| Inline viewport | `with rt.Terminal(inline_height=4) as term:` | app that leaves scrollback visible |
| Helper loop | `rt.run_app(ui, fps=30, on_key=lambda ev: ev.code == "q")` | tiny apps, no custom state machine |
| async loop | `pytatui.app.AsyncTerminal` (see §4.13) | asyncio applications |

Bootstrap functions also exist for 1:1 ports of ratatui examples: `rt.init()`, `rt.init_with_options(opts)`, `rt.try_init()`, `rt.restore()`, `rt.try_restore()`, `rt.run(callable)` and the classes `TerminalOptions`, `Viewport`, `DefaultTerminal`.

```python
# runnable (no terminal needed: construction only)
import pytatui as rt
opts = rt.TerminalOptions(rt.Viewport.Inline(4))
print(opts.viewport.name)          # 'inline'
print(rt.Viewport.Fullscreen.name) # 'fullscreen'
print(rt.Viewport.Fixed(rt.Rect(0, 0, 40, 10)))
```

### 3.3 Rendering rules

* `frame.render_widget(widget, area)` — the widget type is resolved at runtime (duck typing). Supported widgets: `Block`, `Paragraph`, `Gauge`, `LineGauge`, `BarChart`, `Sparkline`, `Clear`, `Tabs`, `Monthly`, `RatatuiMascot`, `List`, `Table`, `Canvas`, `Map`, `Chart`, `Fill`, `RatatuiLogo`. Unknown objects raise `RenderError`.
* Stateful widgets need their state object:
  * `frame.render_stateful_list(list, area, list_state)`
  * `frame.render_stateful_table(table, area, table_state)`
  * `frame.render_stateful_scrollbar(scrollbar, area, scrollbar_state)`
  * or the generic `frame.render_stateful_widget(widget, area, state)` (dispatches `List`/`Table`/`Scrollbar`).
* `frame.area` is a `Rect(x, y, width, height)`; `frame.size()` returns the same area.
* Cursor/count APIs: `frame.set_cursor_position(Position(x, y))`, `frame.set_cursor(x, y)`, `frame.count()`.
* `term.draw(fn)` vs `term.try_draw(fn)` — `try_draw` returns a `CompletedFrame` (`area`, `count`, `buffer`) and applies upstream error semantics.

### 3.4 Objects, builders, units

* **Builders return a new object** — always use the return value:

```python
block = rt.Block().bordered().title(" hi ").border_type(rt.BorderType.Rounded)
```
* Constructors take the data they wrap: `Paragraph(rt.Text)`, `List([rt.ListItem(...)])`, `Table([rt.Row([...])], column_widths=[...], header=rt.Row(...))`, `Tabs(["a", "b"])`, `Scrollbar(rt.ScrollbarOrientation.VerticalRight)`.
* Convenience constructors: `rt.Paragraph.from_string(s)`, `rt.Line.from_string(s)`, `rt.Text.from_string(s)`, `rt.Row.from_strings([...])`, `rt.ListItem.from_text(...)`.
* Coordinates and sizes are plain Python ints; `Rect`, `Position`, `Size`, `Margin`, `Offset` are value classes with properties (`rect.x`, `rect.width`, `position.x`, `size.height`).
* Enum-like options are class attributes or static constructors:
  * `rt.Direction.Horizontal`, `rt.Direction.Vertical`
  * `rt.Alignment.Left/Center/Right` (also `HorizontalAlignment`, `VerticalAlignment`)
  * `rt.Flex.SpaceBetween`, `rt.GraphType.Line`, `rt.Marker.Braille`, `rt.BorderType.Rounded`
  * `rt.Constraint.length(3)`, `.percentage(50)`, `.min(5)`, `.max(20)`, `.ratio(1, 3)`, `.fill(1)`
* Read-only state is exposed as `@property` (e.g. `rect.width`, `span.content`, `list_state.selected`); actions are methods (`list_state.select_next()`). Call methods with `()`.
* 0-based coordinates, origin is the top-left cell.
* Errors: everything raises Python exceptions (`PyTatuiError` hierarchy plus built-ins such as `ValueError`/`IndexError`). See §8.

---

## 4. Copy-paste recipes

All snippets below use only public API. Snippets marked **`# runnable`** execute without a terminal (verified in CI/local); terminal snippets need a real TTY.

### 4.1 Minimal TUI application (verified file: `examples/agent_quickstart.py`)

```python
import pytatui as rt

def ui(frame: rt.Frame) -> None:
    frame.render_widget(
        rt.Paragraph.from_string("Hello from PyTatui!\n\nPress q to quit.")
        .block(rt.Block().bordered().title(" quickstart "))
        .style(rt.Style().fg(rt.Color.cyan())),
        frame.area,
    )

def main() -> None:
    with rt.Terminal() as term:
        while True:
            term.draw(ui)
            event = term.poll_event(timeout_ms=100)
            if event is not None and event.code in {"q", "Esc"}:
                break

main()
```

Run: `python examples/agent_quickstart.py`

### 4.2 Layout

```python
# runnable
import pytatui as rt

area = rt.Rect(0, 0, 80, 24)

# vertical split: header (3 rows), body (rest), footer (1 row)
header, body, footer = rt.Layout.vertical(
    [rt.Constraint.length(3), rt.Constraint.fill(1), rt.Constraint.length(1)]
).split(area)

# horizontal split inside body
left, right = rt.Layout.horizontal(
    [rt.Constraint.percentage(40), rt.Constraint.fill(1)]
).split(body)

# builder-style, with margins/spacing/flex
layout = (
    rt.Layout()
    .constraints([rt.Constraint.length(10), rt.Constraint.min(5), rt.Constraint.fill(1)])
    .direction(rt.Direction.Vertical)
    .margin(1)
    .spacing(1)
    .flex(rt.Flex.SpaceBetween)     # or: .flex_mode("space_between")
)
parts = layout.split(area)
print(header, body, footer, left, right, parts)

# helpers
print(area.inner(1, 1))                  # shrink by horizontal/vertical
print(area.outer(rt.Margin(1, 2)))
print(area.offset(rt.Offset(2, 0)))
print(area.resize(rt.Size(40, 12)))
print(area.intersection(rt.Rect(10, 10, 80, 80)), area.union(rt.Rect(0, 0, 1, 1)))
print(area.rows(), area.columns())       # lists of 1-cell Rects
```

`Layout.split_with_spacers(area)` returns `(segments, spacers)` when you need the gaps.

### 4.3 Styling text

```python
# runnable
import pytatui as rt

style = rt.Style().fg(rt.Color.rgb(0, 200, 255)).bg(rt.Color.black()).bold().italic()
span = rt.Span("bold", style)
line = rt.Line([rt.Span("a "), span, rt.Span(" z", rt.Style().fg(rt.Color.red()))])
text = rt.Text([line]).centered()
print(text.width(), text.height, text.lines[0].spans[1].content)

# colours
print(rt.Color.green(), rt.Color.indexed(196), rt.Color.rgb(255, 128, 0))
print(rt.Color.from_u32(0x00FF00), rt.Color.from_hsl(120, 1.0, 0.5), rt.Color.parse("#00ff00"))

# helpers
print(rt.Style().fg(rt.Color.white()).has_modifier(rt.Modifier.bold()))
print(rt.Modifier.bold() | rt.Modifier.italic())
print(rt.Span("x").styled(rt.Style().underlined()))
print(rt.Line.from_string("one\ntwo").left_aligned())
```

Styles also carry an underline colour when the build enables it: `rt.Style().underline_color(rt.Color.red())` and `style.underline_color()` (builder/getter dual-mode).

`Span`, `Line`, and `Text` provide both `width()` (upstream Unicode string
width) and `rendered_width()` (the cell widths used by buffer writes, excluding
control characters). For example, `Span("ｶﾞ").width()` is 1 while
`rendered_width()` is 2. Direct `Line`/`Text` widget layout retains upstream
spacing for controls; built-in widget titles and labels may still use upstream
line layout. Actual glyph widths also depend on the terminal.

### 4.4 Standard widgets

```python
# runnable (construction; rendering needs a Terminal.draw frame)
import pytatui as rt

block = rt.Block().bordered().title(" title ").title_bottom(" bottom ").padding(0, 0, 1, 1)

paragraph = rt.Paragraph.from_string("wrapped text").block(block).wrap(wrap=True).centered()
paragraph = rt.Paragraph.from_string("x").wrapping(rt.Wrap(trim=True))   # enum form

gauge = rt.Gauge().percent(42).label("42%").gauge_style(rt.Style().fg(rt.Color.green()))
line_gauge = rt.LineGauge().ratio(0.25).filled_symbol("█").unfilled_symbol("░")
tabs = rt.Tabs(["one", "two", "three"]).select(1).divider("|")
sparkline = rt.Sparkline().data([1, 3, 2, 5, 8]).max(8)
bar_chart = (
    rt.BarChart()
    .data(rt.BarGroup([rt.Bar(3, "a"), rt.Bar(5, "b")], "group"))
    .bar_width(3)
    .max(10)
)
clear = rt.Clear()
fill = rt.Fill().symbol(".").style(rt.Style().fg(rt.Color.dark_gray()))
logo = rt.RatatuiLogo.small()
mascot = rt.RatatuiMascot()
print(block, paragraph, gauge, line_gauge, tabs, sparkline, bar_chart, clear, fill, logo, mascot)
```

`Block` extras: `title_top`, `title_position(rt.TitlePosition.Bottom)`, `border_set(rt.BORDER_PLAIN)`, `borders(top=True, bottom=True)`, `borders_mask(rt.Borders.TOP)`, `merge_borders(rt.MergeStrategy.Exact)`, `shadow(rt.Shadow.overlay())`, `border_style`, `title_style`, `inner(area)`, `horizontal_space()`, `vertical_space()`, `border_type(rt.BorderType.Double)`.

### 4.5 Stateful widgets

```python
# runnable (construction/state only)
import pytatui as rt

items = [rt.ListItem("Alpha"), rt.ListItem("Bravo"), rt.ListItem("Charlie")]
list_state = rt.ListState()
list_state.select(0)
list_state.select_next()                 # also select_previous/select_first/select_last/select(None)
items_list = rt.List(items).highlight_symbol("> ").highlight_style(rt.Style().bold())

table_state = rt.TableState()
table_state.select(1)
table_state.select_column(0)
rows = [
    rt.Row([rt.Cell("a"), rt.Cell("b").style(rt.Style().fg(rt.Color.cyan()))]),
    rt.Row.from_strings(["c", "d"]),
]
table = (
    rt.Table(rows, column_widths=[rt.Constraint.length(10), rt.Constraint.fill(1)])
    .header(rt.Row.from_strings(["A", "B"]))
    .highlight_symbol(">> ")
    .highlight_spacing(rt.HighlightSpacing.WhenSelected)
)
scroll_state = rt.ScrollbarState().content_length(100).position(25)
scrollbar = rt.Scrollbar(rt.ScrollbarOrientation.VerticalRight).thumb_symbol("█")
print(items_list, table, scrollbar, list_state.selected, table_state.selected, scroll_state.get_position())
```

Inside a frame:

```python
frame.render_stateful_list(items_list, area, list_state)
frame.render_stateful_table(table, area, table_state)
frame.render_stateful_scrollbar(scrollbar, area, scroll_state)
```

Also: `List.direction(rt.ListDirection.BottomToTop)`, `ListItem.height()`, `Table.column_spacing(1)`, `Table.flex(rt.Flex.SpaceBetween)`, `Scrollbar.symbols(rt.SCROLLBAR_VERTICAL)`, `Scrollbar.orientation_and_symbol(...)`.

### 4.6 Chart, canvas, calendar

```python
# runnable (construction only)
import pytatui as rt

chart = (
    rt.Chart([
        rt.Dataset([(0.0, 0.0), (1.0, 2.0), (2.0, 1.5)]).name("series")
        .graph_type(rt.GraphType.Line).marker(rt.Marker.Braille).style(rt.Style().fg(rt.Color.green())),
        rt.Dataset([(0.0, 1.0), (2.0, 0.0)]).name("filler").graph_type(rt.GraphType.Area).fill_to_y(0.0),
    ])
    .x_axis(rt.Axis().bounds(0.0, 2.0).labels(["0", "1", "2"]))
    .y_axis(rt.Axis().bounds(0.0, 2.0).title("y"))
    .legend_position(rt.LegendPosition.Bottom)
)

canvas = rt.Canvas(40, 12).marker(rt.Marker.Braille)
canvas.draw_line(0.0, 0.0, 39.0, 11.0)
canvas.draw_rect(2.0, 2.0, 10.0, 5.0)
canvas.draw_point(5.0, 5.0)
# declarative shapes and painter callback:
canvas.draw(rt.Circle(10.0, 5.0, 3.0))
canvas.paint(lambda p: p.paint(p.get_point(12.0, 6.0)[0], p.get_point(12.0, 6.0)[1], rt.Color.red()) if p.get_point(12.0, 6.0) else None)

calendar = (
    rt.Monthly(rt.CalendarDate.today(), rt.CalendarEventStore.today_highlighted(rt.Style().fg(rt.Color.red())))
    .show_month_header(rt.Style().bold())
    .show_weekdays_header(rt.Style().italic())
)
print(chart, canvas, canvas.len, calendar.width(), calendar.height())
```

### 4.7 Events: keyboard, mouse, paste, resize

Two layers:

**Layer 1 — the simple loop** (`Terminal.poll_event` → `KeyEvent` only):

```python
event = term.poll_event(timeout_ms=100)   # None when nothing happened
if event is not None:
    print(event.code, event.ctrl, event.alt, event.shift, event.kind)
    # code: "a", "Enter", "Esc", "Up", "F5", "Backspace", …  (stable names, same on every OS)
```

**Layer 2 — the full event model** (`poll_events`/`read_event` → `Event`):

```python
# runnable (offline event construction - no TTY needed)
import pytatui as rt

key = rt.Event.key(rt.KeyCode.char("q"), rt.KeyModifiers.control())
print(key.name, key.is_key_press(), key.as_key_event().code, key.as_key_event().ctrl)

mouse = rt.Event.mouse(rt.MouseEvent(rt.MouseEventKind.down(rt.MouseButton.Left), 10, 4))
print(mouse.as_mouse_event().column, mouse.as_mouse_event().kind.name)

print(rt.Event.resize(120, 40).as_resize_event())
print(rt.Event.paste("copied").as_paste_event())
print(rt.Event.focus_gained().name, rt.Event.focus_lost().name)
```

Real event loop:

```python
for event in term.poll_events(timeout_ms=50):
    if event.is_key_press():
        key = event.as_key_event()
        if key.code == "q":
            break
    elif (resize := event.as_resize_event()) is not None:
        columns, rows = resize
    elif (mouse := event.as_mouse_event()) is not None:
        if mouse.kind.name.startswith("down"):
            x, y = mouse.column, mouse.row
```

Enable input modes inside an active terminal. The guard undoes its own commands
in reverse order, including when the application raises:

```python
with rt.Terminal() as term, rt.managed_input_modes(mouse=True, bracketed_paste=True):
    events = term.poll_events(100)
```

`focus=True` and `keyboard_flags=...` are also available. The guard cannot
detect pre-existing modes or track separately executed commands; do not
overlap guards or manual commands for the same mode. If a write fails, actual
terminal mode state may be uncertain even after cleanup is attempted.

`Terminal` preserves raw mode that Crossterm already reports as enabled. On
Unix that query only tracks Crossterm's own calls. Do not overlap independently
managed terminal contexts; module-level `restore()` unconditionally disables
raw mode.

If cleanup fails, `Terminal.restore()` and `AsyncTerminal.restore()` can be
retried on the same object. A cleanup failure is raised after a successful
application; when an application exception is already active, it remains
primary and the cleanup failure is reported to stderr.

`rt.EventStream()` supports both `stream.next_event(timeout_ms)` / `next(stream)`
and `async for event in stream`. Do not read terminal events concurrently from
multiple threads or streams.

### 4.8 Terminal control: cursor, size, title, modes

```python
# runnable (construction only; .execute() needs a terminal)
import pytatui as rt

commands = [
    rt.ClearTerminal(rt.TerminalClearType.All),
    rt.MoveTo(10, 2), rt.MoveToColumn(5), rt.MoveToRow(3),
    rt.MoveUp(1), rt.MoveDown(1), rt.MoveLeft(2), rt.MoveRight(2),
    rt.Hide(), rt.Show(), rt.SavePosition(), rt.RestorePosition(),
    rt.SetCursorStyle.BlinkingBlock,
    rt.SetTitle("my app"), rt.SetSize(120, 40),
    rt.EnterAlternateScreen(), rt.LeaveAlternateScreen(),
    rt.EnableLineWrap(), rt.DisableLineWrap(),
    rt.ScrollUp(2), rt.ScrollDown(2),
    rt.CopyToClipboard("text"), rt.ResetColor(),
]
print([type(c).__name__ for c in commands])
```

`CopyToClipboard` emits an OSC 52 request; terminals and multiplexers may
ignore it or require configuration. A successful write does not confirm that
the clipboard changed. This is not a native OS clipboard-read API. Terminal
paste events are available separately when supported.

Module-level functions (all real actions — call only with a terminal):

```python
rt.enable_raw_mode(); rt.disable_raw_mode(); print(rt.is_raw_mode_enabled())
print(rt.terminal_size(), rt.window_size(), rt.cursor_position())
print(rt.supports_ansi(), rt.is_tty(), rt.supports_keyboard_enhancement())
```

Terminal instance methods: `term.size()`, `term.area()`, `term.resize(rt.Rect(...))`, `term.clear()`, `term.show_cursor()`, `term.hide_cursor()`, `term.set_cursor_position(rt.Position(x, y))`, `term.restore()`.

### 4.9 Inline viewport & scrollback

```python
with rt.Terminal(inline_height=6) as term:   # draws in a 6-line block, keeps scrollback
    term.draw(ui)
    term.insert_before(3, lambda buffer: buffer.set_string(0, 0, "above the app"))
    event = term.poll_event(100)
```

Explicit viewport control: `rt.Terminal.with_options(rt.TerminalOptions(rt.Viewport.Inline(6)))`, `rt.Viewport.Fixed(rt.Rect(0, 0, 80, 10))`, `rt.Viewport.Fullscreen`.

### 4.10 Symbols & palettes

```python
# runnable
import pytatui as rt

# border style objects (also usable as Block().border_set(...))
print(rt.BORDER_PLAIN.top_left, rt.BORDER_DOUBLE.top_left, rt.BORDER_ROUNDED.top_left)

# glyph strings
print(rt.BLOCK_FULL, rt.BAR_FULL, rt.SHADE_LIGHT, rt.DOT)

# custom symbol sets
bar_set = rt.BarSet(full="=", half="-", empty=" ")
line_set = rt.LineSet(vertical="|", horizontal="-", cross="+")
custom_border = rt.BorderSet(top_left="*", top_right="*", bottom_left="*", bottom_right="*",
                             horizontal_top="-", horizontal_bottom="-", vertical_left="|", vertical_right="|")
print(bar_set, line_set, custom_border.top_left)

# palettes: tailwind/material constants are Palette objects; .c50 … .c950 are Color values
print(rt.TAILWIND_SLATE.c500, rt.TAILWIND_EMERALD.c700, rt.MATERIAL_BLACK)
palette = rt.Palette(c50=rt.Color.black(), c500=rt.Color.white())
```

Constant families: `BORDER_*` (BorderSet or str), `BLOCK_*`/`BAR_*`/`LINE_*` (str or Set object), `SCROLLBAR_*` (ScrollbarSet), `BRAILLE`/`PIXEL_*` (lists of chars), `SHADE_*` (str), `TAILWIND_*`/`MATERIAL_*` (Palette or Color). Check `type(rt.<NAME>)` when unsure.

### 4.11 Buffer writes & diffs (testing/logic)

```python
# runnable
import pytatui as rt

buffer = rt.Buffer(rt.Rect(0, 0, 20, 4))
buffer.set_string(1, 1, "hello", rt.Style().fg(rt.Color.green()))
buffer.set_stringn(1, 2, "truncated", 4)          # max 4 cells
buffer.set_line(1, 3, rt.Line.from_string("line"))
buffer.set_style(rt.Rect(0, 0, 20, 1), rt.Style().bg(rt.Color.black()))

print(repr(buffer.get_string(1, 1, 5)))           # 'hello'
cell = buffer.cell(1, 1)                          # detached snapshot
print(cell.symbol, cell.fg, cell.style())
cell.set_symbol("H")                              # mutate the snapshot…
buffer.set_cell(1, 1, cell)                       # …then write it back

other = rt.Buffer(rt.Rect(0, 0, 20, 4))
other.set_string(1, 1, "HELLO")
diff = buffer.diff(other)
print(len(diff), diff.is_empty(), [(x, y, c.symbol) for x, y, c in diff.changed_cells()])
```

Other buffer APIs: `Buffer.empty(area)`, `Buffer.filled(area, "·")`, `Buffer.with_lines(["ab", "cd"])`, `Buffer.with_lines(rt.Rect(...), [...])`, `get`, `get_mut`, `index_of`, `pos_of`, `cell_mut`, `resize`, `reset`, `merge(other)`, `content()`, `set_string`, `set_span`.

### 4.12 Headless testing

Three levels, pick per need:

**A. Pure API tests (any OS)** — construct widgets, compute layouts, write/read buffers, build events and commands. No TTY needed; this is what an agent can do in almost any sandbox.

```python
# runnable
import pytatui as rt

area = rt.Rect(0, 0, 40, 10)
assert len(rt.Layout.horizontal([rt.Constraint.percentage(50), rt.Constraint.fill(1)]).split(area)) == 2
assert rt.BorderType.Rounded is not None
assert rt.Color.parse("#00ff00") == rt.Color.rgb(0, 255, 0)
```

**B. `TestBackend` (in-memory line assertions, any OS)** — useful to assert backend buffers/cursor/scrollback that *you* populate, and to feed preloaded lines:

```python
# runnable
import pytatui as rt

backend = rt.TestBackend.with_lines(["hello", "world"])
backend.assert_buffer_lines(["hello", "world"])
backend.resize(10, 2)
print(backend.to_string().splitlines(), backend.cursor_visible, backend.cursor_position)
```

`TestBackend.draw()` renders a frame in memory for widget assertions; use the
pty capture below when the test must exercise real terminal output.

For multiple frames, use a persistent terminal. It owns a copy of the backend;
`completed.buffer` and `term.backend()` are snapshots:

```python
# runnable
import pytatui as rt

term = rt.Terminal.with_backend(rt.TestBackend(12, 1))
completed = term.draw(lambda frame: frame.render_widget("hello", frame.area))
assert completed.count == 0
assert completed.buffer.get_string(0, 0, 5) == "hello"
assert term.backend().buffer.get_string(0, 0, 5) == "hello"
term.restore()
```

**C. pty screenshot capture (Linux/macOS; skipped on Windows)** — run the app in a pseudo-terminal, capture the bytes it writes, strip ANSI and assert on the visible text. Working implementation: `examples/agent_render_capture.py` (copy `capture()`/`visible_text()` into your test helper).

```python
# (POSIX only — this is a sketch; the full working helper lives in examples/agent_render_capture.py)
# from examples.agent_render_capture import capture, visible_text
# raw = capture("import pytatui as rt\nwith rt.Terminal(inline_height=3) as t: t.draw(...)")
# assert "hello" in visible_text(raw)
```

The project's own pty tests (`tests/python/test_inline_viewport.py`) use the same technique and are skipped on Windows.

### 4.13 Async applications

```python
import asyncio
import pytatui.app as app
import pytatui as rt

async def main() -> None:
    async with app.AsyncTerminal() as term:
        async for event in term.events(fps=30, stop_on_quit=True):
            term.draw(lambda frame: frame.render_widget(
                rt.Paragraph.from_string("async app").block(rt.Block().bordered()),
                frame.area,
            ))
            if event is not None:
                break

asyncio.run(main())
```

`AsyncTerminal` exposes `draw`, `poll_event`, `events(fps, stop_on_quit)`, `area`, `clear`, `hide_cursor`, `show_cursor`. For most apps the synchronous `rt.run_app(ui, fps=30, on_key=...)` is simpler.

### 4.14 Input prompts

```python
# blocking helpers (need a real terminal)
value = rt.prompt_text("Name: ")
password = rt.prompt_password("Password: ")

# or drive a prompt inside your own frame loop
state = rt.TextState("initial")
prompt = rt.TextPrompt("Name: ")
# in the frame: frame.render_text_prompt(prompt, area, state)
# feed keys: state.handle_key(rt.KeyEvent(rt.KeyCode.char("a")))
print(state.value(), state.is_complete(), state.status.name)
```

### 4.15 A full app

See `examples/agent_dashboard.py` — layout, header/status bars, list state, gauge, sparkline, mouse capture toggle, keyboard navigation and resize handling in ~120 lines.

---

## 5. Running the examples

```bash
# headless, runs anywhere (no TTY): exercises layout/style/buffer/widgets/events/commands/symbols/TestBackend
python examples/headless_api_tour.py

# interactive TUI examples (need a real terminal; q / Esc quits)
python examples/agent_quickstart.py
python examples/agent_dashboard.py

# pty screenshot capture (Linux/macOS)
python examples/agent_render_capture.py
```

---

## 6. Testing/CI commands for agent-generated code

```bash
# Python-side
python -m pytest tests/python -q

# Rust-side (repo gates)
cargo check --all-targets
cargo clippy --all-targets -- -D warnings
cargo test
cargo fmt --all -- --check

# Build the extension locally for a quick import test
maturin develop            # or: cargo build && copy the built lib as pytatui/_pytatui.pyd(dll)
```

CI runs the full gate set on Linux x86_64/ARM64, Windows x86_64/ARM64 and macOS Intel/Apple Silicon (`.github/workflows/ci.yml`).

**Writing tests for UI code:** keep all decisions in pure functions/state classes that return data (easy to test), and test the rendering layer separately:
1. unit-test the state machine (no pytatui needed),
2. unit-test widget construction/layout math with pytatui value classes (§4.12 A),
3. assert frame output with the headless backend (§4.12 B), and use pty capture
   (§4.12 C) when testing real terminal control sequences.

---

## 7. Pitfalls & failure modes (learned from real failures)

| Symptom | Cause | Fix |
|---|---|---|
| `RenderError: Unknown widget type: X` | object is neither a built-in widget nor a Python widget | use a supported widget (§3.3) or implement `render(area, buffer)` |
| Nothing on screen / old frame | `draw` callback rendered only part of the UI | render the **whole** frame every tick |
| `PanicException` from buffer ops | out-of-range index/width | check `buffer.area`; read only within bounds (`IndexError` is raised for `get_string` now, other areas may still assert) |
| `RuntimeError`/panic: terminal used from another thread | `Terminal` is thread-affine | create/use it on the main thread; for asyncio use `AsyncTerminal` |
| `ValueError` reading cells | Wrong state type for stateful renderer | `List`→`ListState`, `Table`→`TableState`, `Scrollbar`→`ScrollbarState` |
| `BackendError: Failed to initialize input reader` | no TTY (CI/headless) | expected: guard `poll()`/`read()` tests with try/except or pty |
| `.bold` object instead of style | method not called | call it: `rt.Style().bold()` |
| setter had no effect | builders return copies | assign the result: `block = block.title("x")` |
| state preserved after redraw? | widgets are stateless values | keep state objects and render statefully |
| `Clear` doesn't clear the terminal | `Clear` is a **widget**; `ClearTerminal` is a **command** | `rt.Clear()` in a frame; `rt.ClearTerminal(rt.TerminalClearType.All).execute()` |
| `KeyEvent.code` compared to `KeyCode` fails | `code` is a **string** | compare strings (`"q"`, `"Up"`, `"F5"`) or use `KeyCode.label`/`name()` for display/names |
| Mouse/keyboard enhancements ignored | modes not enabled | `rt.EnableMouseCapture().execute()` etc. while terminal is active |
| ANSI commands leak into captured output | `.execute()` writes to stdout | only execute while a terminal is active; use `Ctrl+C`/restore guards |
| `Monthly.width` attribute error | it's a method | `monthly.width()`, `monthly.height()` |
| `Shadow.symbol` isn't a value | `Shadow.symbol(str)` is a **static constructor** | `rt.Shadow.overlay()`, `rt.Shadow.light_shade()` |
| `from_hsl` gives unexpected hue | hue is degrees 0–360, saturation/lightness 0–1 (HSL); HSLuv is perceptual | `rt.Color.from_hsl(120, 1.0, 0.5)` → green |
| Colors from `TAILWIND_*` compare strangely | some constants are `Palette`, not `Color` | use `rt.TAILWIND_SLATE.c500` to get a `Color` |
| symbol constant arithmetic fails | some are `str`, some are `Set`/`list` | inspect with `type(rt.<NAME>)` (§4.10) |
| `run_app` never returns | it loops until a callback requests exit | return `True` from `on_key` or `on_event`, or use `Terminal` directly |
| Windows: `render capture` fails | no portable pty | use headless `TestBackend` rendering; pty capture is Linux/macOS-only |
| `import pytatui` after `cargo build` fails | extension not copied/an installed wheel missing | use `maturin develop` or copy `target/debug/pytatui.{dll,so}` to `python/pytatui/_pytatui.pyd` |

---

## 8. Errors

```
PytatuiError                      base class for all library errors
├── BackendError                  terminal/backend I/O, input reader init, init/restore
├── LayoutError                   invalid layout calculations
├── RenderError                   rendering failures (e.g. unknown widget type)
├── AsyncError                    async wrapper misuse
├── StyleError                    style/colour conversions
└── ParseColorError               Color.from_str / Color.parse failures
```

Built-ins are used for argument validation (`ValueError`, `TypeError`, `IndexError`). `PanicException` can still surface from upstream assertions — avoid invalid indices/areas.

---

## 9. Coverage & deliberate gaps

PyTatui exposes widgets, layout, text, buffers, events, terminal commands,
canvas, charts, calendars, and headless rendering. For missing functionality,
Python adaptations, and disabled upstream features, consult `MISSING_BINDINGS.md`.

Ratatui's Rust traits and borrowing APIs are adapted where practical rather
than exposed literally. Termion, Termwiz, and Termina backends are intentionally
unsupported; PyTatui uses Crossterm.

---

## 10. Versioning & stability

* Semantic versioning; `1.0.0` targets upstream ratatui 0.30.2.
* `pytatui.__version__` / `pytatui.__ratatui_version__` are always available.
* Compatibility changes and upstream-version tracking are documented in `MISSING_BINDINGS.md`.
* Type stubs (`py.typed`) ship with the wheel, so IDE/agent type inference works from `import pytatui`.

---

## 11. Where to look next

| Need | File |
|---|---|
| Exact signatures & types | `python/pytatui/_pytatui.pyi` |
| Runnable headless example | `examples/headless_api_tour.py` |
| Minimal TUI app | `examples/agent_quickstart.py` |
| Full TUI app | `examples/agent_dashboard.py` |
| Render capture helper | `examples/agent_render_capture.py` |
| Upstream coverage audit | `MISSING_BINDINGS.md` |
| Existing/pytest patterns | `tests/python/` |

---

## Complete API reference

`import pytatui` re-exports the package API; `pytatui.__version__ == "1.0.0"`.
This index is a snapshot and may omit additions or contain outdated signatures;
use the [compact API reference](documentation/README.md) for current declarations.

### Module-level functions

- `pytatui.available_color_count()` — Number of colours the current terminal advertises
- `pytatui.cursor_position()` — Query the cursor position as a `(column, row)` tuple
- `pytatui.dimmed()` — Create a [`Dimmed`] shadow effect
- `pytatui.disable_raw_mode()` — Disable raw mode on the terminal
- `pytatui.enable_raw_mode()` — Enable raw mode on the terminal
- `pytatui.flush()` — Flush commands previously queued with…
- `pytatui.force_color_output(enabled)` — Force coloured output on (`True`) or off (`False`), overriding `NO_COLOR`
- `pytatui.init()` — Initialize a terminal with raw mode and the alternate screen
- `pytatui.init_with_options(options)` — Initialize a terminal with explicit `TerminalOptions`
- `pytatui.is_raw_mode_enabled()` — Whether the terminal is currently in raw mode
- `pytatui.is_tty()` — Whether stdout is attached to a terminal
- `pytatui.poll(timeout_ms=0)` — Return `True` if an event is available within `timeout_ms` milliseconds
- `pytatui.prompt_password(label)` — Run a blocking password prompt and return the user's input
- `pytatui.prompt_text(label)` — Run a blocking text prompt and return the user's input
- `pytatui.read()` — Block until the next terminal event arrives and return it
- `pytatui.restore()` — Restore the terminal to its original state
- `pytatui.run(app)` — Initialize a terminal, run `app(terminal)`, then restore the terminal
- `pytatui.style(content)` — Wrap `content` in an empty `StyledContent` (crossterm's `style` helper)
- `pytatui.supports_ansi()` — Whether the current terminal supports ANSI escape sequences
- `pytatui.supports_keyboard_enhancement()` — Whether the terminal supports the keyboard enhancement (kitty) protocol
- `pytatui.terminal_size()` — Return the terminal size as a `(columns, rows)` tuple
- `pytatui.try_init()` — Error-checked variant of `init` (upstream `ratatui::try_init`)
- `pytatui.try_init_with_options(options)` — Error-checked variant of `init_with_options` (upstream…
- `pytatui.try_restore()` — Restore the terminal to its original state, raising on failure
- `pytatui.window_size()` — Return the window size as `(columns, rows, width_px, height_px)`

Also re-exported by the package (Python-side helpers in `pytatui.app`):

- `pytatui.AsyncTerminal` (class) — Asyncio-compatible wrapper around :class:`Terminal`.
- `pytatui.Frame` (class) — A single render frame, valid only inside the `draw` callback.
- `pytatui.KeyEvent` (class) — A keyboard event from `Terminal.poll_event` or an `Event`'s key accessors.
- `pytatui.Terminal` (class) — The terminal driver.
- `pytatui.run_app(ui_fn: 'Callable[[Frame], None]', *, fps: 'float' = 30.0, on_key: 'Callable[[KeyEvent], bool] | None' = None) -> 'None'` — Run a simple synchronous TUI application.
- `pytatui.run_app_async(ui_fn: 'Callable[[Frame], None]', *, fps: 'float' = 30.0, on_key: 'Callable[[KeyEvent], bool] | None' = None) -> 'None'` — Run a simple async TUI application.

### Terminal & application lifecycle

#### `Terminal` — The terminal driver.

- `Terminal(self, inline_height: int | None = ...)-> None` (constructor)
- `__enter__(self) -> Terminal`
- `__exit__(self, *args: object) -> bool`
- `area(self) -> Rect` — The current terminal area.
- `clear(self) -> None`
- `draw(self, draw_fn: Callable[[Frame], None]) -> CompletedFrame` — Render one frame with a callback.
- `hide_cursor(self) -> None`
- `insert_before(self, height: int, draw_fn: Callable[[Buffer], None]) -> None` — Insert `height` lines above an inline viewport.
- `poll_event(self, timeout_ms: int = ...) -> KeyEvent | None` — Poll for a single key-press event.
- `poll_events(self, timeout_ms: int = ...) -> list[Event]` — Poll for terminal events.
- `read_event(self) -> Event` — Block until the next terminal event arrives and return it.
- `resize(self, area: Rect) -> None` — Resize ratatui's viewport to `area`.
- `restore(self) -> None` — Restore the terminal (raw mode off, alternate screen left).
- `set_cursor_position(self, position: Position) -> None` — Move the cursor to `position` and show it.
- `show_cursor(self) -> None`
- `size(self) -> Size` — The size of the underlying terminal (columns/rows).
- `try_draw(self, draw_fn: Callable[[Frame], None]) -> CompletedFrame` — Render one frame with a callback that may raise.
- `@staticmethod` `with_options(options: TerminalOptions) -> Terminal` — Create a terminal driver with explicit `TerminalOptions`.

#### `Frame` — A single render frame, valid only inside the `draw` callback.

- `@property` `area(self) -> Rect` — The full terminal area available for this frame.
- `count(self) -> int` — The frame count: how many frames have been rendered before this one.
- `render_stateful_list(self, widget: List, area: Rect, state: ListState) -> None` — Render a `List` with mutable selection state.
- `render_stateful_table(self, widget: Table, area: Rect, state: TableState) -> None` — Render a `Table` with mutable selection state.
- `render_stateful_widget(self, widget: object, area: Rect, state: object) -> None` — Render any of the supported stateful widgets with its state object.
- `render_text_prompt(self, prompt: TextPrompt, area: Rect, state: TextState) -> None` — Render a `TextPrompt` with the given `TextState`.
- `render_widget(self, widget: object, area: Rect) -> None` — Render a widget into the given area.
- `set_cursor(self, x: int, y: int) -> None` — After this frame, show the cursor at `(x, y)`.
- `set_cursor_position(self, position: Position) -> None` — After this frame, show the cursor at `position`.
- `size(self) -> Rect` — The full terminal area available for this frame.

#### `CompletedFrame` — The state of the terminal after the last successful draw.

- `@property` `area(self) -> Rect` — The area of the completed frame.
- `@property` `buffer(self) -> Buffer` — A copy of the buffer that was rendered.
- `@property` `count(self) -> int` — The frame count after the draw (frames rendered so far).

#### `TerminalOptions` — Options for `Terminal.with_options`.

- `TerminalOptions(self, viewport: Viewport | None = ...)-> None` (constructor)
- `@property` `viewport(self) -> Viewport` — The configured viewport.
- `with_viewport(self, viewport: Viewport) -> TerminalOptions` — Return a copy of these options with the viewport replaced.

#### `Viewport` — The area of the terminal that ratatui draws into.

- `@staticmethod` `Fixed(area: Rect) -> Viewport` — A fixed viewport covering `area` in terminal coordinates.
- `@staticmethod` `Inline(height: int) -> Viewport` — An inline viewport `height` lines tall.
- `@property` `area(self) -> Rect | None` — The fixed area, or `None` for fullscreen/inline viewports.
- `@staticmethod` `fixed(area: Rect) -> Viewport` — A fixed viewport (snake_case alias of `Viewport.Fixed`).
- `@staticmethod` `fullscreen() -> Viewport` — The fullscreen viewport (snake_case alias of `Viewport.Fullscreen`).
- `@property` `height(self) -> int | None` — The inline height, or `None` for fullscreen/fixed viewports.
- `@staticmethod` `inline(height: int) -> Viewport` — An inline viewport (snake_case alias of `Viewport.Inline`).
- `@property` `name(self) -> str` — Stable snake_case variant name (`"fullscreen"`, `"inline"` or `"fixed"`).
- class attributes (enum-style): `Fullscreen`

#### `DefaultTerminal` — The terminal driver.

- (construct via static constructors / class attributes)

### Keyboard, mouse & events

#### `KeyEvent` — A keyboard event from `Terminal.poll_event` or an `Event`'s key accessors.

- `KeyEvent(self, code: KeyCode, modifiers: KeyModifiers | None = ...)-> None` (constructor)
- `@property` `alt(self) -> bool` — Whether Alt (Option on macOS) was held.
- `@property` `code(self) -> str` — Key code as a string (e.g. `"a"`, `"Enter"`, `"Esc"`, `"Up"`, `"F1"`).
- `@property` `ctrl(self) -> bool` — Whether Ctrl was held.
- `is_press(self) -> bool` — `True` for a key-press event.
- `is_release(self) -> bool` — `True` for a key-release event.
- `is_repeat(self) -> bool` — `True` for a key-repeat event.
- `@property` `kind(self) -> str` — The event kind as `"press"`, `"repeat"` or `"release"`.
- `@staticmethod` `new_with_kind(code: KeyCode, modifiers: KeyModifiers, kind: KeyEventKind) -> KeyEvent` — Create a key event with an explicit kind (press/repeat/release).
- `@staticmethod` `new_with_kind_and_state(code: KeyCode, modifiers: KeyModifiers, kind: KeyEventKind, state: KeyEventState) -> KeyEvent` — Create a key event with an explicit kind and kitty-protocol state.
- `@property` `shift(self) -> bool` — Whether Shift was held.
- `@property` `state(self) -> KeyEventState` — Extra kitty keyboard-protocol state flags.

#### `Event` — A terminal event: focus change, key, mouse, paste or resize.

- `as_key_event(self) -> KeyEvent | None` — The `KeyEvent` when this is a key event, else `None`.
- `as_key_press_event(self) -> KeyEvent | None` — The `KeyEvent` when this is a key-press event, else `None`.
- `as_key_release_event(self) -> KeyEvent | None` — The `KeyEvent` when this is a key-release event, else `None`.
- `as_key_repeat_event(self) -> KeyEvent | None` — The `KeyEvent` when this is a key-repeat event, else `None`.
- `as_mouse_event(self) -> MouseEvent | None` — The `MouseEvent` when this is a mouse event, else `None`.
- `as_paste_event(self) -> str | None` — The pasted text when this is a paste event, else `None`.
- `as_resize_event(self) -> tuple[int, int] | None` — The `(columns, rows)` pair when this is a resize event, else `None`.
- `@staticmethod` `focus_gained() -> Event` — The terminal gained focus.
- `@staticmethod` `focus_lost() -> Event` — The terminal lost focus.
- `is_key_press(self) -> bool` — `True` for a key-press event (release/repeat and non-key events are `False`).
- `is_key_release(self) -> bool` — `True` for a key-release event.
- `is_key_repeat(self) -> bool` — `True` for a key-repeat event.
- `@staticmethod` `mouse(event: MouseEvent) -> Event` — A mouse event.
- `@property` `name(self) -> str` — Stable snake_case variant name (`"focus_gained"`, `"key"`, …).
- `@staticmethod` `paste(text: str) -> Event` — A bracketed-paste event carrying the pasted text.
- `@staticmethod` `resize(columns: int, rows: int) -> Event` — A terminal resize event (`columns`, `rows`).

#### `KeyCode` — A key code.

- `as_char(self) -> str | None` — The character, or `None` when this is not a character key.
- `@staticmethod` `back_tab() -> KeyCode` — Shift+Tab key.
- `@staticmethod` `backspace() -> KeyCode` — Backspace key.
- `@staticmethod` `caps_lock() -> KeyCode` — Caps Lock key (kitty keyboard protocol only).
- `@staticmethod` `char(c: str) -> KeyCode` — A character key.
- `@staticmethod` `delete() -> KeyCode` — Delete (forward delete) key.
- `@staticmethod` `down() -> KeyCode` — Down arrow key.
- `@staticmethod` `end() -> KeyCode` — End key.
- `@staticmethod` `enter() -> KeyCode` — Enter (Return) key.
- `@staticmethod` `esc() -> KeyCode` — Escape key.
- `@staticmethod` `f(n: int) -> KeyCode` — Function key `n`, e.g. `KeyCode.f(1)` is F1.
- `@property` `function_key(self) -> int | None` — Function-key number for F-keys, or `None`.
- `@staticmethod` `home() -> KeyCode` — Home key.
- `@staticmethod` `insert() -> KeyCode` — Insert key.
- `is_char(self, c: str) -> bool` — `True` if this is the character `c`.
- `is_function_key(self, n: int) -> bool` — `True` if this is the function key `n` (`KeyCode.f(1).is_function_key(1)`).
- `is_media_key(self, media: MediaKeyCode) -> bool` — `True` if this is the given media key.
- `is_modifier(self, modifier: ModifierKeyCode) -> bool` — `True` if this is the given modifier key.
- `@staticmethod` `keypad_begin() -> KeyCode` — Keypad "Begin" key (kitty keyboard protocol only).
- `@property` `label(self) -> str` — Human-readable, platform-independent label (`"Enter"`, `"F1"`, `"Left"`, …).
- `@staticmethod` `left() -> KeyCode` — Left arrow key.
- `@staticmethod` `media(media: MediaKeyCode) -> KeyCode` — A media key (kitty keyboard protocol only).
- `@property` `media_key(self) -> MediaKeyCode | None` — Media-key code for media keys, or `None`.
- `@staticmethod` `menu() -> KeyCode` — Menu key (kitty keyboard protocol only).
- `@staticmethod` `modifier(modifier: ModifierKeyCode) -> KeyCode` — A modifier key (kitty keyboard protocol only).
- `@property` `modifier_key(self) -> ModifierKeyCode | None` — Modifier-key code for modifier keys, or `None`.
- `@property` `name(self) -> str` — Stable snake_case variant name (`"char"`, `"enter"`, `"f"`, …).
- `@staticmethod` `null() -> KeyCode` — Null key.
- `@staticmethod` `num_lock() -> KeyCode` — Num Lock key (kitty keyboard protocol only).
- `@staticmethod` `page_down() -> KeyCode` — Page Down key.
- `@staticmethod` `page_up() -> KeyCode` — Page Up key.
- `@staticmethod` `pause() -> KeyCode` — Pause key (kitty keyboard protocol only).
- `@staticmethod` `print_screen() -> KeyCode` — Print Screen key (kitty keyboard protocol only).
- `@staticmethod` `right() -> KeyCode` — Right arrow key.
- `@staticmethod` `scroll_lock() -> KeyCode` — Scroll Lock key (kitty keyboard protocol only).
- `@staticmethod` `tab() -> KeyCode` — Tab key.
- `@staticmethod` `up() -> KeyCode` — Up arrow key.

#### `KeyModifiers` — Bitflags describing which modifier keys are held.

- `KeyModifiers(self)-> None` (constructor)
- `__and__(self, other: KeyModifiers) -> KeyModifiers`
- `__or__(self, other: KeyModifiers) -> KeyModifiers`
- `__xor__(self, other: KeyModifiers) -> KeyModifiers`
- `@staticmethod` `alt() -> KeyModifiers` — Alt (Option on macOS) held.
- `bits(self) -> int` — Raw bit representation (`SHIFT = 1`, `CONTROL = 2`, `ALT = 4`, …).
- `contains(self, other: KeyModifiers) -> bool` — Test whether every flag set in `other` is also set in `self`.
- `@staticmethod` `control() -> KeyModifiers` — Control (Ctrl) held.
- `@staticmethod` `hyper() -> KeyModifiers` — Hyper held (kitty keyboard protocol only).
- `intersects(self, other: KeyModifiers) -> bool` — Test whether any flag set in `other` is also set in `self`.
- `is_empty(self) -> bool` — `True` when no modifier key is held.
- `@staticmethod` `meta() -> KeyModifiers` — Meta held (kitty keyboard protocol only).
- `@staticmethod` `none() -> KeyModifiers` — No modifier keys held.
- `@staticmethod` `shift() -> KeyModifiers` — Shift held.
- `@staticmethod` `super() -> KeyModifiers` — Super (Command on macOS, Windows key on Windows) held.

#### `KeyEventKind` — The kind of a key event.

- class attributes (enum-style): `Press`, `Repeat`, `Release`

#### `KeyEventState` — Extra state carried by a key event.

- `KeyEventState(self)-> None` (constructor)
- `__and__(self, other: KeyEventState) -> KeyEventState`
- `__or__(self, other: KeyEventState) -> KeyEventState`
- `__xor__(self, other: KeyEventState) -> KeyEventState`
- `bits(self) -> int` — Raw bit representation (`KEYPAD = 1`, `CAPS_LOCK = 2`, `NUM_LOCK = 4`).
- `@staticmethod` `caps_lock() -> KeyEventState` — Caps Lock was enabled for this key event.
- `contains(self, other: KeyEventState) -> bool` — Test whether every flag set in `other` is also set in `self`.
- `intersects(self, other: KeyEventState) -> bool` — Test whether any flag set in `other` is also set in `self`.
- `is_empty(self) -> bool` — `True` when no extra state flag is set.
- `@staticmethod` `keypad() -> KeyEventState` — The key event originates from the keypad.
- `@staticmethod` `none() -> KeyEventState` — No extra key state.
- `@staticmethod` `num_lock() -> KeyEventState` — Num Lock was enabled for this key event.

#### `MediaKeyCode` — A media key, carried by `KeyCode.media`.

- class attributes (enum-style): `Play`, `Pause`, `PlayPause`, `Reverse`, `Stop`, `FastForward`, `Rewind`, `TrackNext`, `TrackPrevious`, `Record`, `LowerVolume`, `RaiseVolume`, `MuteVolume`

#### `ModifierKeyCode` — A modifier key, carried by `KeyCode.modifier`.

- class attributes (enum-style): `LeftShift`, `LeftControl`, `LeftAlt`, `LeftSuper`, `LeftHyper`, `LeftMeta`, `RightShift`, `RightControl`, `RightAlt`, `RightSuper`, `RightHyper`, `RightMeta`, `IsoLevel3Shift`, `IsoLevel5Shift`

#### `MouseButton` — A mouse button.

- class attributes (enum-style): `Left`, `Right`, `Middle`

#### `MouseEventKind` — The kind of a mouse event.

- `@property` `button(self) -> MouseButton | None` — The button for down/up/drag events, or `None` for moves and scrolls.
- `@staticmethod` `down(button: MouseButton) -> MouseEventKind` — A mouse button was pressed.
- `@staticmethod` `drag(button: MouseButton) -> MouseEventKind` — The mouse moved while `button` was held.
- `@staticmethod` `moved() -> MouseEventKind` — The mouse moved with no button held.
- `@property` `name(self) -> str` — Stable snake_case variant name (`"down"`, `"scroll_up"`, …).
- `@staticmethod` `scroll_down() -> MouseEventKind` — The wheel scrolled down (towards the user).
- `@staticmethod` `scroll_left() -> MouseEventKind` — The wheel scrolled left.
- `@staticmethod` `scroll_right() -> MouseEventKind` — The wheel scrolled right.
- `@staticmethod` `scroll_up() -> MouseEventKind` — The wheel scrolled up (away from the user).
- `@staticmethod` `up(button: MouseButton) -> MouseEventKind` — A mouse button was released.

#### `MouseEvent` — A mouse event: what happened, where, and which modifiers were held.

- `@property` `column(self) -> int` — Zero-based column the event occurred on.
- `@property` `kind(self) -> MouseEventKind` — What happened (press, release, drag, move or scroll).
- `@property` `modifiers(self) -> KeyModifiers` — Modifier keys held while the event occurred.
- `@property` `row(self) -> int` — Zero-based row the event occurred on.

#### `KeyboardEnhancementFlags` — Kitty keyboard-protocol enhancement flags.

- `KeyboardEnhancementFlags(self)-> None` (constructor)
- `__and__(self, other: KeyboardEnhancementFlags) -> KeyboardEnhancementFlags`
- `__or__(self, other: KeyboardEnhancementFlags) -> KeyboardEnhancementFlags`
- `__xor__(self, other: KeyboardEnhancementFlags) -> KeyboardEnhancementFlags`
- `bits(self) -> int` — Raw bit representation.
- `contains(self, other: KeyboardEnhancementFlags) -> bool` — Test whether every flag set in `other` is also set in `self`.
- `@staticmethod` `disambiguate_escape_codes() -> KeyboardEnhancementFlags` — Report Escape and modified keys using CSI-u sequences.
- `is_empty(self) -> bool` — `True` when no flag is set.
- `@staticmethod` `none() -> KeyboardEnhancementFlags` — No flags.
- `@staticmethod` `report_all_keys_as_escape_codes() -> KeyboardEnhancementFlags` — Report every key as a CSI-u sequence (needed for plain-text repeats).
- `@staticmethod` `report_alternate_keys() -> KeyboardEnhancementFlags` — Report alternate keycodes in addition to the base keycode.
- `@staticmethod` `report_event_types() -> KeyboardEnhancementFlags` — Report repeat and release events with their own `KeyEventKind`.

#### `EventStream` — A synchronous or asynchronous iterator over terminal events.

- `EventStream(self)-> None` (constructor)
- `__iter__(self) -> EventStream`
- `__next__(self) -> Event`
- `__aiter__(self) -> AsyncIterator[Event]`
- `next_event(self, timeout_ms: int | None = ...) -> Event | None` — Return the next event, or `None` when `timeout_ms` elapses first.

#### `PushKeyboardEnhancementFlags` — Command pushing keyboard-protocol enhancement flags.

- `PushKeyboardEnhancementFlags(self, flags: KeyboardEnhancementFlags)-> None` (constructor)
- `execute(self) -> None` — Write the command to stdout and flush it immediately.
- `queue(self) -> None` — Queue the command on stdout; it is written on the next flush.

#### `PopKeyboardEnhancementFlags` — Command popping one level of keyboard enhancement flags.

- `PopKeyboardEnhancementFlags(self)-> None` (constructor)
- `execute(self) -> None` — Write the command to stdout and flush it immediately.
- `queue(self) -> None` — Queue the command on stdout; it is written on the next flush.

#### `EnableMouseCapture` — Command enabling mouse event capture.

- `EnableMouseCapture(self)-> None` (constructor)
- `execute(self) -> None` — Write the command to stdout and flush it immediately.
- `queue(self) -> None` — Queue the command on stdout; it is written on the next flush.

#### `DisableMouseCapture` — Command disabling mouse event capture.

- `DisableMouseCapture(self)-> None` (constructor)
- `execute(self) -> None` — Write the command to stdout and flush it immediately.
- `queue(self) -> None` — Queue the command on stdout; it is written on the next flush.

#### `EnableBracketedPaste` — Command enabling bracketed-paste mode.

- `EnableBracketedPaste(self)-> None` (constructor)
- `execute(self) -> None` — Write the command to stdout and flush it immediately.
- `queue(self) -> None` — Queue the command on stdout; it is written on the next flush.

#### `DisableBracketedPaste` — Command disabling bracketed-paste mode.

- `DisableBracketedPaste(self)-> None` (constructor)
- `execute(self) -> None` — Write the command to stdout and flush it immediately.
- `queue(self) -> None` — Queue the command on stdout; it is written on the next flush.

#### `EnableFocusChange` — Command enabling focus gained/lost events.

- `EnableFocusChange(self)-> None` (constructor)
- `execute(self) -> None` — Write the command to stdout and flush it immediately.
- `queue(self) -> None` — Queue the command on stdout; it is written on the next flush.

#### `DisableFocusChange` — Command disabling focus gained/lost events.

- `DisableFocusChange(self)-> None` (constructor)
- `execute(self) -> None` — Write the command to stdout and flush it immediately.
- `queue(self) -> None` — Queue the command on stdout; it is written on the next flush.

### Terminal / cursor / window commands

#### `MoveTo` — Move the cursor to `(x, y)`; `(0, 0)` is the top-left cell.

- `MoveTo(self, x: int, y: int)-> None` (constructor)
- `execute(self) -> None` — Execute the command on stdout and flush.
- `queue(self) -> None` — Queue the command on stdout without flushing.

#### `MoveToColumn` — Move the cursor to the given column on the current row (0-based).

- `MoveToColumn(self, column: int)-> None` (constructor)
- `execute(self) -> None` — Execute the command on stdout and flush.
- `queue(self) -> None` — Queue the command on stdout without flushing.

#### `MoveToRow` — Move the cursor to the given row on the current column (0-based).

- `MoveToRow(self, row: int)-> None` (constructor)
- `execute(self) -> None` — Execute the command on stdout and flush.
- `queue(self) -> None` — Queue the command on stdout without flushing.

#### `MoveToNextLine` — Move the cursor `count` lines down and to the first column (1-based).

- `MoveToNextLine(self, count: int)-> None` (constructor)
- `execute(self) -> None` — Execute the command on stdout and flush.
- `queue(self) -> None` — Queue the command on stdout without flushing.

#### `MoveToPreviousLine` — Move the cursor `count` lines up and to the first column (1-based).

- `MoveToPreviousLine(self, count: int)-> None` (constructor)
- `execute(self) -> None` — Execute the command on stdout and flush.
- `queue(self) -> None` — Queue the command on stdout without flushing.

#### `MoveUp` — Move the cursor up by `count` cells (1-based).

- `MoveUp(self, count: int)-> None` (constructor)
- `execute(self) -> None` — Execute the command on stdout and flush.
- `queue(self) -> None` — Queue the command on stdout without flushing.

#### `MoveDown` — Move the cursor down by `count` cells (1-based).

- `MoveDown(self, count: int)-> None` (constructor)
- `execute(self) -> None` — Execute the command on stdout and flush.
- `queue(self) -> None` — Queue the command on stdout without flushing.

#### `MoveLeft` — Move the cursor left by `count` cells (1-based).

- `MoveLeft(self, count: int)-> None` (constructor)
- `execute(self) -> None` — Execute the command on stdout and flush.
- `queue(self) -> None` — Queue the command on stdout without flushing.

#### `MoveRight` — Move the cursor right by `count` cells (1-based).

- `MoveRight(self, count: int)-> None` (constructor)
- `execute(self) -> None` — Execute the command on stdout and flush.
- `queue(self) -> None` — Queue the command on stdout without flushing.

#### `SavePosition` — Save the current cursor position.

- `SavePosition(self)-> None` (constructor)
- `execute(self) -> None` — Execute the command on stdout and flush.
- `queue(self) -> None` — Queue the command on stdout without flushing.

#### `RestorePosition` — Restore the cursor position saved with `SavePosition`.

- `RestorePosition(self)-> None` (constructor)
- `execute(self) -> None` — Execute the command on stdout and flush.
- `queue(self) -> None` — Queue the command on stdout without flushing.

#### `Hide` — Hide the cursor.

- `Hide(self)-> None` (constructor)
- `execute(self) -> None` — Execute the command on stdout and flush.
- `queue(self) -> None` — Queue the command on stdout without flushing.

#### `Show` — Show the cursor.

- `Show(self)-> None` (constructor)
- `execute(self) -> None` — Execute the command on stdout and flush.
- `queue(self) -> None` — Queue the command on stdout without flushing.

#### `EnableBlinking` — Enable cursor blinking.

- `EnableBlinking(self)-> None` (constructor)
- `execute(self) -> None` — Execute the command on stdout and flush.
- `queue(self) -> None` — Queue the command on stdout without flushing.

#### `DisableBlinking` — Disable cursor blinking.

- `DisableBlinking(self)-> None` (constructor)
- `execute(self) -> None` — Execute the command on stdout and flush.
- `queue(self) -> None` — Queue the command on stdout without flushing.

#### `SetCursorStyle` — The shape of the terminal cursor (crossterm `SetCursorStyle`).

- `SetCursorStyle(self)-> None` (constructor)
- `execute(self) -> None` — Execute the command on stdout and flush.
- `queue(self) -> None` — Queue the command on stdout without flushing.
- class attributes (enum-style): `DefaultUserShape`, `BlinkingBlock`, `SteadyBlock`, `BlinkingUnderScore`, `SteadyUnderScore`, `BlinkingBar`, `SteadyBar`

#### `ClearTerminal` — Clear part of the terminal.

- `ClearTerminal(self, clear_type: ClearType)-> None` (constructor)
- `@property` `clear_type(self) -> ClearType` — The part of the terminal this command clears.
- `execute(self) -> None` — Execute the command on stdout and flush.
- `queue(self) -> None` — Queue the command on stdout without flushing.

#### `ClearType` — The part of the terminal buffer that `ClearTerminal` erases.

- class attributes (enum-style): `All`, `Purge`, `FromCursorDown`, `FromCursorUp`, `CurrentLine`, `UntilNewLine`

#### `TerminalClearType` — The part of the terminal buffer that `ClearTerminal` erases.

- (construct via static constructors / class attributes)

#### `ScrollUp` — Scroll the terminal up by `count` lines.

- `ScrollUp(self, count: int)-> None` (constructor)
- `execute(self) -> None` — Execute the command on stdout and flush.
- `queue(self) -> None` — Queue the command on stdout without flushing.

#### `ScrollDown` — Scroll the terminal down by `count` lines.

- `ScrollDown(self, count: int)-> None` (constructor)
- `execute(self) -> None` — Execute the command on stdout and flush.
- `queue(self) -> None` — Queue the command on stdout without flushing.

#### `SetTitle` — Set the terminal window title.

- `SetTitle(self, title: str)-> None` (constructor)
- `execute(self) -> None` — Execute the command on stdout and flush.
- `queue(self) -> None` — Queue the command on stdout without flushing.
- `@property` `title(self) -> str` — The title this command sets.

#### `SetSize` — Resize the terminal buffer to `columns` x `rows`.

- `SetSize(self, columns: int, rows: int)-> None` (constructor)
- `@property` `columns(self) -> int` — The requested column count.
- `execute(self) -> None` — Execute the command on stdout and flush.
- `queue(self) -> None` — Queue the command on stdout without flushing.
- `@property` `rows(self) -> int` — The requested row count.

#### `EnterAlternateScreen` — Switch to the alternate screen buffer.

- `EnterAlternateScreen(self)-> None` (constructor)
- `execute(self) -> None` — Execute the command on stdout and flush.
- `queue(self) -> None` — Queue the command on stdout without flushing.

#### `LeaveAlternateScreen` — Switch back to the main screen buffer.

- `LeaveAlternateScreen(self)-> None` (constructor)
- `execute(self) -> None` — Execute the command on stdout and flush.
- `queue(self) -> None` — Queue the command on stdout without flushing.

#### `EnableLineWrap` — Enable terminal line wrapping.

- `EnableLineWrap(self)-> None` (constructor)
- `execute(self) -> None` — Execute the command on stdout and flush.
- `queue(self) -> None` — Queue the command on stdout without flushing.

#### `DisableLineWrap` — Disable terminal line wrapping.

- `DisableLineWrap(self)-> None` (constructor)
- `execute(self) -> None` — Execute the command on stdout and flush.
- `queue(self) -> None` — Queue the command on stdout without flushing.

#### `BeginSynchronizedUpdate` — Begin a synchronized terminal update (no tearing).

- `BeginSynchronizedUpdate(self)-> None` (constructor)
- `execute(self) -> None` — Execute the command on stdout and flush.
- `queue(self) -> None` — Queue the command on stdout without flushing.

#### `EndSynchronizedUpdate` — End a synchronized terminal update.

- `EndSynchronizedUpdate(self)-> None` (constructor)
- `execute(self) -> None` — Execute the command on stdout and flush.
- `queue(self) -> None` — Queue the command on stdout without flushing.

### Clipboard

#### `CopyToClipboard` — Copy content to the terminal host clipboard with OSC 52.

- `@property` `content(self) -> str` — The text this command copies.
- `@property` `destination(self) -> ClipboardSelection` — The clipboard destinations.
- `execute(self) -> None` — Execute the command on stdout and flush.
- `queue(self) -> None` — Queue the command on stdout without flushing.
- `@staticmethod` `to_clipboard_from(content: str) -> CopyToClipboard` — Create a copy command that writes to the default clipboard.
- `@staticmethod` `to_primary_from(content: str) -> CopyToClipboard` — Create a copy command that writes to the primary selection.

#### `ClipboardSelection` — An ordered list of clipboard destinations for a copy.

- `ClipboardSelection(self, types: list[ClipboardType] | None = ...)-> None` (constructor)
- `__str__(self) -> str`
- `@staticmethod` `parse(text: str) -> ClipboardSelection` — Parse a selection from its OSC 52 "Pc" string (e.g. `"cp"`).
- `@property` `types(self) -> list[ClipboardType]` — The ordered clipboard destinations.

#### `ClipboardType` — A clipboard destination for `CopyToClipboard` (OSC 52 "Pc" value).

- `ClipboardType(self, value: str)-> None` (constructor)
- `osc52_char(self) -> str` — The OSC 52 character for this clipboard type.
- `@staticmethod` `other(value: str) -> ClipboardType` — Any other clipboard type, from its OSC 52 character.
- class attributes (enum-style): `Clipboard`, `Primary`

### ANSI styling & output commands

#### `AnsiColor` — A crossterm ANSI colour.

- `AnsiColor(self, value: object)-> None` (constructor)
- `@staticmethod` `ansi_value(index: int) -> AnsiColor` — A 256-colour palette entry.
- `@staticmethod` `black() -> AnsiColor` — Black.
- `@staticmethod` `blue() -> AnsiColor` — Light blue.
- `@staticmethod` `cyan() -> AnsiColor` — Light cyan.
- `@staticmethod` `dark_blue() -> AnsiColor` — Dark blue.
- `@staticmethod` `dark_cyan() -> AnsiColor` — Dark cyan.
- `@staticmethod` `dark_green() -> AnsiColor` — Dark green.
- `@staticmethod` `dark_grey() -> AnsiColor` — Dark grey.
- `@staticmethod` `dark_magenta() -> AnsiColor` — Dark magenta.
- `@staticmethod` `dark_red() -> AnsiColor` — Dark red.
- `@staticmethod` `dark_yellow() -> AnsiColor` — Dark yellow.
- `@staticmethod` `from_name(name: str) -> AnsiColor` — Create a colour from its name (case-insensitive, e.g. `"dark_red"`).
- `@staticmethod` `green() -> AnsiColor` — Light green.
- `@staticmethod` `grey() -> AnsiColor` — Grey.
- `@staticmethod` `indexed(index: int) -> AnsiColor` — A 256-colour palette entry (alias of `ansi_value`).
- `@staticmethod` `magenta() -> AnsiColor` — Light magenta.
- `@staticmethod` `red() -> AnsiColor` — Light red.
- `@staticmethod` `reset() -> AnsiColor` — The terminal default colour.
- `@staticmethod` `rgb(r: int, g: int, b: int) -> AnsiColor` — A true-colour RGB value.
- `@staticmethod` `white() -> AnsiColor` — White.
- `@staticmethod` `yellow() -> AnsiColor` — Light yellow.

#### `AnsiColors` — Optional foreground/background colours (crossterm `Colors`).

- `@property` `background(self) -> AnsiColor | None` — The background colour, or `None`.
- `@staticmethod` `empty() -> AnsiColors` — Create a colour pair with neither colour set.
- `@property` `foreground(self) -> AnsiColor | None` — The foreground colour, or `None`.
- `then(self, other: AnsiColors) -> AnsiColors` — Apply this pair and then `other`, with `other` taking precedence.

#### `AnsiContentStyle` — Colours and attributes applied to content (crossterm `ContentStyle`).

- `AnsiContentStyle(self)-> None` (constructor)
- `apply(self, content: str) -> StyledContent` — Apply this style to `content`, producing a `StyledContent`.
- `@property` `attributes(self) -> Attributes` — The attribute set.
- `@property` `background_color(self) -> AnsiColor | None` — The background colour, or `None`.
- `bg(self, color: AnsiColor) -> AnsiContentStyle` — Return a copy with the background colour set.
- `fg(self, color: AnsiColor) -> AnsiContentStyle` — Return a copy with the foreground colour set.
- `@property` `foreground_color(self) -> AnsiColor | None` — The foreground colour, or `None`.
- `set_attribute(self, attribute: TextAttribute) -> AnsiContentStyle` — Return a copy with one more attribute set.
- `set_attributes(self, attributes: Attributes) -> AnsiContentStyle` — Return a copy with the whole attribute set replaced.
- `underline(self, color: AnsiColor) -> AnsiContentStyle` — Return a copy with the underline colour set.
- `@property` `underline_color(self) -> AnsiColor | None` — The underline colour, or `None`.

#### `StyledContent` — Content paired with a style, ready to print with `PrintStyledContent`.

- `@property` `content(self) -> str` — The wrapped text.
- `@property` `style(self) -> AnsiContentStyle` — The style applied to the text.

#### `TextAttribute` — A crossterm text attribute.

- `sgr(self) -> str` — The SGR parameter string for this attribute (e.g. `"1"` for bold).
- class attributes (enum-style): `Reset`, `Bold`, `Dim`, `Italic`, `Underlined`, `DoubleUnderlined`, `Undercurled`, `Underdotted`, `Underdashed`, `SlowBlink`, `RapidBlink`, `Reverse`, `Hidden`, `CrossedOut`, `Fraktur`, `NoBold`, `NormalIntensity`, `NoItalic`, `NoUnderline`, `NoBlink`, `NoReverse`, `NoHidden`, `NotCrossedOut`, `Framed`, `Encircled`, `OverLined`, `NotFramedOrEncircled`, `NotOverLined`

#### `Attributes` — A set of crossterm text attributes.

- `Attributes(self)-> None` (constructor)
- `__and__(self, other: Attributes) -> Attributes`
- `__or__(self, other: Attributes) -> Attributes`
- `__xor__(self, other: Attributes) -> Attributes`
- `extend(self, other: Attributes) -> None` — Add all attributes from `other` to this set in place.
- `has(self, attribute: TextAttribute) -> bool` — Whether `attribute` is in this set.
- `is_empty(self) -> bool` — Whether this set contains no attributes.
- `@staticmethod` `none() -> Attributes` — Create an empty attribute set.
- `set(self, attribute: TextAttribute) -> None` — Add `attribute` to this set in place.
- `toggle(self, attribute: TextAttribute) -> None` — Toggle `attribute` in this set in place.
- `unset(self, attribute: TextAttribute) -> None` — Remove `attribute` from this set in place.
- `with_attribute(self, attribute: TextAttribute) -> Attributes` — Return a copy of this set with `attribute` added.
- `without_attribute(self, attribute: TextAttribute) -> Attributes` — Return a copy of this set with `attribute` removed.

#### `Print` — Print plain text.

- `Print(self, text: str)-> None` (constructor)
- `execute(self) -> None` — Execute the command on stdout and flush.
- `queue(self) -> None` — Queue the command on stdout without flushing.
- `@property` `text(self) -> str` — The text this command prints.

#### `PrintStyledContent` — Print text with an ANSI style applied.

- `PrintStyledContent(self, content: StyledContent)-> None` (constructor)
- `@property` `content(self) -> str` — The wrapped text.
- `execute(self) -> None` — Execute the command on stdout and flush.
- `queue(self) -> None` — Queue the command on stdout without flushing.
- `@property` `style(self) -> AnsiContentStyle` — The style applied to the text.

#### `SetForegroundColor` — Set the foreground colour.

- `SetForegroundColor(self, color: AnsiColor)-> None` (constructor)
- `@property` `color(self) -> AnsiColor` — The colour this command sets.
- `execute(self) -> None` — Execute the command on stdout and flush.
- `queue(self) -> None` — Queue the command on stdout without flushing.

#### `SetBackgroundColor` — Set the background colour.

- `SetBackgroundColor(self, color: AnsiColor)-> None` (constructor)
- `@property` `color(self) -> AnsiColor` — The colour this command sets.
- `execute(self) -> None` — Execute the command on stdout and flush.
- `queue(self) -> None` — Queue the command on stdout without flushing.

#### `SetUnderlineColor` — Set the underline colour.

- `SetUnderlineColor(self, color: AnsiColor)-> None` (constructor)
- `@property` `color(self) -> AnsiColor` — The colour this command sets.
- `execute(self) -> None` — Execute the command on stdout and flush.
- `queue(self) -> None` — Queue the command on stdout without flushing.

#### `SetColors` — Set foreground and/or background colours in one command.

- `SetColors(self, colors: AnsiColors)-> None` (constructor)
- `@property` `colors(self) -> AnsiColors` — The colours this command sets.
- `execute(self) -> None` — Execute the command on stdout and flush.
- `queue(self) -> None` — Queue the command on stdout without flushing.

#### `SetStyle` — Set colours and attributes from an `AnsiContentStyle`.

- `SetStyle(self, style: AnsiContentStyle)-> None` (constructor)
- `execute(self) -> None` — Execute the command on stdout and flush.
- `queue(self) -> None` — Queue the command on stdout without flushing.
- `@property` `style(self) -> AnsiContentStyle` — The style this command applies.

#### `ResetColor` — Reset foreground and background colours to the terminal defaults.

- `ResetColor(self)-> None` (constructor)
- `execute(self) -> None` — Execute the command on stdout and flush.
- `queue(self) -> None` — Queue the command on stdout without flushing.

#### `SetAttribute` — Set a single text attribute.

- `SetAttribute(self, attribute: TextAttribute)-> None` (constructor)
- `@property` `attribute(self) -> TextAttribute` — The attribute this command sets.
- `execute(self) -> None` — Execute the command on stdout and flush.
- `queue(self) -> None` — Queue the command on stdout without flushing.

#### `SetAttributes` — Set several text attributes at once.

- `SetAttributes(self, attributes: Attributes)-> None` (constructor)
- `@property` `attributes(self) -> Attributes` — The attribute set this command applies.
- `execute(self) -> None` — Execute the command on stdout and flush.
- `queue(self) -> None` — Queue the command on stdout without flushing.

### Text & styling

#### `Color` — A terminal colour value.

- `Color(self)-> None` (constructor)
- `@staticmethod` `black() -> Color`
- `@staticmethod` `blue() -> Color`
- `@staticmethod` `cyan() -> Color`
- `@staticmethod` `dark_gray() -> Color`
- `@staticmethod` `from_hsl(hue: float, saturation: float, lightness: float) -> Color` — Build an RGB colour from HSL components.
- `@staticmethod` `from_hsluv(hue: float, saturation: float, lightness: float) -> Color` — Build an RGB colour from HSLuv components.
- `@staticmethod` `from_str(text: str) -> Color` — Parse a colour from a string, with upstream `FromStr for Color` grammar.
- `@staticmethod` `from_u32(value: int) -> Color` — Build an RGB colour from a packed `0x00RRGGBB` integer.
- `@staticmethod` `gray() -> Color`
- `@staticmethod` `green() -> Color`
- `@staticmethod` `indexed(index: int) -> Color` — 256-colour indexed palette entry.
- `@staticmethod` `light_blue() -> Color`
- `@staticmethod` `light_cyan() -> Color`
- `@staticmethod` `light_green() -> Color`
- `@staticmethod` `light_magenta() -> Color`
- `@staticmethod` `light_red() -> Color`
- `@staticmethod` `light_yellow() -> Color`
- `@staticmethod` `magenta() -> Color`
- `@staticmethod` `parse(text: str) -> Color` — Alias for [`Color.from_str`](#method.from_str).
- `@staticmethod` `red() -> Color`
- `@staticmethod` `reset() -> Color` — The terminal default/reset colour.
- `@staticmethod` `rgb(r: int, g: int, b: int) -> Color` — True-colour RGB value.
- `@staticmethod` `white() -> Color`
- `@staticmethod` `yellow() -> Color`

#### `Modifier` — Bitfield of text modifiers (bold, italic, underlined, …).

- `Modifier(self)-> None` (constructor)
- `__and__(self, other: Modifier) -> Modifier`
- `__or__(self, other: Modifier) -> Modifier`
- `@staticmethod` `bold() -> Modifier`
- `@staticmethod` `crossed_out() -> Modifier`
- `@staticmethod` `dim() -> Modifier`
- `@staticmethod` `hidden() -> Modifier`
- `@staticmethod` `italic() -> Modifier`
- `@staticmethod` `rapid_blink() -> Modifier`
- `@staticmethod` `reversed() -> Modifier`
- `@staticmethod` `slow_blink() -> Modifier`
- `@staticmethod` `underlined() -> Modifier`

#### `Style` — A complete style descriptor: foreground colour, background colour, modifiers.

- `Style(self)-> None` (constructor)
- `add_modifier(self, modifier: Modifier) -> Style` — Add a modifier (bold, italic, …).
- `@property` `background(self) -> Color | None` — Return the background colour, or `None` if unset.
- `bg(self, color: Color) -> Style` — Set the background colour.
- `bold(self) -> Style`
- `crossed_out(self) -> Style`
- `dim(self) -> Style`
- `fg(self, color: Color) -> Style` — Set the foreground colour.
- `@property` `foreground(self) -> Color | None` — Return the foreground colour, or `None` if unset.
- `has_modifier(self, modifier: Modifier) -> bool` — Return `True` if `modifier` is applied to this style.
- `hidden(self) -> Style`
- `italic(self) -> Style`
- `patch(self, other: Style) -> Style` — Patch this style with another, overriding only set fields.
- `rapid_blink(self) -> Style`
- `remove_modifier(self, modifier: Modifier) -> Style` — Remove a modifier.
- `@staticmethod` `reset() -> Style` — Return a `Style` that resets every property.
- `reversed(self) -> Style`
- `slow_blink(self) -> Style`
- `underline_color(self, color: Color | None = ...) -> Style | Color | None` — Get the underline colour, or build a new `Style` with one.
- `underlined(self) -> Style`

#### `Span`

- `Span(self, content: str, style: Style | None = ...)-> None` (constructor)
- `@property` `content(self) -> str`
- `into_centered_line(self) -> Line` — Convert this span into a centered `Line`.
- `into_left_aligned_line(self) -> Line` — Convert this span into a left-aligned `Line`.
- `into_right_aligned_line(self) -> Line` — Convert this span into a right-aligned `Line`.
- `patch_style(self, style: Style) -> Span` — Patch this span's style with `style`, overriding only the fields `style` sets.
- `@staticmethod` `raw(content: str) -> Span` — Create a span with the default (unstyled) style.
- `rendered_width(self) -> int` — Measure non-control graphemes using Ratatui's buffer cell widths.
- `reset_style(self) -> Span` — Reset this span's style — equivalent to `patch_style(Style.reset())`.
- `@property` `style(self) -> Style | None`
- `styled(self, style: Style) -> Span`
- `styled_graphemes(self, base_style: Style | None = ...) -> list[StyledGrapheme]` — Split this span into grapheme clusters, each paired with its resolved `Style`.
- `to_centered_line(self) -> Line` — Upstream alias of `into_centered_line()` (deprecated in Rust).
- `to_left_aligned_line(self) -> Line` — Upstream alias of `into_left_aligned_line()` (deprecated in Rust).
- `to_right_aligned_line(self) -> Line` — Upstream alias of `into_right_aligned_line()` (deprecated in Rust).
- `width(self) -> int`

#### `Line`

- `Line(self, spans: list[Span] | None = ..., style: Style | None = ...)-> None` (constructor)
- `alignment(self, alignment: Alignment | str) -> Line` — Set the alignment of this line.
- `centered(self) -> Line`
- `@staticmethod` `from_string(s: str) -> Line`
- `left_aligned(self) -> Line`
- `patch_style(self, style: Style) -> Line` — Patch this line's style with `style`, overriding only the fields `style` sets.
- `push_span(self, span: Span) -> None`
- `@staticmethod` `raw(content: str) -> Line` — Create a line from raw content with the default style.
- `rendered_width(self) -> int` — Sum non-control grapheme cell widths across spans.
- `reset_style(self) -> Line` — Reset this line's style — equivalent to `patch_style(Style.reset())`.
- `right_aligned(self) -> Line`
- `@property` `spans(self) -> list[Span]`
- `style(self, style: Style) -> Line` — Replace this line's style, discarding any previous style.
- `styled(self, style: Style) -> Line`
- `styled_graphemes(self, base_style: Style | None = ...) -> list[StyledGrapheme]` — Split this line into grapheme clusters, each paired with its resolved `Style`.
- `width(self) -> int`

#### `Text`

- `Text(self, lines: list[Line] | None = ..., style: Style | None = ...)-> None` (constructor)
- `alignment(self, alignment: Alignment | str) -> Text` — Set the alignment of this text.
- `centered(self) -> Text`
- `@staticmethod` `from_string(s: str) -> Text`
- `@property` `height(self) -> int`
- `left_aligned(self) -> Text` — Left-align this text (shortcut for `alignment("left")`).
- `@property` `lines(self) -> list[Line]`
- `patch_style(self, style: Style) -> Text` — Patch this text's style with `style`, overriding only the fields `style` sets.
- `push_line(self, line: Line) -> None`
- `push_span(self, span: Span) -> None` — Append `span` to the last line, creating a line when the text is empty.
- `push_str(self, s: str) -> None`
- `@staticmethod` `raw(content: str) -> Text` — Create text from raw content, splitting it into lines.
- `rendered_width(self) -> int` — Maximum non-control grapheme cell width among its lines.
- `reset_style(self) -> Text` — Reset this text's style — equivalent to `patch_style(Style.reset())`.
- `right_aligned(self) -> Text`
- `style(self, style: Style) -> Text` — Replace this text's style, discarding any previous style.
- `styled(self, style: Style) -> Text`
- `width(self) -> int`

#### `StyledGrapheme` — A single grapheme cluster paired with the style it renders with.

- `StyledGrapheme(self, symbol: str, style: Style | None = ...)-> None` (constructor)
- `__repr__(self) -> str`
- `is_whitespace(self) -> bool` — Whether the symbol is whitespace (zero-width space counts; NBSP does not).
- `@property` `style(self) -> Style` — The resolved style for this grapheme.
- `@property` `symbol(self) -> str` — The grapheme cluster, e.g. `"a"` or `"👍"`.

#### `Masked` — A string that is masked when displayed — useful for password fields.

- `Masked(self, value: str, mask_char: str)-> None` (constructor)
- `__repr__(self) -> str`
- `__str__(self) -> str`
- `mask_char(self) -> str` — The character every displayed character is replaced with.
- `value(self) -> str` — The masked value — one `mask_char` per character of the original string.

### Layout

#### `Rect` — A rectangular region on the terminal screen.

- `Rect(self, x: int, y: int, width: int, height: int)-> None` (constructor)
- `area(self) -> int`
- `as_position(self) -> Position` — The top-left corner of the rect as a `Position`.
- `as_size(self) -> Size` — The size of the rect as a `Size`.
- `@property` `bottom(self) -> int`
- `centered(self, horizontal_constraint: Constraint | int, vertical_constraint: Constraint | int) -> Rect` — Center a rect horizontally and vertically inside this rect.
- `centered_horizontally(self, constraint: Constraint | int) -> Rect` — Center a rect of the given width / constraint inside this rect.
- `centered_vertically(self, constraint: Constraint | int) -> Rect` — Center a rect of the given height / constraint inside this rect.
- `clamp(self, other: Rect) -> Rect` — Move/resize this rect so that it fits inside `other`.
- `columns(self) -> list[Rect]` — One `Rect` of width 1 per column, left to right.
- `contains(self, other: Rect | Position) -> bool` — Test whether `other` is inside this rect.
- `@property` `height(self) -> int`
- `indent_x(self, offset: int) -> Rect` — Shift the rect right by `offset` and shrink its width by the same amount.
- `inner(self, horizontal: int = ..., vertical: int = ...) -> Rect` — Return the rect shrunk by horizontal/vertical margins.
- `intersection(self, other: Rect) -> Rect | None`
- `intersects(self, other: Rect) -> bool` — True when this rect and `other` overlap.
- `is_empty(self) -> bool`
- `layout_vec(self, layout: Layout) -> list[Rect]` — Split this rect using `layout` and return the resulting rects.
- `@property` `left(self) -> int`
- `offset(self, offset: Offset) -> Rect` — Move the rect by `offset` without changing its size.
- `outer(self, margin: Margin) -> Rect` — Return the rect grown by `margin` on every side.
- `positions(self) -> list[Position]` — Every cell position within the rect, in row-major order.
- `resize(self, size: Size) -> Rect` — Resize the rect to `size`, keeping the top-left corner.
- `@property` `right(self) -> int`
- `rows(self) -> list[Rect]` — One `Rect` of height 1 per row, top to bottom.
- `@property` `top(self) -> int`
- `union(self, other: Rect) -> Rect`
- `@property` `width(self) -> int`
- `@property` `x(self) -> int`
- `@property` `y(self) -> int`

#### `Constraint` — A sizing rule for layout children.

- `apply(self, length: int) -> int` — Resolve this constraint against an available `length` and return the size.
- `@staticmethod` `fill(n: int) -> Constraint`
- `@staticmethod` `from_fills(proportional_factors: list[int]) -> list[Constraint]` — Build a list of `Constraint.fill` values.
- `@staticmethod` `from_lengths(lengths: list[int]) -> list[Constraint]` — Build a list of `Constraint.length` values.
- `@staticmethod` `from_maxes(maxes: list[int]) -> list[Constraint]` — Build a list of `Constraint.max` values.
- `@staticmethod` `from_mins(mins: list[int]) -> list[Constraint]` — Build a list of `Constraint.min` values.
- `@staticmethod` `from_percentages(percentages: list[int]) -> list[Constraint]` — Build a list of `Constraint.percentage` values.
- `@staticmethod` `from_ratios(ratios: list[tuple[int, int]]) -> list[Constraint]` — Build a list of `Constraint.ratio` values from `(numerator, denominator)` pairs.
- `@staticmethod` `length(n: int) -> Constraint`
- `@staticmethod` `max(n: int) -> Constraint`
- `@staticmethod` `min(n: int) -> Constraint`
- `@staticmethod` `percentage(pct: int) -> Constraint`
- `@staticmethod` `ratio(num: int, den: int) -> Constraint`

#### `Direction` — Split axis for a Layout.

- `perpendicular(self) -> Direction` — The perpendicular direction: `Horizontal` -> `Vertical` and vice versa.
- class attributes (enum-style): `Horizontal`, `Vertical`

#### `Alignment` — Horizontal alignment for text and widgets.

- class attributes (enum-style): `Left`, `Center`, `Right`

#### `HorizontalAlignment` — Horizontal content alignment (ratatui 0.30 name for `Alignment`).

- `__repr__(self) -> str`
- class attributes (enum-style): `Left`, `Center`, `Right`

#### `VerticalAlignment` — Vertical content alignment.

- `__repr__(self) -> str`
- class attributes (enum-style): `Top`, `Center`, `Bottom`

#### `Layout` — A layout engine that splits a `Rect` into child `Rect`s.

- `Layout(self)-> None` (constructor)
- `constraints(self, constraints: list[Constraint]) -> Layout`
- `direction(self, direction: Direction) -> Layout`
- `flex(self, flex: Flex) -> Layout` — Set how excess space is distributed (`Flex`).
- `flex_mode(self, mode: str) -> Layout` — Flex mode: "start" | "end" | "center" | "space_between" | "space_around".
- `@staticmethod` `horizontal(constraints: list[Constraint]) -> Layout` — Create a horizontal layout with the given constraints.
- `horizontal_margin(self, horizontal: int) -> Layout` — Set the horizontal margin (overrides `margin` for the left/right sides).
- `margin(self, margin: int) -> Layout`
- `spacing(self, spacing: int | Spacing) -> Layout` — Set the spacing between segments (an `int` gap or a `Spacing` value).
- `split(self, area: Rect) -> list[Rect]` — Split `area` and return a list of `Rect` — one per constraint.
- `split_with_spacers(self, area: Rect) -> tuple[list[Rect], list[Rect]]` — Split `area` and return `(areas, spacers)` as two lists of `Rect`.
- `@staticmethod` `vertical(constraints: list[Constraint]) -> Layout` — Create a vertical layout with the given constraints.
- `vertical_margin(self, vertical: int) -> Layout` — Set the vertical margin (overrides `margin` for the top/bottom sides).

#### `Flex` — Flex justification mode for a `Layout`.

- `__repr__(self) -> str`
- class attributes (enum-style): `Legacy`, `Start`, `End`, `Center`, `SpaceBetween`, `SpaceEvenly`, `SpaceAround`

#### `Margin` — Spacing around a rectangular area.

- `Margin(self, horizontal: int, vertical: int)-> None` (constructor)
- `__eq__(self, other: Margin) -> bool`
- `__repr__(self) -> str`
- `@property` `horizontal(self) -> int` — Spacing applied to the left and right sides.
- `@property` `vertical(self) -> int` — Spacing applied to the top and bottom sides.

#### `Offset` — A relative movement of a `Rect` (positive x/y move right/down).

- `Offset(self, x: int, y: int)-> None` (constructor)
- `__eq__(self, other: Offset) -> bool`
- `__repr__(self) -> str`
- `@property` `x(self) -> int` — Horizontal movement (positive moves right).
- `@property` `y(self) -> int` — Vertical movement (positive moves down).

#### `Position` — A point in the terminal coordinate system (origin is the top-left corner).

- `Position(self, x: int, y: int)-> None` (constructor)
- `__eq__(self, other: Position) -> bool`
- `__repr__(self) -> str`
- `offset(self, offset: Offset) -> Position` — Move the position by `offset`, clamping to the `u16` range.
- `@property` `x(self) -> int` — The x coordinate (column).
- `@property` `y(self) -> int` — The y coordinate (row).

#### `Size` — A width/height pair in terminal cells.

- `Size(self, width: int, height: int)-> None` (constructor)
- `__eq__(self, other: Size) -> bool`
- `__repr__(self) -> str`
- `area(self) -> int` — Total number of cells covered by this size.
- `@property` `height(self) -> int` — The height in rows.
- `@property` `width(self) -> int` — The width in columns.
- `@staticmethod` `zero() -> Size` — The zero size.

#### `Spacing` — Spacing between layout segments: positive (`space`) or negative (`overlap`).

- `__eq__(self, other: Spacing) -> bool`
- `__repr__(self) -> str`
- `is_overlap(self) -> bool` — True for negative (overlapping) spacing.
- `is_space(self) -> bool` — True for positive spacing.
- `@staticmethod` `overlap(n: int) -> Spacing` — Negative spacing: segments overlap by `n` cells.
- `@staticmethod` `space(n: int) -> Spacing` — Positive spacing between segments.
- `@property` `value(self) -> int` — The spacing amount (always positive; see `is_overlap`).

#### `Columns` — Iterator-like helper yielding one `Rect` of width 1 per column.

- `Columns(self, rect: Rect)-> None` (constructor)
- `__len__(self) -> int`
- `__repr__(self) -> str`
- `to_list(self) -> list[Rect]` — Collect every column in the rectangle into a list (left to right).

#### `Positions` — Iterator-like helper yielding every cell `Position` in a rectangle.

- `Positions(self, rect: Rect)-> None` (constructor)
- `__len__(self) -> int`
- `__repr__(self) -> str`
- `to_list(self) -> list[Position]` — Collect every position into a list (row-major order).

#### `Rows` — Iterator-like helper yielding one `Rect` of height 1 per row.

- `Rows(self, rect: Rect)-> None` (constructor)
- `__len__(self) -> int`
- `__repr__(self) -> str`
- `to_list(self) -> list[Rect]` — Collect every row in the rectangle into a list (top to bottom).

### Buffer, cells & diffing

#### `Buffer` — An in-memory grid of styled cells used as ratatui's render target.

- `Buffer(self, area: Rect)-> None` (constructor)
- `@property` `area(self) -> Rect` — The area this buffer covers.
- `cell(self, x: int, y: int) -> BufferCell | None` — The cell at `(x, y)`, or `None` when the coordinates are outside the
- `cell_mut(self, x: int, y: int) -> BufferCell | None` — The cell at `(x, y)` as an editable copy, or `None` when outside the
- `content(self) -> list[BufferCell]` — All cells of the buffer, row-major, as detached [`BufferCell`] copies.
- `diff(self, other: Buffer) -> BufferDiff` — Collect the cells that changed between `self` and `other`.
- `@staticmethod` `empty(area: Rect) -> Buffer` — Create a blank buffer covering `area` (same as `Buffer(area)`).
- `@staticmethod` `filled(area: Rect, symbol: str = ...) -> Buffer` — Create a buffer covering `area` with every cell set to `symbol`.
- `get(self, x: int, y: int) -> BufferCell` — Like `cell`, but raises `IndexError` when `(x, y)` is outside the area.
- `get_mut(self, x: int, y: int) -> BufferCell` — Like `get`, returning an editable copy. Write it back with `set_cell`.
- `get_string(self, x: int, y: int, width: int) -> str` — Read the text content of `width` cells starting at `(x, y)`.
- `index_of(self, x: int, y: int) -> int` — The flat content index of the cell at `(x, y)`.
- `merge(self, other: Buffer) -> None` — Merge `other` into `self` (other overwrites non-empty cells).
- `pos_of(self, index: int) -> tuple[int, int]` — The global `(x, y)` coordinates of the flat content index `index`.
- `reset(self) -> None` — Reset all cells to blank.
- `resize(self, area: Rect) -> None` — Resize the buffer so its area becomes `area`.
- `set_cell(self, x: int, y: int, cell: BufferCell) -> None` — Write `cell` at `(x, y)`. Raises `IndexError` when outside the area.
- `set_line(self, x: int, y: int, line: object, max_width: int | None = ...) -> tuple[int, int]` — Write a line at `(x, y)`.
- `set_span(self, x: int, y: int, span: Span, max_width: int | None = None) -> tuple[int, int]` — Write a styled span and return its end coordinate.
- `set_string(self, x: int, y: int, text: str, style: Style | None = ...) -> None` — Write a plain string at `(x, y)` using an optional style.
- `set_stringn(self, x: int, y: int, text: str, width: int, style: Style | None = ...) -> tuple[int, int]` — Write at most `width` columns of `text` at `(x, y)`.
- `set_style(self, area: Rect, style: Style) -> None` — Apply `style` to every cell in `area` (clipped to the buffer).
- `@staticmethod` `with_lines(first: object, second: object = ...) -> Buffer` — Build a buffer from an iterable of lines (`str`, `Line` or `list[Span]`).

#### `BufferCell` — A single styled cell in a [`Buffer`] (ratatui's `buffer::Cell`).

- `BufferCell(self, symbol: str = ...)-> None` (constructor)
- `__eq__(self, other: object) -> bool`
- `@property` `bg(self) -> Color` — Background colour.
- `@property` `diff_option(self) -> CellDiffOption` — How this cell participates in diffing.
- `@property` `fg(self) -> Color` — Foreground colour.
- `merge_symbol(self, symbol: str, strategy: str | MergeStrategy | None = ...) -> None` — Merge `symbol` into the current symbol using the box-drawing merge
- `@property` `modifier(self) -> Modifier` — Text modifiers (bold, italic, …).
- `reset(self) -> None` — Reset the cell to a blank, unstyled state.
- `set_bg(self, color: Color) -> None` — Set the background colour.
- `set_char(self, ch: str) -> None` — Set the symbol to a single character. Raises `ValueError` otherwise.
- `set_diff_option(self, option: CellDiffOption) -> None` — Set how this cell participates in diffing.
- `set_fg(self, color: Color) -> None` — Set the foreground colour.
- `set_skip(self, skip: bool) -> None` — Set the legacy `skip` flag (prefer `set_diff_option` with
- `set_style(self, style: Style) -> None` — Apply a style: set colours that are defined and add/remove modifiers.
- `set_symbol(self, symbol: str) -> BufferCell` — Set the displayed symbol (may be a multi-column grapheme cluster).
- `@property` `skip(self) -> bool` — Whether this cell is flagged with the legacy `skip` flag.
- `style(self) -> Style` — The cell's style (colours + modifiers).
- `@property` `symbol(self) -> str` — The grapheme displayed in this cell (`" "` when unset).
- `@property` `underline_color(self) -> Color` — Underline colour.

#### `BufferDiff` — The changed cells between two [`Buffer`]s.

- `BufferDiff(self, prev: Buffer, next: Buffer)-> None` (constructor)
- `__iter__(self) -> object`
- `__len__(self) -> int`
- `@property` `area(self) -> Rect` — The diffed area (the union width, minimum height).
- `changed_cells(self) -> list[tuple[int, int, BufferCell]]` — The changed cells as `(x, y, BufferCell)` tuples.
- `is_empty(self) -> bool` — `True` when no cell changed.
- `@property` `next_buffer(self) -> Buffer` — The next (current) buffer.
- `@property` `prev_buffer(self) -> Buffer` — The previous buffer.

#### `CellDiffOption` — How a [`BufferCell`] participates when diffing two buffers.

- `@staticmethod` `always_update() -> CellDiffOption` — Always emit this cell, even when it compares equal to the previous one.
- `@staticmethod` `forced_width(width: int) -> CellDiffOption` — Pretend the symbol occupies `width` terminal columns regardless of its
- `@staticmethod` `none() -> CellDiffOption` — No special diff handling.
- `@staticmethod` `skip() -> CellDiffOption` — Skip this cell when diffing (do not emit it to the terminal).
- `@property` `variant(self) -> str` — Name of the variant: `"none"`, `"skip"`, `"always_update"` or
- `@property` `width(self) -> int | None` — The forced width, or `None` for every other variant.

### Widgets

#### `Block` — A bordered container widget.

- `Block(self)-> None` (constructor)
- `border_set(self, border_set: BorderSet) -> Block` — Set custom border symbols from a [`BorderSet`](crate::symbols::BorderSet).
- `border_style(self, style: Style) -> Block` — Style applied to the border characters.
- `border_type(self, bt: BorderType) -> Block` — Set the border visual type.
- `bordered(self) -> Block` — Enable all four borders.
- `borders_mask(self, flags: Borders) -> Block` — Object-based companion to [`borders`](Block.borders): set the visible
- `horizontal_space(self) -> tuple[int, int]` — Space taken up on the left and right by borders and padding,
- `inner(self, area: Rect) -> Rect` — Return the inner area of the block for a given outer `area`.
- `merge_borders(self, strategy: MergeStrategy) -> Block` — Set the border merging strategy used when borders overlap.
- `shadow(self, shadow: Shadow) -> Block` — Render a soft shadow behind the block (see [`Shadow`]).
- `style(self, style: Style) -> Block` — Set the block background / text style.
- `title(self, title: str | Span | Line | Text) -> Block` — Add a title and return a new block.
- `title_alignment(self, alignment: str) -> Block` — Set the horizontal alignment of the title ("left", "center", "right").
- `title_bottom(self, title: str | Span | Line | Text) -> Block` — Add a title at the bottom of the block.
- `title_position(self, position: TitlePosition) -> Block` — Set the default position for titles added with [`title`](Block.title):
- `title_style(self, style: Style) -> Block` — Style applied to the title text.
- `title_top(self, title: str | Span | Line | Text) -> Block` — Add a title explicitly rendered on the top border.
- `vertical_space(self) -> tuple[int, int]` — Space taken up on the top and bottom by borders, titles and padding,
- `with_padding(self, padding: Padding) -> Block` — Object-based companion to [`padding`](Block.padding): set the inner

#### `Paragraph` — A widget that renders a block of text with optional wrapping and scrolling.

- `Paragraph(self, text: Text)-> None` (constructor)
- `alignment(self, alignment: str) -> Paragraph`
- `block(self, block: Block) -> Paragraph`
- `centered(self) -> Paragraph`
- `@staticmethod` `from_string(s: str) -> Paragraph`
- `left_aligned(self) -> Paragraph`
- `line_count(self, width: int) -> int` — Number of lines needed to render the paragraph in `width` columns.
- `line_width(self) -> int` — Upstream Unicode string width; it can underestimate the cells needed to render some text. For buffer sizing, measure the underlying `Text.rendered_width()`.
- `right_aligned(self) -> Paragraph`
- `scroll(self, y: int = ..., x: int = ...) -> Paragraph`
- `style(self, style: Style) -> Paragraph`
- `wrap(self, wrap: bool = ..., trim: bool = ...) -> Paragraph` — Enable or disable word wrapping, optionally trimming leading whitespace.
- `wrapping(self, wrap: Wrap) -> Paragraph` — Enable wrapping with a [`Wrap`] configuration object.

#### `Wrap` — How a [`Paragraph`](crate::Paragraph) wraps text across lines.

- `Wrap(self, trim: bool = ...)-> None` (constructor)
- `__eq__(self, other: Wrap) -> bool`
- `__repr__(self) -> str`
- `@property` `trim(self) -> bool` — Whether leading whitespace is trimmed from wrapped lines.

#### `Borders` — Bitflags selecting which borders of a [`Block`](crate::Block) are drawn.

- `Borders(self, bits: int = 0)-> None` (constructor)
- `__and__(self, other: Borders) -> Borders`
- `__eq__(self, other: Borders) -> bool`
- `__hash__(self) -> int`
- `__invert__(self) -> Borders`
- `__or__(self, other: Borders) -> Borders`
- `__repr__(self) -> str`
- `__sub__(self, other: Borders) -> Borders`
- `__xor__(self, other: Borders) -> Borders`
- `@staticmethod` `all() -> Borders` — All four borders.
- `bits(self) -> int` — Raw bit representation (`TOP=1`, `RIGHT=2`, `BOTTOM=4`, `LEFT=8`).
- `contains(self, other: Borders) -> bool` — `True` when every flag set in `other` is also set in `self`.
- `@staticmethod` `empty() -> Borders` — No borders.
- `@staticmethod` `from_bits(bits: int) -> Borders | None` — Build a border bitmask from raw bits, returning `None` when invalid.
- `intersects(self, other: Borders) -> bool` — `True` when at least one flag set in `other` is also set in `self`.
- `is_all(self) -> bool` — `True` when all four borders are selected.
- `is_empty(self) -> bool` — `True` when no border is selected.
- class attributes (enum-style): `TOP`, `RIGHT`, `BOTTOM`, `LEFT`, `ALL`, `NONE`

#### `BorderType` — The visual style of a block border.

- `@staticmethod` `border_symbols(border_type: BorderType) -> BorderSet` — The complete set of border symbols used by this border type.
- `to_border_set(self) -> BorderSet` — The complete set of border symbols used by this border type.
- class attributes (enum-style): `Plain`, `Rounded`, `Double`, `Thick`, `QuadrantInside`, `QuadrantOutside`, `LightDoubleDashed`, `HeavyDoubleDashed`, `LightTripleDashed`, `HeavyTripleDashed`, `LightQuadrupleDashed`, `HeavyQuadrupleDashed`

#### `BorderSet` — A complete set of border-drawing symbols (`symbols::border::Set`).

- `@property` `bottom_left(self) -> str` — Bottom-left corner symbol.
- `@property` `bottom_right(self) -> str` — Bottom-right corner symbol.
- `@property` `horizontal_bottom(self) -> str` — Bottom horizontal edge symbol.
- `@property` `horizontal_top(self) -> str` — Top horizontal edge symbol.
- `@property` `top_left(self) -> str` — Top-left corner symbol.
- `@property` `top_right(self) -> str` — Top-right corner symbol.
- `@property` `vertical_left(self) -> str` — Left vertical edge symbol.
- `@property` `vertical_right(self) -> str` — Right vertical edge symbol.

#### `Padding` — Inner padding of a [`Block`](crate::Block) (upstream `block::Padding`).

- `__eq__(self, other: Padding) -> bool`
- `__repr__(self) -> str`
- `@property` `bottom(self) -> int` — Bottom padding.
- `@staticmethod` `from_bottom(value: int) -> Padding` — Padding on the bottom side only.
- `@staticmethod` `from_left(value: int) -> Padding` — Padding on the left side only.
- `@staticmethod` `from_right(value: int) -> Padding` — Padding on the right side only.
- `@staticmethod` `from_top(value: int) -> Padding` — Padding on the top side only.
- `@staticmethod` `horizontal(value: int) -> Padding` — Equal padding on the left and right, `0` on top and bottom.
- `@property` `left(self) -> int` — Left padding.
- `@staticmethod` `proportional(value: int) -> Padding` — Visually proportional padding: `2 * value` horizontally, `value`
- `@property` `right(self) -> int` — Right padding.
- `@staticmethod` `symmetric(x: int, y: int) -> Padding` — Symmetric padding: `x` on the left/right, `y` on the top/bottom.
- `@property` `top(self) -> int` — Top padding.
- `@staticmethod` `uniform(value: int) -> Padding` — Equal padding on all four sides.
- `@staticmethod` `vertical(value: int) -> Padding` — Equal padding on the top and bottom, `0` on left and right.
- `@staticmethod` `zero() -> Padding` — Padding with all four sides set to `0`.

#### `Shadow` — A soft shadow rendered behind a [`Block`](crate::Block).

- `__repr__(self) -> str`
- `@staticmethod` `block() -> Shadow` — A shadow filled with full block symbols.
- `@staticmethod` `custom(effect: Dimmed) -> Shadow` — A shadow using a cell effect; only [`Dimmed`] is supported because
- `@staticmethod` `dark_shade() -> Shadow` — A shadow filled with dark shade symbols.
- `@staticmethod` `light_shade() -> Shadow` — A shadow filled with light shade symbols.
- `@staticmethod` `medium_shade() -> Shadow` — A shadow filled with medium shade symbols.
- `@staticmethod` `new(effect: Dimmed) -> Shadow` — Alias of [`custom`](Shadow.custom).
- `offset(self, offset: Offset) -> Shadow` — Set the shadow offset relative to the block area
- `@staticmethod` `overlay() -> Shadow` — A shadow that only applies style (leaves cell symbols untouched).
- `style(self, style: Style) -> Shadow` — Set the style applied to the shadow cells.
- `@staticmethod` `symbol(symbol: str) -> Shadow` — A shadow filled with `symbol` in every covered cell.

#### `Dimmed` — The built-in shadow effect that dims the cells covered by a shadow.

- `Dimmed(self)-> None` (constructor)
- `__repr__(self) -> str`
- `apply(self, shadow_area: Rect, base_area: Rect, buffer: Buffer) -> None` — Apply the dim effect to `shadow_area`, skipping cells inside `base_area`.

#### `TitlePosition` — Default position of a block title: `TitlePosition.Top` or `.Bottom`.

- `__repr__(self) -> str`
- class attributes (enum-style): `Top`, `Bottom`

#### `Fill` — A widget that fills its whole area with a single repeated symbol and style.

- `Fill(self, symbol: str = ...)-> None` (constructor)
- `__repr__(self) -> str`
- `style(self, style: Style) -> Fill` — Set the style painted into every cell.
- `symbol(self, symbol: str) -> Fill` — Set the symbol painted into every cell.

#### `Clear` — A widget that clears its area (paints it with the default style).

- `Clear(self)-> None` (constructor)

#### `RatatuiLogo` — A widget that renders the Ratatui logo.

- `RatatuiLogo(self, size: RatatuiLogoSize | None = ...)-> None` (constructor)
- `__repr__(self) -> str`
- `size(self, size: RatatuiLogoSize) -> RatatuiLogo` — Set the logo size.
- `@staticmethod` `small() -> RatatuiLogo` — Create the small logo.
- `@staticmethod` `tiny() -> RatatuiLogo` — Create the tiny (default) logo.

#### `RatatuiLogoSize` — Size of the [`RatatuiLogo`] widget.

- `__repr__(self) -> str`
- `__str__(self) -> str`
- class attributes (enum-style): `Tiny`, `Small`

#### `RatatuiMascot` — A widget that renders the Ratatui mascot.

- `RatatuiMascot(self, eye_color: MascotEyeColor | None = ...)-> None` (constructor)
- `set_eye(self, rat_eye: MascotEyeColor) -> RatatuiMascot` — Set the eye color/state.

#### `MascotEyeColor` — State for the mascot's eye.

- class attributes (enum-style): `Default`, `Red`

#### `List` — A scrollable, selectable list of items.

- `List(self, items: list[ListItem])-> None` (constructor)
- `block(self, block: Block) -> List`
- `direction(self, dir: ListDirection) -> List`
- `highlight_spacing(self, spacing: HighlightSpacing) -> List` — Set when the highlight-symbol column is allocated
- `highlight_style(self, style: Style) -> List`
- `highlight_symbol(self, sym: str) -> List`
- `is_empty(self) -> bool` — True when the list has no items (`List::is_empty`).
- `items(self, items: list[ListItem]) -> List` — Replace the items of the list (`List::items`).
- `len(self) -> int` — Number of items in the list (`List::len`).
- `repeat_highlight_symbol(self, v: bool) -> List`
- `scroll_padding(self, padding: int) -> List` — Keep `padding` items visible above and below the selected item
- `style(self, style: Style) -> List`

#### `ListState` — Mutable selection state for a `List`.

- `ListState(self)-> None` (constructor)
- `offset(self, value: int) -> None`
- `scroll_down_by(self, amount: int) -> None` — Scroll the selection down by `amount` items (`ListState::scroll_down_by`).
- `scroll_up_by(self, amount: int) -> None` — Scroll the selection up by `amount` items (`ListState::scroll_up_by`).
- `select(self, index: int | None = ...) -> None`
- `select_first(self) -> None`
- `select_last(self) -> None`
- `select_next(self) -> None`
- `select_previous(self) -> None`
- `selected(self, value: int | None) -> None`
- `with_offset(self, offset: int) -> ListState` — Return a copy of this state with the scroll offset set
- `with_selected(self, index: int | None = ...) -> ListState` — Return a copy of this state with the selected index set

#### `ListItem` — A single item in a `List`.

- `ListItem(self, text: str, style: Style | None = ...)-> None` (constructor)
- `@staticmethod` `from_text(text: Text) -> ListItem`
- `height(self) -> int` — Height of the item in lines (`ListItem::height` upstream).
- `style(self, style: Style) -> ListItem`
- `width(self) -> int` — Width of the widest line of the item (`ListItem::width` upstream).

#### `ListDirection` — Direction in which the list scrolls.

- class attributes (enum-style): `TopToBottom`, `BottomToTop`

#### `Table` — A scrollable table widget with row and column selection.

- `block(self, block: Block) -> Table`
- `cell_highlight_style(self, style: Style) -> Table` — Set the style of the selected cell (`Table::cell_highlight_style`).
- `column_highlight_style(self, style: Style) -> Table` — Set the style of the selected column (`Table::column_highlight_style`).
- `column_spacing(self, n: int) -> Table`
- `column_widths(self, widths: list[Constraint]) -> Table`
- `flex(self, flex: Flex) -> Table` — Set how extra horizontal space is distributed among the columns
- `footer(self, row: Row) -> Table`
- `header(self, row: Row) -> Table`
- `highlight_spacing(self, spacing: HighlightSpacing) -> Table` — Set when the highlight-symbol column is allocated
- `highlight_style(self, style: Style) -> Table`
- `highlight_symbol(self, sym: str) -> Table`
- `row_highlight_style(self, style: Style) -> Table` — Set the style of the selected row (`Table::row_highlight_style`).
- `rows(self, rows: list[Row]) -> Table` — Replace the rows of the table (`Table::rows`).
- `style(self, style: Style) -> Table`
- `widths(self, widths: list[Constraint]) -> Table` — Set the column width constraints (`Table::widths`).

#### `TableState` — Mutable selection state for a `Table`.

- `TableState(self)-> None` (constructor)
- `@property` `offset(self) -> int`
- `scroll_down_by(self, amount: int) -> None` — Scroll the selected row down by `amount` (`TableState::scroll_down_by`).
- `scroll_left_by(self, amount: int) -> None` — Scroll the selected column left by `amount`
- `scroll_right_by(self, amount: int) -> None` — Scroll the selected column right by `amount`
- `scroll_up_by(self, amount: int) -> None` — Scroll the selected row up by `amount` (`TableState::scroll_up_by`).
- `select(self, index: int | None = ...) -> None`
- `select_cell(self, indexes: tuple[int, int] | None = ...) -> None` — Select a cell by `(row, column)` tuple, or clear it with `None`
- `select_column(self, index: int | None = ...) -> None` — Select a column, or clear the column selection with `None`
- `select_first(self) -> None`
- `select_first_column(self) -> None` — Select the first column (`TableState::select_first_column`).
- `select_last(self) -> None`
- `select_last_column(self) -> None` — Select the last column (`TableState::select_last_column`).
- `select_next(self) -> None`
- `select_next_column(self) -> None` — Select the next column or the first one (`TableState::select_next_column`).
- `select_previous(self) -> None`
- `select_previous_column(self) -> None` — Select the previous column or the last one
- `selected(self, value: int | None) -> None`
- `@property` `selected_cell(self) -> tuple[int, int] | None` — Indexes of the selected cell as `(row, column)`, or `None`
- `selected_column(self, value: int | None) -> None` — Index of the selected column (`TableState::selected_column`).
- `with_offset(self, offset: int) -> TableState` — Return a copy of this state with the row offset set
- `with_selected(self, index: int | None = ...) -> TableState` — Return a copy of this state with the selected row set
- `with_selected_cell(self, indexes: tuple[int, int] | None = ...) -> TableState` — Return a copy of this state with the selected cell set
- `with_selected_column(self, index: int | None = ...) -> TableState` — Return a copy of this state with the selected column set

#### `Row` — A row of cells in a table.

- `Row(self, cells: list[Cell])-> None` (constructor)
- `bottom_margin(self, margin: int) -> Row` — Blank lines inserted after the row (`Row::bottom_margin`). Default `0`.
- `cells(self, cells: list[Cell]) -> Row` — Replace the cells of the row (`Row::cells`).
- `@staticmethod` `from_strings(texts: list[str]) -> Row`
- `height(self, height: int) -> Row`
- `height_with_margin(self) -> int` — Total height of the row including both margins
- `style(self, style: Style) -> Row`
- `top_margin(self, margin: int) -> Row` — Blank lines inserted before the row (`Row::top_margin`). Default `0`.

#### `Cell` — A single styled cell in a table row.

- `Cell(self, text: str, style: Style | None = ...)-> None` (constructor)
- `column_span(self, column_span: int) -> Cell` — Number of table columns this cell spans (`Cell::column_span`).
- `content(self, content: Text | str) -> Cell` — Replace the cell content (`Cell::content`).
- `style(self, style: Style) -> Cell`

#### `HighlightSpacing` — When to allocate the column reserved for the highlight symbol.

- `__repr__(self) -> str`
- `should_add(self, has_selection: bool) -> bool` — Whether the selection column should be allocated.
- class attributes (enum-style): `Always`, `WhenSelected`, `Never`

#### `Tabs` — A tab bar widget.

- `Tabs(self, titles: list[str])-> None` (constructor)
- `block(self, block: Block) -> Tabs`
- `divider(self, d: str) -> Tabs`
- `highlight_style(self, style: Style) -> Tabs`
- `padding(self, left: str, right: str) -> Tabs`
- `padding_left(self, left: str) -> Tabs` — Set the padding drawn on the left of each tab.
- `padding_right(self, right: str) -> Tabs` — Set the padding drawn on the right of each tab.
- `select(self, index: int) -> Tabs`
- `style(self, style: Style) -> Tabs`
- `titles(self, titles: list[str]) -> Tabs` — Replace the tab titles.

#### `Gauge` — A filled progress bar spanning the full area.

- `Gauge(self)-> None` (constructor)
- `block(self, block: Block) -> Gauge`
- `gauge_style(self, style: Style) -> Gauge`
- `label(self, label: str) -> Gauge`
- `percent(self, pct: int) -> Gauge`
- `ratio(self, ratio: float) -> Gauge`
- `style(self, style: Style) -> Gauge`
- `use_unicode(self, v: bool) -> Gauge`

#### `LineGauge` — A thin single-line progress indicator.

- `LineGauge(self)-> None` (constructor)
- `block(self, block: Block) -> LineGauge`
- `filled_style(self, style: Style) -> LineGauge` — Style of the filled part of the gauge.
- `filled_symbol(self, symbol: str) -> LineGauge` — Symbol used for the filled part of the gauge.
- `gauge_style(self, style: Style) -> LineGauge`
- `label(self, label: str) -> LineGauge`
- `line_set(self, name: str) -> LineGauge` — Line set: "normal" | "thick" | "double".
- `percent(self, pct: int) -> LineGauge`
- `ratio(self, ratio: float) -> LineGauge`
- `style(self, style: Style) -> LineGauge`
- `unfilled_style(self, style: Style) -> LineGauge` — Style of the unfilled part of the gauge.
- `unfilled_symbol(self, symbol: str) -> LineGauge` — Symbol used for the unfilled part of the gauge.

#### `BarChart` — A vertical or horizontal bar chart.

- `BarChart(self)-> None` (constructor)
- `bar_gap(self, g: int) -> BarChart`
- `bar_set(self, bar_set: BarSet) -> BarChart` — Set of bar symbols used to draw the bars (e.g. `BAR_THREE_LEVELS`).
- `bar_style(self, s: Style) -> BarChart`
- `bar_width(self, w: int) -> BarChart`
- `block(self, block: Block) -> BarChart`
- `data(self, group: BarGroup) -> BarChart`
- `direction(self, direction: Direction) -> BarChart`
- `group_gap(self, g: int) -> BarChart`
- `@staticmethod` `grouped(groups: list[BarGroup]) -> BarChart` — A chart made of pre-built `BarGroup`s (upstream `BarChart::grouped`).
- `@staticmethod` `horizontal(bars: list[Bar]) -> BarChart` — One group of bars rendered horizontally (upstream `BarChart::horizontal`).
- `label_style(self, s: Style) -> BarChart`
- `max(self, m: int) -> BarChart`
- `style(self, s: Style) -> BarChart`
- `value_style(self, s: Style) -> BarChart`
- `@staticmethod` `vertical(bars: list[Bar]) -> BarChart` — One group of bars rendered vertically (upstream `BarChart::vertical`).

#### `BarGroup` — A labelled group of bars.

- `BarGroup(self, bars: list[Bar], label: str | None = ...)-> None` (constructor)
- `bars(self, bars: list[Bar]) -> BarGroup` — Replace the bars of the group.
- `label(self, label: str) -> BarGroup` — Set the group label.
- `max(self) -> int | None` — Highest bar value in this group (`None` for an empty group).
- `@staticmethod` `with_label(label: str, bars: list[Bar]) -> BarGroup` — Create a labelled group (upstream `BarGroup::with_label`).

#### `Bar` — A single bar in a bar chart.

- `Bar(self, value: int, label: str | None = ...)-> None` (constructor)
- `label(self, label: str) -> Bar` — Set the label drawn under (or inside) the bar.
- `style(self, style: Style) -> Bar`
- `text_value(self, tv: str) -> Bar`
- `value(self, value: int) -> Bar` — Set the value displayed inside the bar.
- `value_style(self, style: Style) -> Bar`
- `@staticmethod` `with_label(label: str, value: int) -> Bar` — Create a bar with a label (upstream `Bar::with_label`).

#### `BarSet` — A set of bar symbols (`symbols::bar::Set`).

- `@property` `empty(self) -> str` — Empty (zero) symbol.
- `@property` `five_eighths(self) -> str` — Five-eighths bar symbol.
- `@property` `full(self) -> str` — Full bar symbol.
- `@property` `half(self) -> str` — Half bar symbol.
- `@property` `one_eighth(self) -> str` — One-eighth bar symbol.
- `@property` `one_quarter(self) -> str` — One-quarter bar symbol.
- `@property` `seven_eighths(self) -> str` — Seven-eighths bar symbol.
- `@property` `three_eighths(self) -> str` — Three-eighths bar symbol.
- `@property` `three_quarters(self) -> str` — Three-quarters bar symbol.

#### `Sparkline` — A compact single-row sparkline chart.

- `Sparkline(self)-> None` (constructor)
- `absent_value_style(self, style: Style) -> Sparkline` — Style used for absent (`None`) values.
- `absent_value_symbol(self, symbol: str) -> Sparkline` — Symbol used for absent (`None`) values (default: `SHADE_EMPTY`).
- `bar_set(self, bar_set: BarSet) -> Sparkline` — Set of bar symbols used to draw the sparkline (e.g. `BAR_NINE_LEVELS`).
- `block(self, block: Block) -> Sparkline`
- `data(self, data: list[int | None | SparklineBar]) -> Sparkline` — Set the data: a sequence of `int`, `None` (absent) or `SparklineBar`.
- `direction(self, direction: RenderDirection) -> Sparkline` — Render direction, either `RenderDirection.LeftToRight` (default) or
- `max(self, m: int) -> Sparkline`
- `style(self, style: Style) -> Sparkline`

#### `SparklineBar` — One bar of a [`Sparkline`](crate::Sparkline).

- `SparklineBar(self, value: int | None = ..., style: Style | None = ...)-> None` (constructor)
- `__repr__(self) -> str`
- `@staticmethod` `absent() -> SparklineBar` — An absent bar (equivalent to `SparklineBar(None)`).
- `style(self, style: Style) -> SparklineBar` — Set the style of this bar (patched on top of the sparkline style).
- `@property` `value(self) -> int | None` — The value of the bar, or `None` when the bar is absent.

#### `RenderDirection` — Direction in which a [`Sparkline`](crate::Sparkline) is rendered.

- `__repr__(self) -> str`
- `__str__(self) -> str`
- class attributes (enum-style): `LeftToRight`, `RightToLeft`

#### `Scrollbar` — A scroll indicator widget.

- `Scrollbar(self, orientation: ScrollbarOrientation | None = ...)-> None` (constructor)
- `begin_style(self, st: Style) -> Scrollbar`
- `begin_symbol(self, symbol: str | None = ...) -> Scrollbar` — Set the begin symbol (`None` hides it).
- `end_style(self, st: Style) -> Scrollbar`
- `end_symbol(self, symbol: str | None = ...) -> Scrollbar` — Set the end symbol (`None` hides it).
- `orientation(self, o: ScrollbarOrientation) -> Scrollbar`
- `orientation_and_symbol(self, o: ScrollbarOrientation, symbols: ScrollbarSet) -> Scrollbar` — Set the orientation and the symbols for every part at once.
- `style(self, style: Style) -> Scrollbar` — Apply one style to the track, thumb, begin and end parts.
- `symbols(self, symbols: ScrollbarSet) -> Scrollbar` — Apply a whole symbol set (e.g. `SCROLLBAR_DOUBLE_VERTICAL`).
- `thumb_style(self, st: Style) -> Scrollbar`
- `thumb_symbol(self, symbol: str) -> Scrollbar` — Set the thumb symbol.
- `track_style(self, st: Style) -> Scrollbar`
- `track_symbol(self, symbol: str | None = ...) -> Scrollbar` — Set the track symbol (`None` hides the track).

#### `ScrollbarState` — Mutable scroll position state.

- `ScrollbarState(self)-> None` (constructor)
- `content_length(self, n: int) -> ScrollbarState` — Set the total length of the scrollable content (builder style).
- `first(self) -> None` — Jump to the start of the content.
- `get_position(self) -> int` — Current scroll position.
- `last(self) -> None` — Jump to the end of the content.
- `next(self) -> None` — Increment the position by one (never past the content length).
- `position(self, p: int) -> ScrollbarState` — Set the scroll position (builder style — returns new state).
- `prev(self) -> None` — Decrement the position by one (never below zero).
- `scroll(self, direction: ScrollDirection | int) -> None` — Scroll one step in the given direction.
- `scroll_next(self) -> None` — Legacy alias for [`next`](Self::next).
- `scroll_prev(self) -> None` — Legacy alias for [`prev`](Self::prev).
- `viewport_content_length(self, n: int) -> ScrollbarState` — Set the length of the content visible in the viewport (builder style).

#### `ScrollbarOrientation` — Orientation of a scrollbar.

- `is_horizontal(self) -> bool` — `True` for `HorizontalBottom` / `HorizontalTop`.
- `is_vertical(self) -> bool` — `True` for `VerticalRight` / `VerticalLeft`.
- class attributes (enum-style): `VerticalRight`, `VerticalLeft`, `HorizontalBottom`, `HorizontalTop`

#### `ScrollDirection` — Direction of a scroll, used by `ScrollbarState.scroll` and scroll helpers.

- `__repr__(self) -> str`
- `__str__(self) -> str`
- class attributes (enum-style): `Forward`, `Backward`

#### `ScrollbarSet` — A set of scrollbar symbols (`symbols::scrollbar::Set`).

- `@property` `begin(self) -> str` — Begin symbol (arrow at the start of the track).
- `@property` `end(self) -> str` — End symbol (arrow at the end of the track).
- `@property` `thumb(self) -> str` — Thumb symbol (the moving part).
- `@property` `track(self) -> str` — Track symbol (the line the thumb slides along).

#### `BlockSet` — A set of block (fractional fill) symbols (`symbols::block::Set`).

- `@property` `empty(self) -> str` — Empty (unfilled) symbol.
- `@property` `five_eighths(self) -> str` — Five-eighths block symbol.
- `@property` `full(self) -> str` — Full block symbol.
- `@property` `half(self) -> str` — Half block symbol.
- `@property` `one_eighth(self) -> str` — One-eighth block symbol.
- `@property` `one_quarter(self) -> str` — One-quarter block symbol.
- `@property` `seven_eighths(self) -> str` — Seven-eighths block symbol.
- `@property` `three_eighths(self) -> str` — Three-eighths block symbol.
- `@property` `three_quarters(self) -> str` — Three-quarters block symbol.

#### `LineSet` — A complete set of line-drawing symbols (`symbols::line::Set`).

- `@property` `bottom_left(self) -> str` — Bottom-left corner symbol.
- `@property` `bottom_right(self) -> str` — Bottom-right corner symbol.
- `@property` `cross(self) -> str` — Four-way crossing symbol.
- `@property` `horizontal(self) -> str` — Horizontal line symbol.
- `@property` `horizontal_down(self) -> str` — Junction with a line going down.
- `@property` `horizontal_up(self) -> str` — Junction with a line going up.
- `@property` `top_left(self) -> str` — Top-left corner symbol.
- `@property` `top_right(self) -> str` — Top-right corner symbol.
- `@property` `vertical(self) -> str` — Vertical line symbol.
- `@property` `vertical_left(self) -> str` — Junction with a line leaving to the left.
- `@property` `vertical_right(self) -> str` — Junction with a line leaving to the right.

### Chart, canvas & calendar

#### `Chart`

- `Chart(self, datasets: list[Dataset])-> None` (constructor)
- `add_dataset(self, dataset: Dataset) -> Chart`
- `block(self, block: Block) -> Chart`
- `datasets(self, datasets: list[Dataset]) -> Chart`
- `hidden_legend_constraints(self, width: Constraint, height: Constraint) -> Chart`
- `legend_position(self, position: LegendPosition | None = ...) -> Chart`
- `style(self, style: Style) -> Chart`
- `x_axis(self, axis: Axis) -> Chart`
- `y_axis(self, axis: Axis) -> Chart`

#### `Axis`

- `Axis(self)-> None` (constructor)
- `bounds(self, min: float, max: float) -> Axis`
- `labels(self, labels: list[str]) -> Axis`
- `labels_alignment(self, alignment: str) -> Axis`
- `style(self, style: Style) -> Axis`
- `title(self, title: str) -> Axis`

#### `Dataset`

- `Dataset(self, data: list[tuple[float, float]])-> None` (constructor)
- `data(self, data: list[tuple[float, float]]) -> Dataset`
- `fill_to_y(self, fill_to_y: float) -> Dataset` — Y coordinate the area is filled to when `graph_type` is `GraphType.Area`.
- `graph_type(self, graph_type: GraphType) -> Dataset`
- `marker(self, marker: Marker) -> Dataset`
- `name(self, name: str) -> Dataset`
- `style(self, style: Style) -> Dataset`

#### `GraphType`

- class attributes (enum-style): `Scatter`, `Line`, `Bar`, `Area`

#### `LegendPosition`

- class attributes (enum-style): `Top`, `TopRight`, `TopLeft`, `Left`, `Right`, `Bottom`, `BottomRight`, `BottomLeft`

#### `Marker`

- `@staticmethod` `Custom(c: str) -> Marker` — A marker that paints every point with the given character.
- `@staticmethod` `custom(c: str) -> Marker` — Alias for `Marker.Custom(c)` following the snake_case constructor style.
- `@property` `custom_char(self) -> str | None` — The custom character, or `None` for the predefined markers.
- class attributes (enum-style): `Dot`, `Block`, `Bar`, `Braille`, `HalfBlock`, `Quadrant`, `Sextant`, `Octant`

#### `Canvas` — A drawable canvas: collect shapes, then render with `frame.render_widget`.

- `Canvas(self, width: int, height: int)-> None` (constructor)
- `background_color(self, color: Color) -> Canvas` — Change the background colour of the entire canvas.
- `block(self, block: Block) -> Canvas` — Wrap the canvas in a [`Block`].
- `clear(self) -> None`
- `draw(self, shape: Circle | Rectangle | CanvasLine | FilledLine | Points | Label) -> None` — Draw a shape object (`Circle`, `Rectangle`, `CanvasLine`, `FilledLine`,
- `draw_line(self, x1: float, y1: float, x2: float, y2: float) -> None`
- `draw_point(self, x: float, y: float) -> None`
- `draw_rect(self, x: float, y: float, w: float, h: float) -> None`
- `@property` `len(self) -> int`
- `marker(self, marker: Marker) -> Canvas` — Change the marker (dot pattern) used to paint the shapes.
- `paint(self, callable: Callable[[Painter], None]) -> Canvas` — Set a Python callback invoked with a [`Painter`] on every render.

#### `CanvasLine` — A line drawn on a [`Canvas`] (upstream `widgets::canvas::Line`).

- `__repr__(self) -> str`
- `@property` `color(self) -> Color` — The colour of the line.
- `@property` `x1(self) -> float` — `x` of the starting point.
- `@property` `x2(self) -> float` — `x` of the ending point.
- `@property` `y1(self) -> float` — `y` of the starting point.
- `@property` `y2(self) -> float` — `y` of the ending point.

#### `Circle` — A circle drawn on a [`Canvas`] (upstream `widgets::canvas::Circle`).

- `__repr__(self) -> str`
- `@property` `color(self) -> Color` — The colour of the circle.
- `@property` `radius(self) -> float` — The radius of the circle.
- `@property` `x(self) -> float` — The `x` coordinate of the centre.
- `@property` `y(self) -> float` — The `y` coordinate of the centre.

#### `Rectangle` — A rectangle drawn on a [`Canvas`] (upstream `widgets::canvas::Rectangle`).

- `__repr__(self) -> str`
- `@property` `color(self) -> Color` — The colour of the rectangle.
- `@property` `height(self) -> float` — The height of the rectangle.
- `@property` `width(self) -> float` — The width of the rectangle.
- `@property` `x(self) -> float` — The `x` position of the bottom-left corner.
- `@property` `y(self) -> float` — The `y` position of the bottom-left corner.

#### `Points` — A scatter of points drawn on a [`Canvas`] (upstream `widgets::canvas::Points`).

- `__repr__(self) -> str`
- `@property` `color(self) -> Color` — The colour of the points.
- `@property` `coords(self) -> list[tuple[float, float]]` — The `(x, y)` coordinates to draw.

#### `FilledLine` — A filled line drawn on a [`Canvas`] (upstream `widgets::canvas::FilledLine`).

- `__repr__(self) -> str`
- `@property` `color(self) -> Color` — The colour of the line and the filled area.
- `@property` `fill_to_y(self) -> float` — The `y` coordinate the area is filled to.
- `@property` `x1(self) -> float` — `x` of the starting point.
- `@property` `x2(self) -> float` — `x` of the ending point.
- `@property` `y1(self) -> float` — `y` of the starting point.
- `@property` `y2(self) -> float` — `y` of the ending point.

#### `Label` — A text label printed on a [`Canvas`] (upstream `widgets::canvas::Label`).

- `__repr__(self) -> str`
- `@property` `style(self) -> Style | None` — The optional style of the label.
- `@property` `text(self) -> str` — The text of the label.
- `@property` `x(self) -> float` — The `x` coordinate of the label.
- `@property` `y(self) -> float` — The `y` coordinate of the label.

#### `Painter` — Records canvas drawing operations; passed to `Canvas.paint` callables.

- `__repr__(self) -> str`
- `bounds(self) -> tuple[list[float], list[float]]` — The canvas coordinate bounds as `(x_bounds, y_bounds)`.
- `context(self) -> Context` — A [`Context`] view sharing this painter's operations.
- `get_point(self, x: float, y: float) -> tuple[int, int] | None` — Convert `(x, y)` canvas coordinates to a grid point.
- `@property` `height(self) -> int` — Height of the canvas in terminal cells.
- `layer(self) -> None` — Save the current grid as a layer and start a new one.
- `marker(self, marker: Marker) -> None` — Change the marker used to paint shapes.
- `paint(self, x: int, y: int, color: Color) -> None` — Paint a single cell of the grid (grid coordinates, not canvas coordinates).
- `print(self, x: float, y: float, text: str, style: Style | None = ...) -> None` — Print text on the canvas at `(x, y)` in canvas coordinates.
- `@property` `width(self) -> int` — Width of the canvas in terminal cells.

#### `Context` — Canvas drawing context (upstream `widgets::canvas::Context`).

- `__repr__(self) -> str`
- `@property` `height(self) -> int` — Height of the canvas in terminal cells.
- `layer(self) -> None` — Save the current grid as a layer and start a new one.
- `marker(self, marker: Marker) -> None` — Change the marker used to paint shapes.
- `painter(self) -> Painter` — A [`Painter`] view sharing this context's operations.
- `print(self, x: float, y: float, text: str, style: Style | None = ...) -> None` — Print text on the canvas at `(x, y)` in canvas coordinates.
- `@property` `width(self) -> int` — Width of the canvas in terminal cells.
- `@property` `x_bounds(self) -> list[float]` — The canvas `x` bounds as `[left, right]`.
- `@property` `y_bounds(self) -> list[float]` — The canvas `y` bounds as `[bottom, top]`.

#### `Map` — A world map rendered onto a canvas.

- `Map(self, resolution: MapResolution | None = ...)-> None` (constructor)
- `resolution(self, resolution: MapResolution) -> Map`

#### `MapResolution` — Detail level of the world map.

- class attributes (enum-style): `Low`, `High`

#### `Monthly` — Monthly calendar widget.

- `Monthly(self, display_date: CalendarDate, events: CalendarEventStore)-> None` (constructor)
- `block(self, block: Block) -> Monthly` — Wrap the calendar in a `Block`.
- `default_style(self, style: Style) -> Monthly` — Set the default style applied to all un-styled days.
- `height(self) -> int` — Height in lines needed to render the calendar (accounts for the block).
- `show_month_header(self, style: Style) -> Monthly` — Show the month/year header line in `style`.
- `show_surrounding(self, style: Style) -> Monthly` — Show dates from the preceding/following months in `style`.
- `show_weekdays_header(self, style: Style) -> Monthly` — Show the weekday abbreviations header (Su Mo Tu …) in `style`.
- `width(self) -> int` — Width in columns needed to render the calendar (accounts for the block).

#### `CalendarDate` — A calendar date (year, month, day) used with the Monthly calendar widget.

- `@property` `day(self) -> int` — Day component.
- `@staticmethod` `from_ymd(year: int, month: int, day: int) -> CalendarDate` — Construct a date from year, month (1-12), and day.
- `@property` `month(self) -> int` — Month component (1-12).
- `@staticmethod` `today() -> CalendarDate` — Today's date in UTC.
- `@property` `year(self) -> int` — Year component.

#### `CalendarEventStore` — A store for calendar events: maps dates to display styles.

- `CalendarEventStore(self)-> None` (constructor)
- `add(self, date: CalendarDate, style: Style) -> None` — Mark a date with a style.
- `add_today(self, style: Style) -> None` — Highlight today's date with the given style.
- `get_style(self, date: CalendarDate) -> Style` — Style configured for `date`, or the default style when it has no event.
- `@staticmethod` `today(style: Style) -> CalendarEventStore` — Return a new store with today's date styled.
- `@staticmethod` `today_highlighted(style: Style) -> CalendarEventStore` — Return a new store with today highlighted in the given style.

### Symbols & palettes

#### `Palette` — A Tailwind CSS colour palette (`style::palette::tailwind::Palette`).

- `@property` `c100(self) -> Color` — Shade 100.
- `@property` `c200(self) -> Color` — Shade 200.
- `@property` `c300(self) -> Color` — Shade 300.
- `@property` `c400(self) -> Color` — Shade 400.
- `@property` `c50(self) -> Color` — Shade 50 (lightest).
- `@property` `c500(self) -> Color` — Shade 500 (the base colour).
- `@property` `c600(self) -> Color` — Shade 600.
- `@property` `c700(self) -> Color` — Shade 700.
- `@property` `c800(self) -> Color` — Shade 800.
- `@property` `c900(self) -> Color` — Shade 900.
- `@property` `c950(self) -> Color` — Shade 950 (darkest).

#### `AccentedPalette` — A Material Design palette with accent colours

- `@property` `a100(self) -> Color` — Accent shade 100.
- `@property` `a200(self) -> Color` — Accent shade 200.
- `@property` `a400(self) -> Color` — Accent shade 400.
- `@property` `a700(self) -> Color` — Accent shade 700.
- `@property` `c100(self) -> Color` — Shade 100.
- `@property` `c200(self) -> Color` — Shade 200.
- `@property` `c300(self) -> Color` — Shade 300.
- `@property` `c400(self) -> Color` — Shade 400.
- `@property` `c50(self) -> Color` — Shade 50 (lightest).
- `@property` `c500(self) -> Color` — Shade 500 (the base colour).
- `@property` `c600(self) -> Color` — Shade 600.
- `@property` `c700(self) -> Color` — Shade 700.
- `@property` `c800(self) -> Color` — Shade 800.
- `@property` `c900(self) -> Color` — Shade 900 (darkest base shade).

#### `NonAccentedPalette` — A Material Design palette without accent colours

- `@property` `c100(self) -> Color` — Shade 100.
- `@property` `c200(self) -> Color` — Shade 200.
- `@property` `c300(self) -> Color` — Shade 300.
- `@property` `c400(self) -> Color` — Shade 400.
- `@property` `c50(self) -> Color` — Shade 50 (lightest).
- `@property` `c500(self) -> Color` — Shade 500 (the base colour).
- `@property` `c600(self) -> Color` — Shade 600.
- `@property` `c700(self) -> Color` — Shade 700.
- `@property` `c800(self) -> Color` — Shade 800.
- `@property` `c900(self) -> Color` — Shade 900 (darkest).

#### `MergeStrategy` — How two overlapping symbols should be merged.

- `merge(self, prev: str, next: str) -> str` — Merge the `prev` symbol into the `next` symbol using this strategy.
- class attributes (enum-style): `Replace`, `Exact`, `Fuzzy`

### Backends (testing & crossterm)

#### `TestBackend` — An in-memory backend for headless rendering assertions.

- `TestBackend(self, width: int, height: int)-> None` (constructor)
- `assert_buffer(self, expected: Buffer) -> None` — Assert that the screen buffer equals `expected`.
- `assert_buffer_lines(self, lines: object) -> None` — Assert that the screen buffer equals the given lines.
- `assert_cursor_position(self, position: Position) -> None` — Assert that the cursor is at `position`.
- `assert_scrollback(self, expected: Buffer) -> None` — Assert that the scrollback buffer equals `expected`.
- `assert_scrollback_empty(self) -> None` — Assert that the scrollback buffer is empty.
- `assert_scrollback_lines(self, lines: object) -> None` — Assert that the scrollback buffer equals the given lines.
- `@property` `buffer(self) -> Buffer` — A copy of the backend's screen buffer.
- `clear(self) -> None` — Clear the screen buffer.
- `@property` `cursor_position(self) -> Position` — The current cursor position.
- `@property` `cursor_visible(self) -> bool` — Whether the cursor is currently visible.
- `resize(self, width: int, height: int) -> None` — Resize the screen buffer to `width` × `height` cells.
- `@property` `scrollback(self) -> Buffer` — A copy of the backend's scrollback buffer.
- `to_string(self) -> str` — The screen contents as plain, escape-free text (one line per row).
- `@staticmethod` `with_lines(lines: object) -> TestBackend` — Create a `TestBackend` sized from an iterable of lines.

#### `CrosstermBackend` — The crossterm backend writing to stdout.

- `CrosstermBackend(self)-> None` (constructor)
- `clear(self) -> None` — Clear the visible display area.
- `clear_region(self, clear_type: BackendClearType) -> None` — Clear the region described by `clear_type`.
- `flush(self) -> None` — Flush buffered backend output.
- `get_cursor_position(self) -> Position` — Read the cursor position.
- `hide_cursor(self) -> None` — Hide the cursor.
- `set_cursor_position(self, position: Position) -> None` — Move the cursor to `position`.
- `show_cursor(self) -> None` — Show the cursor.
- `size(self) -> Size` — The terminal size in columns/rows.
- `window_size(self) -> WindowSize` — The terminal window size in characters and pixels.

#### `WindowSize` — The terminal window size in characters and pixels.

- `@property` `columns(self) -> int` — Width in character columns (alias of `width`).
- `@property` `columns_rows(self) -> Size` — The character-cell size (`Size`).
- `@property` `height(self) -> int` — Height in character rows.
- `@property` `pixels(self) -> Size` — The pixel size (`Size`); `0×0` when the platform does not report it.
- `@property` `rows(self) -> int` — Height in character rows (alias of `height`).
- `@property` `width(self) -> int` — Width in character columns.

#### `BackendClearType` — The region of the terminal display area cleared by a backend.

- `@property` `name(self) -> str` — The variant name (`"All"`, `"AfterCursor"`, …).
- class attributes (enum-style): `All`, `AfterCursor`, `BeforeCursor`, `CurrentLine`, `UntilNewLine`

### Input prompts

#### `TextPrompt` — A single-line text input prompt widget.

- `TextPrompt(self, label: str, render_style: TextRenderStyle | None = ...)-> None` (constructor)
- `with_render_style(self, style: TextRenderStyle) -> TextPrompt` — Return a new `TextPrompt` with the given render style (builder).

#### `PasswordPrompt` — A password input prompt — identical to `TextPrompt` but always masks input.

- `PasswordPrompt(self, label: str)-> None` (constructor)

#### `TextState` — Mutable state owned by a [`TextPrompt`] or [`PasswordPrompt`].

- `TextState(self, initial: str = ...)-> None` (constructor)
- `blur(self) -> None` — Remove keyboard focus from this prompt.
- `clear_input(self) -> None` — Erase the input buffer and reset cursor to 0.
- `@property` `cursor_pos(self) -> int` — Current cursor position as a 0-based character index.
- `focus(self) -> None` — Give keyboard focus to this prompt.
- `handle_key(self, ev: object) -> bool` — Handle a key event using readline-style bindings.
- `is_aborted(self) -> bool` — `True` after the user pressed Esc or Ctrl+C.
- `is_complete(self) -> bool` — `True` after the user pressed Enter.
- `@property` `is_focused(self) -> bool` — Whether this prompt currently holds focus.
- `is_pending(self) -> bool` — `True` while the prompt is still waiting for input.
- `reset(self) -> None` — Clear the input buffer and reset status to `Pending`.
- `reset_status(self) -> None` — Reset the status to `Pending` without clearing the input buffer.
- `set_value(self, v: str) -> None` — Replace the text buffer with `v`; cursor moves to end.
- `@property` `status(self) -> PromptStatus` — The current [`PromptStatus`].
- `value(self) -> str` — Return the current text buffer as a `str`.

#### `TextRenderStyle` — Controls how input characters are displayed inside a `TextPrompt`.

- class attributes (enum-style): `Normal`, `Password`, `Invisible`

#### `PromptStatus` — Current lifecycle status of a prompt.

- class attributes (enum-style): `Pending`, `Complete`, `Aborted`

### Errors

#### `PytatuiError` — Base class for all pytatui errors.

- (construct via static constructors / class attributes)

#### `BackendError` — Raised when the terminal backend encounters an I/O or init error.

- (construct via static constructors / class attributes)

#### `LayoutError` — Raised when layout constraints cannot be satisfied.

- (construct via static constructors / class attributes)

#### `RenderError` — Raised when a render/draw cycle fails.

- (construct via static constructors / class attributes)

#### `AsyncError` — Raised for async runtime or callback bridging failures.

- (construct via static constructors / class attributes)

#### `StyleError` — Raised when an invalid style value is provided.

- (construct via static constructors / class attributes)

#### `ParseColorError` — Raised when a string cannot be parsed as a color.

- (construct via static constructors / class attributes)

### Constants

**BAR_** (10)

`BAR_FIVE_EIGHTHS`='▅', `BAR_FULL`='█', `BAR_HALF`='▄', `BAR_NINE_LEVELS`(BarSet), `BAR_ONE_EIGHTH`='▁', `BAR_ONE_QUARTER`='▂', `BAR_SEVEN_EIGHTHS`='▇', `BAR_THREE_EIGHTHS`='▃', `BAR_THREE_LEVELS`(BarSet), `BAR_THREE_QUARTERS`='▆'

**BLOCK_** (10)

`BLOCK_FIVE_EIGHTHS`='▋', `BLOCK_FULL`='█', `BLOCK_HALF`='▌', `BLOCK_NINE_LEVELS`(BlockSet), `BLOCK_ONE_EIGHTH`='▏', `BLOCK_ONE_QUARTER`='▎', `BLOCK_SEVEN_EIGHTHS`='▉', `BLOCK_THREE_EIGHTHS`='▍', `BLOCK_THREE_LEVELS`(BlockSet), `BLOCK_THREE_QUARTERS`='▊'

**BORDER_** (37)

`BORDER_DOUBLE`(BorderSet), `BORDER_EMPTY`(BorderSet), `BORDER_FULL`(BorderSet), `BORDER_HEAVY_DOUBLE_DASHED`(BorderSet), `BORDER_HEAVY_QUADRUPLE_DASHED`(BorderSet), `BORDER_HEAVY_TRIPLE_DASHED`(BorderSet), `BORDER_LIGHT_DOUBLE_DASHED`(BorderSet), `BORDER_LIGHT_QUADRUPLE_DASHED`(BorderSet), `BORDER_LIGHT_TRIPLE_DASHED`(BorderSet), `BORDER_ONE_EIGHTH_BOTTOM_EIGHT`='▁', `BORDER_ONE_EIGHTH_LEFT_EIGHT`='▏', `BORDER_ONE_EIGHTH_RIGHT_EIGHT`='▕', `BORDER_ONE_EIGHTH_TALL`(BorderSet), `BORDER_ONE_EIGHTH_TOP_EIGHT`='▔', `BORDER_ONE_EIGHTH_WIDE`(BorderSet), `BORDER_PLAIN`(BorderSet), `BORDER_PROPORTIONAL_TALL`(BorderSet), `BORDER_PROPORTIONAL_WIDE`(BorderSet), `BORDER_QUADRANT_BLOCK`='█', `BORDER_QUADRANT_BOTTOM_HALF`='▄', `BORDER_QUADRANT_BOTTOM_LEFT`='▖', `BORDER_QUADRANT_BOTTOM_RIGHT`='▗', `BORDER_QUADRANT_INSIDE`(BorderSet), `BORDER_QUADRANT_LEFT_HALF`='▌', `BORDER_QUADRANT_OUTSIDE`(BorderSet), `BORDER_QUADRANT_RIGHT_HALF`='▐', `BORDER_QUADRANT_TOP_HALF`='▀', `BORDER_QUADRANT_TOP_LEFT`='▘', `BORDER_QUADRANT_TOP_LEFT_BOTTOM_LEFT_BOTTOM_RIGHT`='▙', `BORDER_QUADRANT_TOP_LEFT_BOTTOM_RIGHT`='▚', `BORDER_QUADRANT_TOP_LEFT_TOP_RIGHT_BOTTOM_LEFT`='▛', `BORDER_QUADRANT_TOP_LEFT_TOP_RIGHT_BOTTOM_RIGHT`='▜', `BORDER_QUADRANT_TOP_RIGHT`='▝', `BORDER_QUADRANT_TOP_RIGHT_BOTTOM_LEFT`='▞', `BORDER_QUADRANT_TOP_RIGHT_BOTTOM_LEFT_BOTTOM_RIGHT`='▟', `BORDER_ROUNDED`(BorderSet), `BORDER_THICK`(BorderSet)

**BRAILLE_** (1)

`BRAILLE`(list)

**DOT_** (1)

`DOT`='•'

**HALF_** (3)

`HALF_BLOCK_FULL`='█', `HALF_BLOCK_LOWER`='▄', `HALF_BLOCK_UPPER`='▀'

**LINE_** (59)

`LINE_BOTTOM_LEFT`='└', `LINE_BOTTOM_RIGHT`='┘', `LINE_CROSS`='┼', `LINE_DOUBLE`(LineSet), `LINE_DOUBLE_BOTTOM_LEFT`='╚', `LINE_DOUBLE_BOTTOM_RIGHT`='╝', `LINE_DOUBLE_CROSS`='╬', `LINE_DOUBLE_HORIZONTAL`='═', `LINE_DOUBLE_HORIZONTAL_DOWN`='╦', `LINE_DOUBLE_HORIZONTAL_UP`='╩', `LINE_DOUBLE_TOP_LEFT`='╔', `LINE_DOUBLE_TOP_RIGHT`='╗', `LINE_DOUBLE_VERTICAL`='║', `LINE_DOUBLE_VERTICAL_LEFT`='╣', `LINE_DOUBLE_VERTICAL_RIGHT`='╠', `LINE_HEAVY_DOUBLE_DASHED`(LineSet), `LINE_HEAVY_DOUBLE_DASH_HORIZONTAL`='╍', `LINE_HEAVY_DOUBLE_DASH_VERTICAL`='╏', `LINE_HEAVY_QUADRUPLE_DASHED`(LineSet), `LINE_HEAVY_QUADRUPLE_DASH_HORIZONTAL`='┉', `LINE_HEAVY_QUADRUPLE_DASH_VERTICAL`='┋', `LINE_HEAVY_TRIPLE_DASHED`(LineSet), `LINE_HEAVY_TRIPLE_DASH_HORIZONTAL`='┅', `LINE_HEAVY_TRIPLE_DASH_VERTICAL`='┇', `LINE_HORIZONTAL`='─', `LINE_HORIZONTAL_DOWN`='┬', `LINE_HORIZONTAL_UP`='┴', `LINE_LIGHT_DOUBLE_DASHED`(LineSet), `LINE_LIGHT_DOUBLE_DASH_HORIZONTAL`='╌', `LINE_LIGHT_DOUBLE_DASH_VERTICAL`='╎', `LINE_LIGHT_QUADRUPLE_DASHED`(LineSet), `LINE_LIGHT_QUADRUPLE_DASH_HORIZONTAL`='┈', `LINE_LIGHT_QUADRUPLE_DASH_VERTICAL`='┊', `LINE_LIGHT_TRIPLE_DASHED`(LineSet), `LINE_LIGHT_TRIPLE_DASH_HORIZONTAL`='┄', `LINE_LIGHT_TRIPLE_DASH_VERTICAL`='┆', `LINE_NORMAL`(LineSet), `LINE_ROUNDED`(LineSet), `LINE_ROUNDED_BOTTOM_LEFT`='╰', `LINE_ROUNDED_BOTTOM_RIGHT`='╯', `LINE_ROUNDED_TOP_LEFT`='╭', `LINE_ROUNDED_TOP_RIGHT`='╮', `LINE_THICK`(LineSet), `LINE_THICK_BOTTOM_LEFT`='┗', `LINE_THICK_BOTTOM_RIGHT`='┛', `LINE_THICK_CROSS`='╋', `LINE_THICK_HORIZONTAL`='━', `LINE_THICK_HORIZONTAL_DOWN`='┳', `LINE_THICK_HORIZONTAL_UP`='┻', `LINE_THICK_TOP_LEFT`='┏', `LINE_THICK_TOP_RIGHT`='┓', `LINE_THICK_VERTICAL`='┃', `LINE_THICK_VERTICAL_LEFT`='┫', `LINE_THICK_VERTICAL_RIGHT`='┣', `LINE_TOP_LEFT`='┌', `LINE_TOP_RIGHT`='┐', `LINE_VERTICAL`='│', `LINE_VERTICAL_LEFT`='┤', `LINE_VERTICAL_RIGHT`='├'

**MATERIAL_** (21)

`MATERIAL_AMBER`(AccentedPalette), `MATERIAL_BLACK`(Color), `MATERIAL_BLUE`(AccentedPalette), `MATERIAL_BLUE_GRAY`(NonAccentedPalette), `MATERIAL_BROWN`(NonAccentedPalette), `MATERIAL_CYAN`(AccentedPalette), `MATERIAL_DEEP_ORANGE`(AccentedPalette), `MATERIAL_DEEP_PURPLE`(AccentedPalette), `MATERIAL_GRAY`(NonAccentedPalette), `MATERIAL_GREEN`(AccentedPalette), `MATERIAL_INDIGO`(AccentedPalette), `MATERIAL_LIGHT_BLUE`(AccentedPalette), `MATERIAL_LIGHT_GREEN`(AccentedPalette), `MATERIAL_LIME`(AccentedPalette), `MATERIAL_ORANGE`(AccentedPalette), `MATERIAL_PINK`(AccentedPalette), `MATERIAL_PURPLE`(AccentedPalette), `MATERIAL_RED`(AccentedPalette), `MATERIAL_TEAL`(AccentedPalette), `MATERIAL_WHITE`(Color), `MATERIAL_YELLOW`(AccentedPalette)

**PIXEL_** (3)

`PIXEL_OCTANTS`(list), `PIXEL_QUADRANTS`(list), `PIXEL_SEXTANTS`(list)

**SCROLLBAR_** (4)

`SCROLLBAR_DOUBLE_HORIZONTAL`(ScrollbarSet), `SCROLLBAR_DOUBLE_VERTICAL`(ScrollbarSet), `SCROLLBAR_HORIZONTAL`(ScrollbarSet), `SCROLLBAR_VERTICAL`(ScrollbarSet)

**SHADE_** (5)

`SHADE_DARK`='▓', `SHADE_EMPTY`=' ', `SHADE_FULL`='█', `SHADE_LIGHT`='░', `SHADE_MEDIUM`='▒'

**TAILWIND_** (24)

`TAILWIND_AMBER`(Palette), `TAILWIND_BLACK`(Color), `TAILWIND_BLUE`(Palette), `TAILWIND_CYAN`(Palette), `TAILWIND_EMERALD`(Palette), `TAILWIND_FUCHSIA`(Palette), `TAILWIND_GRAY`(Palette), `TAILWIND_GREEN`(Palette), `TAILWIND_INDIGO`(Palette), `TAILWIND_LIME`(Palette), `TAILWIND_NEUTRAL`(Palette), `TAILWIND_ORANGE`(Palette), `TAILWIND_PINK`(Palette), `TAILWIND_PURPLE`(Palette), `TAILWIND_RED`(Palette), `TAILWIND_ROSE`(Palette), `TAILWIND_SKY`(Palette), `TAILWIND_SLATE`(Palette), `TAILWIND_STONE`(Palette), `TAILWIND_TEAL`(Palette), `TAILWIND_VIOLET`(Palette), `TAILWIND_WHITE`(Color), `TAILWIND_YELLOW`(Palette), `TAILWIND_ZINC`(Palette)


---

## 12. Generated API index notes

* Auto-generated from pytatui 1.0.0 at build time (type stubs + runtime docstrings). Method lists are complete; for full parameter/return types rely on python/pytatui/_pytatui.pyi.
* @staticmethod constructors are called as Class.method(...); @property members are read-only attributes; plain methods take ().
* Classes with no listed methods are constructed via their static constructors or enum-like class attributes.
