# PyTatui — Missing Ratatui / Crossterm Bindings

Audit of **PyTatui** (`pytatui`) against the **latest upstream release** of Ratatui and its crossterm stack.

| | |
|---|---|
| Upstream release audited | **ratatui 0.30.2** (latest GitHub release / crates.io `max_version`) |
| Upstream date | 2026-06-19 |
| Dependency set | ratatui-core 0.1.2, ratatui-widgets 0.3.2, ratatui-crossterm 0.1.2, ratatui-macros 0.7.2, crossterm 0.29.0 |
| Our target compile config | `ratatui 0.30.2`, features `crossterm_0_29` + `widget-calendar`, default features off |
| Backend policy | **crossterm only** (cross-platform: Windows / Linux / macOS); termion, termwiz, termina intentionally dropped |
| Our binding surface | 62 Python classes, 316 methods/properties, prompt_text, prompt_password module functions + `app.py` helpers |
| Upstream facade paths audited | 786 documented public paths (across `ratatui` 0.30.2 + re-exports); 264 are duplicate aliases of the same item |
| Current coverage | 50 bound · 362 missing (179 constants) · 96 upstream-internal (doc-hidden plumbing) · 264 duplicate aliases · 14 dropped-backend paths |

> **Status (PyTatui 1.0.0): implemented.** Every bindable item in this audit is now exposed by the `pytatui` package — including the three upstream-feature-gated items, which were re-implemented in-crate without enabling optional upstream features: `Color.from_hsl` / `Color.from_hsluv` (HSL/HSLuv math validated against ratatui's palette-feature reference values), `Color.parse` / `Color.from_str` with a `ParseColorError` exception, and a synchronous `EventStream` adapter (async iteration remains available via `pytatui.app.AsyncTerminal`). Only Rust traits and iterator/borrow-handle internals listed in §7 remain intentionally unbound because they cannot be represented in Python.
>
> **No-misses guarantee.** Every public item of the audited upstream crates is accounted for exactly once in §10 (full appendix, one row per public path, status = bound / missing / internal / dropped). The item inventory was validated mechanically against the docs.rs "all items" pages of every crate at the exact versions above — **0 documented items unaccounted for** (the only exception: `TerminaBackend` and its conversions, which are one of the deliberately dropped backends). Methods, enum variants and bitflags were extracted from the same pinned sources.

## How to read this file

* **Missing binding** = a public upstream item with no Python equivalent in `python/pytatui` (neither class, function, constant nor method).
* **Bound** = Python equivalent exists; method/variant gaps are called out in §4.
* **Internal** = public-in-Rust but `#[doc(hidden)]` upstream plumbing (sys/parse/stream internals, re-export artifacts). Not needed for a user-level binding; listed in the appendix for completeness.
* **Dropped** = non-crossterm backends we intentionally do not support (§8).

## 1. Summary

### 1.1 Missing items by area

| Area | Missing types/fns | Missing constants | Missing traits |
|---|---|---|---|
| widgets | 21 | — | 7 |
| widgets/canvas | 9 | — | 1 |
| widgets/calendar | 1 | — | 1 |
| layout | 11 | — | — |
| text | 5 | — | 3 |
| style | 6 | 45 | 2 |
| buffer | 4 | — | 1 |
| symbols | 7 | 134 | — |
| backend | 7 | — | 3 |
| init | 8 | — | — |
| root | 3 | — | — |
| crossterm | 85 | — | 6 |
| macros | 8 | — | — |

Totals: **362 missing public paths** (§2–§6; of these 179 are constants, mostly `symbols` sets), plus **14 dropped-backend paths**, **96 upstream-internal paths** and **264 duplicate alias paths** (same item reachable at two documented paths) — all listed in the §10 appendix. The §2–§6 tables count each upstream item once; the appendix counts every documented path, so an item documented both at the crate root and in a module (e.g. `run` and `init::run`) appears twice there.

### 1.2 Audit validation (why this list can be trusted to be complete)

* **Latest upstream release pinned:** GitHub `releases/latest` = `ratatui-v0.30.2` (published 2026-06-19); crates.io `max_version` = `0.30.2`. Sub-crates from the same release: ratatui-core `0.1.2`, ratatui-widgets `0.3.2`, ratatui-crossterm `0.1.2`, ratatui-macros `0.7.2`, crossterm `0.29.0`.
* **Inventory source:** exact crates.io `.crate` sources — every `pub` item, inherent-impl method, associated const, enum variant and bitflag was extracted from the pinned sources; re-export chains were resolved recursively to get canonical public paths.
* **Mechanical cross-check:** per-crate item sets were compared against the docs.rs "all items" pages of every crate: **ratatui-core 0 missing, ratatui-widgets 0 missing, ratatui-crossterm 0 missing, ratatui-macros 0 missing, crossterm 0 missing**; the `ratatui` facade is fully covered apart from `TerminaBackend`/`FromTermina`/`IntoTermina` (dropped backend, §8).
* **Binding side:** read from `python/pytatui/_pytatui.pyi` + `python/pytatui/app.py` — 62 classes, 316 methods/properties, prompt helpers, `app.py` loop helpers. Of these 62 classes: 50 map to upstream types, 6 are exception classes, and 6 are PyTatui-only additions (`TextPrompt`, `PasswordPrompt`, `TextState`, `TextRenderStyle`, `PromptStatus`, `AsyncTerminal`) with no upstream counterpart.
* **Accounting:** the appendix (§10) reconciles all 786 facade paths; nothing is silently skipped.

### 1.3 The ten biggest functional holes

| Area | What's missing | Upstream |
|---|---|---|
| Mouse / paste / focus / resize events | Only `KeyEvent` is bound. No `Event` enum, `MouseEvent`, `KeyCode`, `MouseEventKind`, `EnableMouseCapture`, bracketed paste, focus change, or keyboard-enhancement support. | §5 · `crossterm::event` (22 items) |
| Terminal, cursor & style commands | No cursor movement/visibility, no title/alternate-screen/raw-mode/size commands, no line-wrap/scroll commands, no clipboard, no TTY helpers. `Terminal` exposes only `draw`, `poll_event`, `area`, `clear`, `hide_cursor`, `show_cursor`. | §5 · `crossterm::cursor` (17), `terminal` (19), `style` (17), `clipboard` (3), `tty` (1) |
| Widgets missing entirely | `Fill`, `RatatuiLogo`, `Wrap`, `Borders`, `Padding`, `Shadow`, `Dimmed`, `SparklineBar`, plus config enums `HighlightSpacing`, `RenderDirection`, `ScrollDirection`, `TitlePosition`; helper fn `dimmed()`; and the `BlockExt`/`CellEffect` trait families. | §2 · 21 items |
| Canvas drawing shapes | `Circle`, `Rectangle`, `Points`, `FilledLine`, `Label`, `Line`, `Context`, `Painter`; only imperative `draw_line/point/rect` exist today; `Shape` trait unmodeled. | §2.1 · 9 items |
| Layout helpers | `Flex` is passed as a string; missing `Margin`, `Offset`, `Position`, `Size`, `Spacing`, `Columns`, `Positions`, `Rows`, `HorizontalAlignment`, `VerticalAlignment`, and layout constructors `vertical`/`horizontal`/`split_with_spacers`. | §3.1 · 11 items + `Layout` methods in §4 |
| Text helpers | `Masked`, `StyledGrapheme`, `ToLine`/`ToSpan`/`ToText` traits; missing span/line/text helpers (`raw`, `patch_style`, `reset_style`, `*_aligned_line`) and text alignment enum. | §3.2 · 5 items + methods in §4 |
| Buffer & cell API | `Buffer` exposes 6 of 22 methods; `buffer::Cell`, `BufferDiff`, `CellDiffOption`, `CellWidth` unbound; no `set_line`/`set_style`/`resize`/`cell`/`pos_of`. | §3.4 · 4 items + `Buffer` methods in §4 |
| Symbols module (custom borders, gauges, sparklines) | None of `symbols` is bound: 134 constants across 11 modules (`border::PLAIN` … `shade::LIGHT`) and 7 `Set` structs/enums needed to customise borders, gauges, scrollbars, bars and block chars. | §3.5 · 7 types + 134 constants |
| Terminal / Frame / Backend | `Terminal` missing `new`, `with_options`, `try_draw`, `insert_before`, `resize`, `size`, cursor APIs; `Frame` missing generic `render_stateful_widget`, cursor placement, `size`; backend types (`TestBackend`, `CrosstermBackend`, `WindowSize`, `ClearType`) unbound. | §3.6 + `Terminal`/`Frame` rows in §4 |
| App bootstrap helpers | `init`, `init_with_options`, `restore`, `run`, `try_init*`, `try_restore`, `DefaultTerminal`, plus `TerminalOptions`/`Viewport`/`CompletedFrame` — needed for 1:1 ports of ratatui examples, incl. inline & fixed viewports. | §6 · `init` (8) + root (5 after de-dup) |
| Macros & feature flags | 9 macros (`line!`, `span!`, `text!`, `row!`, `constraint(s)!`, `vertical!`, `horizontal!`, `border!`) and Rust features we don't enable: `underline-color`, `macros`, `palette` (45 palette constants), `unstable` (WidgetRef/StatefulWidgetRef/FrameExt). | §6 + §9 |

## 2. Missing widget types (`ratatui::widgets`)

| Upstream item | Kind | Members |
|---|---|---|
| `ratatui::widgets::BlockExt` | trait | — |
| `ratatui::widgets::Borders` | struct | variants: `TOP`, `RIGHT`, `BOTTOM`, `LEFT`, `ALL` |
| `ratatui::widgets::CellEffect` | trait | — |
| `ratatui::widgets::dimmed` | fn | — |
| `ratatui::widgets::Dimmed` | struct | — |
| `ratatui::widgets::Fill` | struct | methods: `new`, `style`, `symbol` |
| `ratatui::widgets::FrameExt` | trait | — |
| `ratatui::widgets::HighlightSpacing` | enum | methods: `should_add`<br>variants: `Always`, `WhenSelected`, `Never` |
| `ratatui::widgets::Padding` | struct | methods: `new`, `zero`, `horizontal`, `vertical`, `uniform`, `proportional`, `symmetric`, `left`, `right`, `top`, `bottom`<br>fields: `left`, `right`, `top`, `bottom` |
| `ratatui::widgets::RatatuiLogo` | struct | methods: `new`, `size`, `tiny`, `small` |
| `ratatui::widgets::RenderDirection` | enum | variants: `LeftToRight`, `RightToLeft` |
| `ratatui::widgets::ScrollDirection` | enum | variants: `Forward`, `Backward` |
| `ratatui::widgets::Shadow` | struct | methods: `overlay`, `block`, `light_shade`, `medium_shade`, `dark_shade`, `symbol`, `custom`, `new`, `style`, `offset` |
| `ratatui::widgets::SparklineBar` | struct | methods: `style` |
| `ratatui::widgets::StatefulWidget` | trait | — |
| `ratatui::widgets::StatefulWidgetRef` | trait | — |
| `ratatui::widgets::TitlePosition` | enum | variants: `Top`, `Bottom` |
| `ratatui::widgets::Widget` | trait | — |
| `ratatui::widgets::WidgetRef` | trait | — |
| `ratatui::widgets::Wrap` | struct | fields: `trim` |
| `ratatui::border` | macro | — |

### 2.1 Missing canvas items (`ratatui::widgets::canvas`)

| Upstream item | Kind | Members |
|---|---|---|
| `ratatui::widgets::canvas::Circle` | struct | methods: `new`<br>fields: `x`, `y`, `radius`, `color` |
| `ratatui::widgets::canvas::Context` | struct | methods: `marker`, `draw`, `layer`, `print` |
| `ratatui::widgets::canvas::FilledLine` | struct | methods: `new`<br>fields: `x1`, `y1`, `x2`, `y2`, `fill_to_y`, `color` |
| `ratatui::widgets::canvas::Label` | struct | — |
| `ratatui::widgets::canvas::Line` | struct | methods: `new`<br>fields: `x1`, `y1`, `x2`, `y2`, `color` |
| `ratatui::widgets::canvas::Painter` | struct | methods: `get_point`, `paint` |
| `ratatui::widgets::canvas::Points` | struct | methods: `new`<br>fields: `coords`, `color` |
| `ratatui::widgets::canvas::Rectangle` | struct | methods: `new`<br>fields: `x`, `y`, `width`, `height`, `color` |
| `ratatui::widgets::canvas::Shape` | trait | — |

### 2.2 Missing calendar items

| Upstream item | Kind | Members |
|---|---|---|
| `ratatui::widgets::calendar::DateStyler` | trait | — |

Notes:
* `canvas::Line` collides with `text::Line`; expose as `CanvasLine` or `Canvas.line(...)`.
* `canvas::Circle`, `canvas::Rectangle`, `canvas::Points`, `canvas::FilledLine`, `canvas::Label` are shape primitives; the current `Canvas` only exposes imperative `draw_line/draw_point/draw_rect`.
* `logo::RatatuiLogo` is a renderable widget; `logo::Size` is its sizing enum (`widgets::RatatuiLogoSize` at facade level).
* `paragraph::Wrap` is currently approximated by `Paragraph.wrap(bool, trim=…)`; a real enum is needed for `Wrap { trim, trim_start }` semantics.
* `block::Padding`, `block::Shadow`, `block::CellEffect`, `block::Dimmed`, `block::TitlePosition` come with the `BlockExt`/soft-shadow API added in 0.30; `dimmed(...)` is a free function.
* `table::HighlightSpacing`, `scrollbar::ScrollDirection`, `sparkline::RenderDirection`, `sparkline::SparklineBar` are config enums/structs required to expose the corresponding widget options.

## 3. Missing core types (`ratatui-core`)

### 3.1 Layout

| Upstream item | Kind | Members |
|---|---|---|
| `ratatui::layout::Columns` | struct | methods: `new` |
| `ratatui::layout::Flex` | enum | variants: `Legacy`, `Start`, `End`, `Center`, `SpaceBetween`, `SpaceEvenly`, `SpaceAround` |
| `ratatui::layout::HorizontalAlignment` | enum | variants: `Left`, `Center`, `Right` |
| `ratatui::layout::Margin` | struct | methods: `new`<br>fields: `horizontal`, `vertical` |
| `ratatui::layout::Offset` | struct | methods: `new`<br>fields: `x`, `y` |
| `ratatui::layout::Position` | struct | methods: `new`, `offset`<br>fields: `x`, `y` |
| `ratatui::layout::Positions` | struct | methods: `new` |
| `ratatui::layout::Rows` | struct | methods: `new` |
| `ratatui::layout::Size` | struct | methods: `new`, `area`<br>fields: `width`, `height` |
| `ratatui::layout::Spacing` | enum | variants: `Space`, `Overlap` |
| `ratatui::layout::VerticalAlignment` | enum | variants: `Top`, `Center`, `Bottom` |

### 3.2 Text

| Upstream item | Kind | Members |
|---|---|---|
| `ratatui::text::Masked` | struct | methods: `new`, `mask_char`, `value` |
| `ratatui::text::StyledGrapheme` | struct | methods: `new`, `is_whitespace`<br>fields: `symbol`, `style` |
| `ratatui::text::ToLine` | trait | — |
| `ratatui::text::ToSpan` | trait | — |
| `ratatui::text::ToText` | trait | — |

### 3.3 Style

| Upstream item | Kind | Members |
|---|---|---|
| `ratatui::style::palette::material::AccentedPalette` | struct | fields: `c50`, `c100`, `c200`, `c300`, `c400`, `c500`, `c600`, `c700`, `c800`, `c900`, `a100`, `a200`, `a400`, `a700` |
| `ratatui::style::palette::material::NonAccentedPalette` | struct | fields: `c50`, `c100`, `c200`, `c300`, `c400`, `c500`, `c600`, `c700`, `c800`, `c900` |
| `ratatui::style::palette::tailwind::Palette` | struct | fields: `c50`, `c100`, `c200`, `c300`, `c400`, `c500`, `c600`, `c700`, `c800`, `c900`, `c950` |
| `ratatui::style::ParseColorError` | struct | — |
| `ratatui::style::Styled` | trait | — |
| `ratatui::style::Stylize` | trait | — |

### 3.4 Buffer

| Upstream item | Kind | Members |
|---|---|---|
| `ratatui::buffer::BufferDiff` | struct | methods: `new` |
| `ratatui::buffer::Cell` | struct | methods: `new`, `symbol`, `merge_symbol`, `set_symbol`, `append_symbol`, `set_char`, `set_fg`, `set_bg`, `set_style`, `style`, `set_skip`, `set_diff_option`, `reset`<br>fields: `fg`, `bg`, `underline_color`, `modifier`, `diff_option`, `skip` |
| `ratatui::buffer::CellDiffOption` | enum | variants: `None`, `Skip`, `AlwaysUpdate`, `ForcedWidth` |
| `ratatui::buffer::CellWidth` | trait | — |

### 3.5 Symbols

| Upstream item | Kind | Members |
|---|---|---|
| `ratatui::symbols::bar::Set` | struct | fields: `full`, `seven_eighths`, `three_quarters`, `five_eighths`, `half`, `three_eighths`, `one_quarter`, `one_eighth`, `empty` |
| `ratatui::symbols::block::Set` | struct | fields: `full`, `seven_eighths`, `three_quarters`, `five_eighths`, `half`, `three_eighths`, `one_quarter`, `one_eighth`, `empty` |
| `ratatui::symbols::border::Set` | struct | fields: `top_left`, `top_right`, `bottom_left`, `bottom_right`, `vertical_left`, `vertical_right`, `horizontal_top`, `horizontal_bottom` |
| `ratatui::symbols::line::Set` | struct | fields: `vertical`, `horizontal`, `top_right`, `top_left`, `bottom_right`, `bottom_left`, `vertical_left`, `vertical_right`, `horizontal_down`, `horizontal_up`, `cross` |
| `ratatui::symbols::marker::Marker` | enum | variants: `Dot`, `Block`, `Bar`, `Braille`, `HalfBlock`, `Quadrant`, `Sextant`, `Octant`, `Custom` |
| `ratatui::symbols::merge::MergeStrategy` | enum | methods: `merge`<br>variants: `Replace`, `Exact`, `Fuzzy` |
| `ratatui::symbols::scrollbar::Set` | struct | fields: `track`, `thumb`, `begin`, `end` |

#### Symbols constants (134 constants in 11 modules)

* `symbols::bar` (10): `FIVE_EIGHTHS`, `FULL`, `HALF`, `NINE_LEVELS`, `ONE_EIGHTH`, `ONE_QUARTER`, `SEVEN_EIGHTHS`, `THREE_EIGHTHS`, `THREE_LEVELS`, `THREE_QUARTERS`
* `symbols::block` (10): `FIVE_EIGHTHS`, `FULL`, `HALF`, `NINE_LEVELS`, `ONE_EIGHTH`, `ONE_QUARTER`, `SEVEN_EIGHTHS`, `THREE_EIGHTHS`, `THREE_LEVELS`, `THREE_QUARTERS`
* `symbols::border` (37): `DOUBLE`, `EMPTY`, `FULL`, `HEAVY_DOUBLE_DASHED`, `HEAVY_QUADRUPLE_DASHED`, `HEAVY_TRIPLE_DASHED`, `LIGHT_DOUBLE_DASHED`, `LIGHT_QUADRUPLE_DASHED`, `LIGHT_TRIPLE_DASHED`, `ONE_EIGHTH_BOTTOM_EIGHT`, `ONE_EIGHTH_LEFT_EIGHT`, `ONE_EIGHTH_RIGHT_EIGHT`, `ONE_EIGHTH_TALL`, `ONE_EIGHTH_TOP_EIGHT`, `ONE_EIGHTH_WIDE`, `PLAIN`, `PROPORTIONAL_TALL`, `PROPORTIONAL_WIDE`, `QUADRANT_BLOCK`, `QUADRANT_BOTTOM_HALF`, `QUADRANT_BOTTOM_LEFT`, `QUADRANT_BOTTOM_RIGHT`, `QUADRANT_INSIDE`, `QUADRANT_LEFT_HALF`, `QUADRANT_OUTSIDE`, `QUADRANT_RIGHT_HALF`, `QUADRANT_TOP_HALF`, `QUADRANT_TOP_LEFT`, `QUADRANT_TOP_LEFT_BOTTOM_LEFT_BOTTOM_RIGHT`, `QUADRANT_TOP_LEFT_BOTTOM_RIGHT`, `QUADRANT_TOP_LEFT_TOP_RIGHT_BOTTOM_LEFT`, `QUADRANT_TOP_LEFT_TOP_RIGHT_BOTTOM_RIGHT`, `QUADRANT_TOP_RIGHT`, `QUADRANT_TOP_RIGHT_BOTTOM_LEFT`, `QUADRANT_TOP_RIGHT_BOTTOM_LEFT_BOTTOM_RIGHT`, `ROUNDED`, `THICK`
* `symbols::braille` (1): `BRAILLE`
* `symbols` (1): `DOT`
* `symbols::half_block` (3): `FULL`, `LOWER`, `UPPER`
* `symbols::line` (59): `BOTTOM_LEFT`, `BOTTOM_RIGHT`, `CROSS`, `DOUBLE`, `DOUBLE_BOTTOM_LEFT`, `DOUBLE_BOTTOM_RIGHT`, `DOUBLE_CROSS`, `DOUBLE_HORIZONTAL`, `DOUBLE_HORIZONTAL_DOWN`, `DOUBLE_HORIZONTAL_UP`, `DOUBLE_TOP_LEFT`, `DOUBLE_TOP_RIGHT`, `DOUBLE_VERTICAL`, `DOUBLE_VERTICAL_LEFT`, `DOUBLE_VERTICAL_RIGHT`, `HEAVY_DOUBLE_DASH_HORIZONTAL`, `HEAVY_DOUBLE_DASH_VERTICAL`, `HEAVY_DOUBLE_DASHED`, `HEAVY_QUADRUPLE_DASH_HORIZONTAL`, `HEAVY_QUADRUPLE_DASH_VERTICAL`, `HEAVY_QUADRUPLE_DASHED`, `HEAVY_TRIPLE_DASH_HORIZONTAL`, `HEAVY_TRIPLE_DASH_VERTICAL`, `HEAVY_TRIPLE_DASHED`, `HORIZONTAL`, `HORIZONTAL_DOWN`, `HORIZONTAL_UP`, `LIGHT_DOUBLE_DASH_HORIZONTAL`, `LIGHT_DOUBLE_DASH_VERTICAL`, `LIGHT_DOUBLE_DASHED`, `LIGHT_QUADRUPLE_DASH_HORIZONTAL`, `LIGHT_QUADRUPLE_DASH_VERTICAL`, `LIGHT_QUADRUPLE_DASHED`, `LIGHT_TRIPLE_DASH_HORIZONTAL`, `LIGHT_TRIPLE_DASH_VERTICAL`, `LIGHT_TRIPLE_DASHED`, `NORMAL`, `ROUNDED`, `ROUNDED_BOTTOM_LEFT`, `ROUNDED_BOTTOM_RIGHT`, `ROUNDED_TOP_LEFT`, `ROUNDED_TOP_RIGHT`, `THICK`, `THICK_BOTTOM_LEFT`, `THICK_BOTTOM_RIGHT`, `THICK_CROSS`, `THICK_HORIZONTAL`, `THICK_HORIZONTAL_DOWN`, `THICK_HORIZONTAL_UP`, `THICK_TOP_LEFT`, `THICK_TOP_RIGHT`, `THICK_VERTICAL`, `THICK_VERTICAL_LEFT`, `THICK_VERTICAL_RIGHT`, `TOP_LEFT`, `TOP_RIGHT`, `VERTICAL`, `VERTICAL_LEFT`, `VERTICAL_RIGHT`
* `symbols::marker` (1): `DOT`
* `symbols::pixel` (3): `OCTANTS`, `QUADRANTS`, `SEXTANTS`
* `symbols::scrollbar` (4): `DOUBLE_HORIZONTAL`, `DOUBLE_VERTICAL`, `HORIZONTAL`, `VERTICAL`
* `symbols::shade` (5): `DARK`, `EMPTY`, `FULL`, `LIGHT`, `MEDIUM`

### 3.6 Backend & terminal-support types

| Upstream item | Kind | Members |
|---|---|---|
| `ratatui::CompletedFrame` | struct | fields: `buffer`, `area`, `count` |
| `ratatui::TerminalOptions` | struct | fields: `viewport` |
| `ratatui::Viewport` | enum | variants: `Fullscreen`, `Inline`, `Fixed` |
| `ratatui::backend::Backend` | trait | — |
| `ratatui::backend::ClearType` | enum | variants: `All`, `AfterCursor`, `BeforeCursor`, `CurrentLine`, `UntilNewLine` |
| `ratatui::backend::CrosstermBackend` | struct | methods: `new`, `writer`, `writer_mut` |
| `ratatui::backend::FromCrossterm` | trait | — |
| `ratatui::backend::IntoCrossterm` | trait | — |
| `ratatui::backend::TestBackend` | struct | methods: `new`, `with_lines`, `buffer`, `cursor_visible`, `cursor_position`, `scrollback`, `resize`, `assert_buffer`, `assert_scrollback`, `assert_scrollback_empty`, `assert_buffer_lines`, `assert_scrollback_lines`, `assert_cursor_position` |
| `ratatui::backend::WindowSize` | struct | fields: `columns_rows`, `pixels` |

Notes:
* `TestBackend` is the single highest-value addition here: it enables headless rendering assertions from Python tests (no TTY required).
* `WindowSize` / `ClearType` are small enums/structs that should accompany a `Backend`-ish abstraction.
* `TerminalOptions` + `Viewport` are needed to expose inline/fixed viewports beyond the current `inline_height` shortcut; `CompletedFrame` is what `try_draw` returns (may stay Python-transparent).
* `backend::Backend` trait cannot be ported 1:1 to Python; model it as a documented duck-typed protocol (`draw`, `hide_cursor`, `show_cursor`, `size`, `clear`, …) or simply keep crossterm-only and expose `TestBackend` for tests.
* `Terminal` and `Frame` themselves are bound, but incompletely — see §4.

## 4. Missing methods / variants on already-bound types

Types with a Python binding whose upstream API surface is incomplete (37 of 50 bound types):

| Upstream | Python class | Missing (bindable) | Rust-only / design-blocked | Missing enum variants |
|---|---|---|---|---|
| `buffer::Buffer` | `Buffer` | `empty`, `filled`, `with_lines`, `content`, `get`, `get_mut`, `cell`, `cell_mut`, `index_of`, `pos_of`, `set_stringn`, `set_line`, `set_style`, `resize` | `diff`, `diff_iter` | — |
| `crossterm::event::KeyEvent` | `KeyEvent` | `new_with_kind`, `new_with_kind_and_state`, `is_press`, `is_release`, `is_repeat` | — | — |
| `Frame` | `Frame` | `size`, `set_cursor_position`, `set_cursor`, `count` | `render_stateful_widget`, `buffer_mut` | — |
| `layout::Constraint` | `Constraint` | `apply`, `from_lengths`, `from_ratios`, `from_percentages`, `from_maxes`, `from_mins`, `from_fills` | — | — |
| `layout::Direction` | `Direction` | `perpendicular` | — | — |
| `layout::Layout` | `Layout` | `vertical`, `horizontal`, `horizontal_margin`, `vertical_margin`, `flex`, `split_with_spacers` | `init_cache` | — |
| `layout::Rect` | `Rect` | `outer`, `offset`, `resize`, `intersects`, `clamp`, `rows`, `columns`, `positions`, `as_position`, `as_size`, `centered_horizontally`, `centered_vertically`, `centered`, `layout_vec`, `indent_x` | — | — |
| `style::Color` | `Color` | `from_u32`, `from_hsl`, `from_hsluv` | `stylize_debug` | — |
| `style::Style` | `Style` | `reset`, `underline_color`, `has_modifier` | `fmt_stylize` | — |
| `symbols::Marker` | `Marker` | — | — | `Custom` |
| `text::Line` | `Line` | `raw`, `style`, `alignment`, `patch_style`, `reset_style` | `styled_graphemes`, `iter`, `iter_mut`, `render_with_alignment` | — |
| `text::Span` | `Span` | `raw`, `patch_style`, `reset_style`, `into_left_aligned_line`, `to_left_aligned_line`, `into_centered_line`, `to_centered_line`, `into_right_aligned_line`, `to_right_aligned_line` | `styled_graphemes` | — |
| `text::Text` | `Text` | `raw`, `style`, `patch_style`, `reset_style`, `alignment`, `left_aligned`, `push_span` | `iter`, `iter_mut` | — |
| `widgets::Bar` | `Bar` | `with_label`, `value`, `label`, `render_value_with_different_styles`, `render_value`, `render_label` | — | — |
| `widgets::BarChart` | `BarChart` | `vertical`, `horizontal`, `grouped`, `bar_set`, `direction` | — | — |
| `widgets::BarGroup` | `BarGroup` | `with_label`, `label`, `bars`, `max`, `render_label` | — | — |
| `widgets::Block` | `Block` | `title_top`, `title_position`, `border_set`, `merge_borders`, `shadow`, `horizontal_space`, `vertical_space` | — | — |
| `widgets::BorderType` | `BorderType` | `border_symbols`, `to_border_set` | — | — |
| `widgets::calendar::CalendarEventStore` | `CalendarEventStore` | `today` | — | — |
| `widgets::calendar::Monthly` | `Monthly` | `width`, `height` | — | — |
| `widgets::canvas::Canvas` | `Canvas` | `block`, `background_color`, `marker` | `paint` | — |
| `widgets::Cell` | `Cell` | `content`, `column_span`, `render` | — | — |
| `widgets::Dataset` | `Dataset` | `fill_to_y` | — | — |
| `widgets::GraphType` | `GraphType` | — | — | `Area` |
| `widgets::LineGauge` | `LineGauge` | `filled_symbol`, `unfilled_symbol`, `filled_style`, `unfilled_style` | — | — |
| `widgets::List` | `List` | `items`, `highlight_spacing`, `scroll_padding`, `len`, `is_empty` | — | — |
| `widgets::ListItem` | `ListItem` | `height`, `width` | — | — |
| `widgets::ListState` | `ListState` | `with_offset`, `with_selected`, `offset_mut`, `selected_mut`, `scroll_down_by`, `scroll_up_by` | — | — |
| `widgets::Paragraph` | `Paragraph` | `line_count`, `line_width` | — | — |
| `widgets::Row` | `Row` | `cells`, `top_margin`, `bottom_margin`, `height_with_margin` | — | — |
| `widgets::Scrollbar` | `Scrollbar` | `orientation_and_symbol`, `thumb_symbol`, `track_symbol`, `begin_symbol`, `end_symbol`, `symbols`, `style` | — | — |
| `widgets::ScrollbarOrientation` | `ScrollbarOrientation` | `is_vertical`, `is_horizontal` | — | — |
| `widgets::ScrollbarState` | `ScrollbarState` | `viewport_content_length`, `prev`, `next`, `scroll`, `get_position` | — | — |
| `widgets::Sparkline` | `Sparkline` | `absent_value_style`, `absent_value_symbol`, `bar_set`, `direction` | — | — |
| `widgets::Table` | `Table` | `rows`, `widths`, `row_highlight_style`, `column_highlight_style`, `cell_highlight_style`, `highlight_spacing`, `flex` | — | — |
| `widgets::TableState` | `TableState` | `with_offset`, `with_selected`, `with_selected_column`, `with_selected_cell`, `offset_mut`, `selected_column`, `selected_cell`, `selected_mut`, `selected_column_mut`, `select_column`, `select_cell`, `select_next_column`, `select_previous_column`, `select_first_column`, `select_last_column`, `scroll_down_by`, `scroll_up_by`, `scroll_right_by`, `scroll_left_by` | — | — |
| `widgets::Tabs` | `Tabs` | `titles`, `padding_left`, `padding_right` | — | — |

Legend: **Missing (bindable)** = plain Rust methods that map directly to Python methods. **Rust-only / design-blocked** = iterator, borrow-handle or internal-rendering methods that should not / cannot be bound directly (see §7). Enum-variant gaps are the extra priority.

### 4.1 Enum / variant gaps in detail

| Upstream enum | Python class | Missing variants |
|---|---|---|
| `symbols::Marker` | `Marker` | `Custom` |
| `widgets::GraphType` | `GraphType` | `Area` |

## 5. Missing crossterm surface (`crossterm 0.29.0`, the backend we standardize on)

This is the core of the "full cross-platform binding via crossterm" goal: events, terminal/cursor commands, style commands, clipboard and TTY introspection.

### 5.1 `crossterm::clipboard` (3 items)

| Upstream item | Kind | Members |
|---|---|---|
| `ratatui::crossterm::clipboard::ClipboardSelection` | struct | — |
| `ratatui::crossterm::clipboard::ClipboardType` | enum | variants: `Clipboard`, `Primary`, `Other` |
| `ratatui::crossterm::clipboard::CopyToClipboard` | struct | fields: `content`, `destination` |

### 5.2 `crossterm::cursor` (17 items)

| Upstream item | Kind | Members |
|---|---|---|
| `ratatui::crossterm::cursor::DisableBlinking` | struct | — |
| `ratatui::crossterm::cursor::EnableBlinking` | struct | — |
| `ratatui::crossterm::cursor::Hide` | struct | — |
| `ratatui::crossterm::cursor::MoveDown` | struct | — |
| `ratatui::crossterm::cursor::MoveLeft` | struct | — |
| `ratatui::crossterm::cursor::MoveRight` | struct | — |
| `ratatui::crossterm::cursor::MoveTo` | struct | — |
| `ratatui::crossterm::cursor::MoveToColumn` | struct | — |
| `ratatui::crossterm::cursor::MoveToNextLine` | struct | — |
| `ratatui::crossterm::cursor::MoveToPreviousLine` | struct | — |
| `ratatui::crossterm::cursor::MoveToRow` | struct | — |
| `ratatui::crossterm::cursor::MoveUp` | struct | — |
| `ratatui::crossterm::cursor::position` | fn | — |
| `ratatui::crossterm::cursor::RestorePosition` | struct | — |
| `ratatui::crossterm::cursor::SavePosition` | struct | — |
| `ratatui::crossterm::cursor::SetCursorStyle` | enum | variants: `DefaultUserShape`, `BlinkingBlock`, `SteadyBlock`, `BlinkingUnderScore`, `SteadyUnderScore`, `BlinkingBar`, `SteadyBar` |
| `ratatui::crossterm::cursor::Show` | struct | — |

### 5.3 `crossterm::event` (22 items)

| Upstream item | Kind | Members |
|---|---|---|
| `ratatui::crossterm::event::DisableBracketedPaste` | struct | — |
| `ratatui::crossterm::event::DisableFocusChange` | struct | — |
| `ratatui::crossterm::event::DisableMouseCapture` | struct | — |
| `ratatui::crossterm::event::EnableBracketedPaste` | struct | — |
| `ratatui::crossterm::event::EnableFocusChange` | struct | — |
| `ratatui::crossterm::event::EnableMouseCapture` | struct | — |
| `ratatui::crossterm::event::Event` | enum | methods: `is_key_press`, `is_key_release`, `is_key_repeat`, `as_key_event`, `as_key_press_event`, `as_key_release_event`, `as_key_repeat_event`, `as_mouse_event`, `as_paste_event`, `as_resize_event`<br>variants: `FocusGained`, `FocusLost`, `Key`, `Mouse`, `Paste`, `Resize` |
| `ratatui::crossterm::event::EventStream` | struct | methods: `new` |
| `ratatui::crossterm::event::KeyboardEnhancementFlags` | struct | variants: `DISAMBIGUATE_ESCAPE_CODES`, `REPORT_EVENT_TYPES`, `REPORT_ALTERNATE_KEYS`, `REPORT_ALL_KEYS_AS_ESCAPE_CODES` |
| `ratatui::crossterm::event::KeyCode` | enum | methods: `is_function_key`, `is_char`, `as_char`, `is_media_key`, `is_modifier`<br>variants: `Backspace`, `Enter`, `Left`, `Right`, `Up`, `Down`, `Home`, `End`, `PageUp`, `PageDown`, `Tab`, `BackTab`, `Delete`, `Insert`, `F`, `Char`, `Null`, `Esc`, `CapsLock`, `ScrollLock`, `NumLock`, `PrintScreen`, `Pause`, `Menu`, `KeypadBegin`, `Media`, `Modifier` |
| `ratatui::crossterm::event::KeyEventKind` | enum | variants: `Press`, `Repeat`, `Release` |
| `ratatui::crossterm::event::KeyEventState` | struct | variants: `KEYPAD`, `CAPS_LOCK`, `NUM_LOCK`, `NONE` |
| `ratatui::crossterm::event::KeyModifiers` | struct | variants: `SHIFT`, `CONTROL`, `ALT`, `SUPER`, `HYPER`, `META`, `NONE` |
| `ratatui::crossterm::event::MediaKeyCode` | enum | variants: `Play`, `Pause`, `PlayPause`, `Reverse`, `Stop`, `FastForward`, `Rewind`, `TrackNext`, `TrackPrevious`, `Record`, `LowerVolume`, `RaiseVolume`, `MuteVolume` |
| `ratatui::crossterm::event::ModifierKeyCode` | enum | variants: `LeftShift`, `LeftControl`, `LeftAlt`, `LeftSuper`, `LeftHyper`, `LeftMeta`, `RightShift`, `RightControl`, `RightAlt`, `RightSuper`, `RightHyper`, `RightMeta`, `IsoLevel3Shift`, `IsoLevel5Shift` |
| `ratatui::crossterm::event::MouseButton` | enum | variants: `Left`, `Right`, `Middle` |
| `ratatui::crossterm::event::MouseEvent` | struct | fields: `kind`, `column`, `row`, `modifiers` |
| `ratatui::crossterm::event::MouseEventKind` | enum | variants: `Down`, `Up`, `Drag`, `Moved`, `ScrollDown`, `ScrollUp`, `ScrollLeft`, `ScrollRight` |
| `ratatui::crossterm::event::poll` | fn | — |
| `ratatui::crossterm::event::PopKeyboardEnhancementFlags` | struct | — |
| `ratatui::crossterm::event::PushKeyboardEnhancementFlags` | struct | — |
| `ratatui::crossterm::event::read` | fn | — |

### 5.4 `crossterm::root` (6 items)

| Upstream item | Kind | Members |
|---|---|---|
| `ratatui::crossterm::Command` | trait | — |
| `ratatui::crossterm::ExecutableCommand` | trait | — |
| `ratatui::crossterm::execute` | macro | — |
| `ratatui::crossterm::queue` | macro | — |
| `ratatui::crossterm::QueueableCommand` | trait | — |
| `ratatui::crossterm::SynchronizedUpdate` | trait | — |

### 5.5 `crossterm::style` (17 items)

| Upstream item | Kind | Members |
|---|---|---|
| `ratatui::crossterm::style::Attributes` | struct | methods: `none`, `with`, `without`, `set`, `unset`, `toggle`, `has`, `extend`, `is_empty` |
| `ratatui::crossterm::style::available_color_count` | fn | — |
| `ratatui::crossterm::style::ContentStyle` | struct | methods: `apply`, `new`<br>fields: `foreground_color`, `background_color`, `underline_color`, `attributes` |
| `ratatui::crossterm::style::force_color_output` | fn | — |
| `ratatui::crossterm::style::Print` | struct | — |
| `ratatui::crossterm::style::PrintStyledContent` | struct | — |
| `ratatui::crossterm::style::ResetColor` | struct | — |
| `ratatui::crossterm::style::SetAttribute` | struct | — |
| `ratatui::crossterm::style::SetAttributes` | struct | — |
| `ratatui::crossterm::style::SetBackgroundColor` | struct | — |
| `ratatui::crossterm::style::SetColors` | struct | — |
| `ratatui::crossterm::style::SetForegroundColor` | struct | — |
| `ratatui::crossterm::style::SetStyle` | struct | — |
| `ratatui::crossterm::style::SetUnderlineColor` | struct | — |
| `ratatui::crossterm::style::style` | fn | — |
| `ratatui::crossterm::style::StyledContent` | struct | methods: `new`, `content`, `style`, `style_mut` |
| `ratatui::crossterm::style::Stylize` | trait | — |

### 5.6 `crossterm::terminal` (19 items)

| Upstream item | Kind | Members |
|---|---|---|
| `ratatui::crossterm::terminal::BeginSynchronizedUpdate` | struct | — |
| `ratatui::crossterm::terminal::Clear` | struct | — |
| `ratatui::crossterm::terminal::ClearType` | enum | variants: `All`, `Purge`, `FromCursorDown`, `FromCursorUp`, `CurrentLine`, `UntilNewLine` |
| `ratatui::crossterm::terminal::disable_raw_mode` | fn | — |
| `ratatui::crossterm::terminal::DisableLineWrap` | struct | — |
| `ratatui::crossterm::terminal::enable_raw_mode` | fn | — |
| `ratatui::crossterm::terminal::EnableLineWrap` | struct | — |
| `ratatui::crossterm::terminal::EndSynchronizedUpdate` | struct | — |
| `ratatui::crossterm::terminal::EnterAlternateScreen` | struct | — |
| `ratatui::crossterm::terminal::is_raw_mode_enabled` | fn | — |
| `ratatui::crossterm::terminal::LeaveAlternateScreen` | struct | — |
| `ratatui::crossterm::terminal::ScrollDown` | struct | — |
| `ratatui::crossterm::terminal::ScrollUp` | struct | — |
| `ratatui::crossterm::terminal::SetSize` | struct | — |
| `ratatui::crossterm::terminal::SetTitle` | struct | — |
| `ratatui::crossterm::terminal::size` | fn | — |
| `ratatui::crossterm::terminal::supports_keyboard_enhancement` | fn | — |
| `ratatui::crossterm::terminal::window_size` | fn | — |
| `ratatui::crossterm::terminal::WindowSize` | struct | fields: `rows`, `columns`, `width`, `height` |

### 5.7 `crossterm::tty` (1 items)

| Upstream item | Kind | Members |
|---|---|---|
| `ratatui::crossterm::tty::IsTty` | trait | — |

Priority order for a crossterm-complete binding:
1. **Event model**: `Event` enum + `KeyCode`/`KeyModifiers`/`KeyEventKind`/`KeyEventState`/`MediaKeyCode`/`ModifierKeyCode`; `MouseEvent`/`MouseButton`/`MouseEventKind`; focus gain/loss, paste, resize.
2. **Event loop**: `poll(timeout)`, `read()` (currently only `Terminal.poll_event` returning key-only).
3. **Input modes**: `EnableMouseCapture`/`DisableMouseCapture`, bracketed paste, focus change, `PushKeyboardEnhancementFlags` (kitty protocol) + `KeyboardEnhancementFlags`.
4. **Terminal commands**: window size/`SetSize`, title, alternates screen, raw mode, clearing/scrolling, line wrap.
5. **Cursor commands**: `MoveTo`/`MoveUp`/…, `Show`/`Hide`, blinking, `SetCursorStyle`, save/restore, `position()`.
6. **Clipboard / TTY**: `CopyToClipboard`, `ClipboardSelection`, `tty` helpers, `supports_ansi`.
7. **Async**: `EventStream` behind crossterm's `event-stream` feature — natural pairing with our existing `AsyncTerminal`.

## 6. Missing app-bootstrap helpers & macros

| Upstream item | Kind | Members |
|---|---|---|
| `ratatui::init::DefaultTerminal` | type | — |
| `ratatui::init::init` | fn | — |
| `ratatui::init::init_with_options` | fn | — |
| `ratatui::init::restore` | fn | — |
| `ratatui::init::run` | fn | — |
| `ratatui::init::try_init` | fn | — |
| `ratatui::init::try_init_with_options` | fn | — |
| `ratatui::init::try_restore` | fn | — |
| `ratatui::macros::constraint` | macro | — |
| `ratatui::macros::constraints` | macro | — |
| `ratatui::macros::horizontal` | macro | — |
| `ratatui::macros::line` | macro | — |
| `ratatui::macros::row` | macro | — |
| `ratatui::macros::span` | macro | — |
| `ratatui::macros::text` | macro | — |
| `ratatui::macros::vertical` | macro | — |

* `run`, `init`, `restore`, `try_init`, `try_restore`, `init_with_options`, `try_init_with_options` + `DefaultTerminal`: usable today only through our own `Terminal` context manager / `run_app` / `run_app_async`. Expose the raw equivalents so ported examples work verbatim.
* Macros: Python constructors (`Line.from_string`, `Text.from_string`, `Span(...)`) cover the data shapes, but styled-span shorthand (`line!["a".red(), "b"]`) has no equivalent. Consider `Span.style()`-first helpers or a `styled(...)` builder.
* `border!` macro → expose `BorderSet` constants via `symbols::border::*` (§3.5).

## 7. Upstream traits and Rust-only APIs (cannot be bound 1:1)

**Unbound traits** (18): `widgets::BlockExt`, `widgets::CellEffect`, `widgets::FrameExt`, `widgets::StatefulWidget`, `widgets::StatefulWidgetRef`, `widgets::Widget`, `widgets::WidgetRef`, `widgets::canvas::Shape`, `widgets::calendar::DateStyler`, `text::ToLine`, `text::ToSpan`, `text::ToText`, `style::Styled`, `style::Stylize`, `buffer::CellWidth`, `backend::Backend`, `backend::FromCrossterm`, `backend::IntoCrossterm`

Modeling guidance:
* `Widget` / `StatefulWidget` / `WidgetRef` / `StatefulWidgetRef`: already modeled dynamically via `Frame.render_widget` duck typing — no Python traits needed, but document the protocol and add `render_stateful_widget` generically.
* `Backend`: replace with a Python protocol + `TestBackend` implementation for headless tests.
* `Stylize` / `Styled`: fluent style helpers — decide between `Style`-first API (current) and widget-level `.fg()/.bold()` shortcuts; document the choice.
* `BlockExt`, `CellEffect`, `DateStyler`, `CellWidth`, `Widget`-family, `FromCrossterm`/`IntoCrossterm`: only needed if we expose those capability sets; otherwise list as intentionally unbound.

**Rust-only / design-blocked** patterns kept out of the binding (appear in §4 tables): iterators (`iter`, `iter_mut`, `styled_graphemes`, `diff`), borrow-handle APIs (`buffer_mut`, `get_frame`), internal layout/render helpers (`init_cache`, `fmt_stylize`, `stylize_debug`, `render_with_alignment`, `paint`) and `Frame::render_stateful_widget` (already covered by the typed `render_stateful_*` helpers). Some public upstream methods are render-internals by convention; where that is the case they are listed as bindable but should be treated as low priority.

## 8. Deliberately dropped backends (crossterm-only policy)

| Backend (dropped) | Upstream crate | Why |
|---|---|---|
| `TermionBackend` | ratatui-termion 0.1.2 | Unix-only terminal backend; crossterm covers all target platforms |
| `TermwizBackend` | ratatui-termwiz 0.1.2 | Alternative backend; requires termwiz/host abstraction |
| `TerminaBackend` | ratatui-termina 0.1.0 | Alternative backend; not part of the crossterm stack |

Also dropped: `FromTermion`/`IntoTermion`, `FromTermwiz`/`IntoTermwiz`, `FromTermina`/`IntoTermina` conversions and the `termion`/`termwiz`/`termina` facade feature flags. Keep them out of `Cargo.toml` (already the case: our dependency enables only `crossterm_0_29` + `widget-calendar`).

## 9. Feature-flag gaps (Cargo configuration)

| Feature | Facade feature | What it unlocks | Status |
|---|---|---|---|
| underline-color | `underline-color` | `Style::underline_color`, underline color on crossterm backend | **off** — needed for full style parity |
| macros | `macros` | `line!`, `span!`, `text!`, `row!`, `constraint(s)!`, `vertical!`, `horizontal!` re-exports | **off** — see §6 |
| layout-cache | `layout-cache` | cached `Layout::split` (perf only, no API) | off — optional |
| palette | `palette` | `style::palette` modules + `Style::from(palette::...)` | off — 45 constants in §3.3 |
| serde | `serde` | Serialize/deserialize states; not needed for Python | off — N/A |
| unstable-widget-ref | `unstable` | `WidgetRef`/`StatefulWidgetRef`/`FrameExt` (currently exposed upstream) | off — optional |
| scrolling-regions | `scrolling-regions` | `ScrollUpInRegion`/`ScrollDownInRegion` commands | off — optional (crossterm backend only) |

Our `Cargo.toml` today: `ratatui = { version = "0.30.2", default-features = false, features = ["crossterm_0_29", "widget-calendar"] }` and `crossterm = "0.29"`. Thus: no underline color, no macro re-exports, no palette conversions. To reach full crossterm coverage add `underline-color` and (optionally) `macros`, `palette`, `unstable`; do **not** add `termion`/`termwiz`/`termina`.

## 10. Full appendix — every audited upstream public path

Status legend: **bound** (Python equivalent exists), **missing** (enumerated in §2–§6), **internal** (upstream `#[doc(hidden)]` plumbing / sys internals — not required), **duplicate-alias** (second documented path for the same item: `prelude` re-exports and the `macros` module re-export noise), **dropped** (non-crossterm backend).

### 10.1 bound (50)

| Public path | Kind |
|---|---|
| `buffer::Buffer` | struct |
| `crossterm::event::KeyEvent` | struct |
| `Frame` | struct |
| `layout::Alignment` | type |
| `layout::Constraint` | enum |
| `layout::Direction` | enum |
| `layout::Layout` | struct |
| `layout::Rect` | struct |
| `style::Color` | enum |
| `style::Modifier` | struct |
| `style::Style` | struct |
| `symbols::Marker` | enum |
| `Terminal` | struct |
| `text::Line` | struct |
| `text::Span` | struct |
| `text::Text` | struct |
| `widgets::Axis` | struct |
| `widgets::Bar` | struct |
| `widgets::BarChart` | struct |
| `widgets::BarGroup` | struct |
| `widgets::Block` | struct |
| `widgets::BorderType` | enum |
| `widgets::calendar::CalendarEventStore` | struct |
| `widgets::calendar::Monthly` | struct |
| `widgets::canvas::Canvas` | struct |
| `widgets::canvas::Map` | struct |
| `widgets::canvas::MapResolution` | enum |
| `widgets::Cell` | struct |
| `widgets::Chart` | struct |
| `widgets::Clear` | struct |
| `widgets::Dataset` | struct |
| `widgets::Gauge` | struct |
| `widgets::GraphType` | enum |
| `widgets::LegendPosition` | enum |
| `widgets::LineGauge` | struct |
| `widgets::List` | struct |
| `widgets::ListDirection` | enum |
| `widgets::ListItem` | struct |
| `widgets::ListState` | struct |
| `widgets::MascotEyeColor` | enum |
| `widgets::Paragraph` | struct |
| `widgets::RatatuiMascot` | struct |
| `widgets::Row` | struct |
| `widgets::Scrollbar` | struct |
| `widgets::ScrollbarOrientation` | enum |
| `widgets::ScrollbarState` | struct |
| `widgets::Sparkline` | struct |
| `widgets::Table` | struct |
| `widgets::TableState` | struct |
| `widgets::Tabs` | struct |

### 10.2 missing (362)

| Public path | Kind |
|---|---|
| `backend::Backend` | trait |
| `backend::ClearType` | enum |
| `backend::CrosstermBackend` | struct |
| `backend::FromCrossterm` | trait |
| `backend::IntoCrossterm` | trait |
| `backend::TestBackend` | struct |
| `backend::WindowSize` | struct |
| `border` | macro |
| `buffer::BufferDiff` | struct |
| `buffer::Cell` | struct |
| `buffer::CellDiffOption` | enum |
| `buffer::CellWidth` | trait |
| `CompletedFrame` | struct |
| `crossterm::clipboard::ClipboardSelection` | struct |
| `crossterm::clipboard::ClipboardType` | enum |
| `crossterm::clipboard::CopyToClipboard` | struct |
| `crossterm::Command` | trait |
| `crossterm::cursor::DisableBlinking` | struct |
| `crossterm::cursor::EnableBlinking` | struct |
| `crossterm::cursor::Hide` | struct |
| `crossterm::cursor::MoveDown` | struct |
| `crossterm::cursor::MoveLeft` | struct |
| `crossterm::cursor::MoveRight` | struct |
| `crossterm::cursor::MoveTo` | struct |
| `crossterm::cursor::MoveToColumn` | struct |
| `crossterm::cursor::MoveToNextLine` | struct |
| `crossterm::cursor::MoveToPreviousLine` | struct |
| `crossterm::cursor::MoveToRow` | struct |
| `crossterm::cursor::MoveUp` | struct |
| `crossterm::cursor::position` | fn |
| `crossterm::cursor::RestorePosition` | struct |
| `crossterm::cursor::SavePosition` | struct |
| `crossterm::cursor::SetCursorStyle` | enum |
| `crossterm::cursor::Show` | struct |
| `crossterm::event::DisableBracketedPaste` | struct |
| `crossterm::event::DisableFocusChange` | struct |
| `crossterm::event::DisableMouseCapture` | struct |
| `crossterm::event::EnableBracketedPaste` | struct |
| `crossterm::event::EnableFocusChange` | struct |
| `crossterm::event::EnableMouseCapture` | struct |
| `crossterm::event::Event` | enum |
| `crossterm::event::EventStream` | struct |
| `crossterm::event::KeyboardEnhancementFlags` | struct |
| `crossterm::event::KeyCode` | enum |
| `crossterm::event::KeyEventKind` | enum |
| `crossterm::event::KeyEventState` | struct |
| `crossterm::event::KeyModifiers` | struct |
| `crossterm::event::MediaKeyCode` | enum |
| `crossterm::event::ModifierKeyCode` | enum |
| `crossterm::event::MouseButton` | enum |
| `crossterm::event::MouseEvent` | struct |
| `crossterm::event::MouseEventKind` | enum |
| `crossterm::event::poll` | fn |
| `crossterm::event::PopKeyboardEnhancementFlags` | struct |
| `crossterm::event::PushKeyboardEnhancementFlags` | struct |
| `crossterm::event::read` | fn |
| `crossterm::ExecutableCommand` | trait |
| `crossterm::execute` | macro |
| `crossterm::queue` | macro |
| `crossterm::QueueableCommand` | trait |
| `crossterm::style::Attributes` | struct |
| `crossterm::style::available_color_count` | fn |
| `crossterm::style::ContentStyle` | struct |
| `crossterm::style::force_color_output` | fn |
| `crossterm::style::Print` | struct |
| `crossterm::style::PrintStyledContent` | struct |
| `crossterm::style::ResetColor` | struct |
| `crossterm::style::SetAttribute` | struct |
| `crossterm::style::SetAttributes` | struct |
| `crossterm::style::SetBackgroundColor` | struct |
| `crossterm::style::SetColors` | struct |
| `crossterm::style::SetForegroundColor` | struct |
| `crossterm::style::SetStyle` | struct |
| `crossterm::style::SetUnderlineColor` | struct |
| `crossterm::style::style` | fn |
| `crossterm::style::StyledContent` | struct |
| `crossterm::style::Stylize` | trait |
| `crossterm::SynchronizedUpdate` | trait |
| `crossterm::terminal::BeginSynchronizedUpdate` | struct |
| `crossterm::terminal::Clear` | struct |
| `crossterm::terminal::ClearType` | enum |
| `crossterm::terminal::disable_raw_mode` | fn |
| `crossterm::terminal::DisableLineWrap` | struct |
| `crossterm::terminal::enable_raw_mode` | fn |
| `crossterm::terminal::EnableLineWrap` | struct |
| `crossterm::terminal::EndSynchronizedUpdate` | struct |
| `crossterm::terminal::EnterAlternateScreen` | struct |
| `crossterm::terminal::is_raw_mode_enabled` | fn |
| `crossterm::terminal::LeaveAlternateScreen` | struct |
| `crossterm::terminal::ScrollDown` | struct |
| `crossterm::terminal::ScrollUp` | struct |
| `crossterm::terminal::SetSize` | struct |
| `crossterm::terminal::SetTitle` | struct |
| `crossterm::terminal::size` | fn |
| `crossterm::terminal::supports_keyboard_enhancement` | fn |
| `crossterm::terminal::window_size` | fn |
| `crossterm::terminal::WindowSize` | struct |
| `crossterm::tty::IsTty` | trait |
| `DefaultTerminal` | type |
| `init` | fn |
| `init_with_options` | fn |
| `init::DefaultTerminal` | type |
| `init::init` | fn |
| `init::init_with_options` | fn |
| `init::restore` | fn |
| `init::run` | fn |
| `init::try_init` | fn |
| `init::try_init_with_options` | fn |
| `init::try_restore` | fn |
| `layout::Columns` | struct |
| `layout::Flex` | enum |
| `layout::HorizontalAlignment` | enum |
| `layout::Margin` | struct |
| `layout::Offset` | struct |
| `layout::Position` | struct |
| `layout::Positions` | struct |
| `layout::Rows` | struct |
| `layout::Size` | struct |
| `layout::Spacing` | enum |
| `layout::VerticalAlignment` | enum |
| `macros::constraint` | macro |
| `macros::constraints` | macro |
| `macros::horizontal` | macro |
| `macros::line` | macro |
| `macros::row` | macro |
| `macros::span` | macro |
| `macros::text` | macro |
| `macros::vertical` | macro |
| `restore` | fn |
| `run` | fn |
| `style::palette::material::AccentedPalette` | struct |
| `style::palette::material::AMBER` | const |
| `style::palette::material::BLACK` | const |
| `style::palette::material::BLUE` | const |
| `style::palette::material::BLUE_GRAY` | const |
| `style::palette::material::BROWN` | const |
| `style::palette::material::CYAN` | const |
| `style::palette::material::DEEP_ORANGE` | const |
| `style::palette::material::DEEP_PURPLE` | const |
| `style::palette::material::GRAY` | const |
| `style::palette::material::GREEN` | const |
| `style::palette::material::INDIGO` | const |
| `style::palette::material::LIGHT_BLUE` | const |
| `style::palette::material::LIGHT_GREEN` | const |
| `style::palette::material::LIME` | const |
| `style::palette::material::NonAccentedPalette` | struct |
| `style::palette::material::ORANGE` | const |
| `style::palette::material::PINK` | const |
| `style::palette::material::PURPLE` | const |
| `style::palette::material::RED` | const |
| `style::palette::material::TEAL` | const |
| `style::palette::material::WHITE` | const |
| `style::palette::material::YELLOW` | const |
| `style::palette::tailwind::AMBER` | const |
| `style::palette::tailwind::BLACK` | const |
| `style::palette::tailwind::BLUE` | const |
| `style::palette::tailwind::CYAN` | const |
| `style::palette::tailwind::EMERALD` | const |
| `style::palette::tailwind::FUCHSIA` | const |
| `style::palette::tailwind::GRAY` | const |
| `style::palette::tailwind::GREEN` | const |
| `style::palette::tailwind::INDIGO` | const |
| `style::palette::tailwind::LIME` | const |
| `style::palette::tailwind::NEUTRAL` | const |
| `style::palette::tailwind::ORANGE` | const |
| `style::palette::tailwind::Palette` | struct |
| `style::palette::tailwind::PINK` | const |
| `style::palette::tailwind::PURPLE` | const |
| `style::palette::tailwind::RED` | const |
| `style::palette::tailwind::ROSE` | const |
| `style::palette::tailwind::SKY` | const |
| `style::palette::tailwind::SLATE` | const |
| `style::palette::tailwind::STONE` | const |
| `style::palette::tailwind::TEAL` | const |
| `style::palette::tailwind::VIOLET` | const |
| `style::palette::tailwind::WHITE` | const |
| `style::palette::tailwind::YELLOW` | const |
| `style::palette::tailwind::ZINC` | const |
| `style::ParseColorError` | struct |
| `style::Styled` | trait |
| `style::Stylize` | trait |
| `symbols::bar::FIVE_EIGHTHS` | const |
| `symbols::bar::FULL` | const |
| `symbols::bar::HALF` | const |
| `symbols::bar::NINE_LEVELS` | const |
| `symbols::bar::ONE_EIGHTH` | const |
| `symbols::bar::ONE_QUARTER` | const |
| `symbols::bar::Set` | struct |
| `symbols::bar::SEVEN_EIGHTHS` | const |
| `symbols::bar::THREE_EIGHTHS` | const |
| `symbols::bar::THREE_LEVELS` | const |
| `symbols::bar::THREE_QUARTERS` | const |
| `symbols::block::FIVE_EIGHTHS` | const |
| `symbols::block::FULL` | const |
| `symbols::block::HALF` | const |
| `symbols::block::NINE_LEVELS` | const |
| `symbols::block::ONE_EIGHTH` | const |
| `symbols::block::ONE_QUARTER` | const |
| `symbols::block::Set` | struct |
| `symbols::block::SEVEN_EIGHTHS` | const |
| `symbols::block::THREE_EIGHTHS` | const |
| `symbols::block::THREE_LEVELS` | const |
| `symbols::block::THREE_QUARTERS` | const |
| `symbols::border::DOUBLE` | const |
| `symbols::border::EMPTY` | const |
| `symbols::border::FULL` | const |
| `symbols::border::HEAVY_DOUBLE_DASHED` | const |
| `symbols::border::HEAVY_QUADRUPLE_DASHED` | const |
| `symbols::border::HEAVY_TRIPLE_DASHED` | const |
| `symbols::border::LIGHT_DOUBLE_DASHED` | const |
| `symbols::border::LIGHT_QUADRUPLE_DASHED` | const |
| `symbols::border::LIGHT_TRIPLE_DASHED` | const |
| `symbols::border::ONE_EIGHTH_BOTTOM_EIGHT` | const |
| `symbols::border::ONE_EIGHTH_LEFT_EIGHT` | const |
| `symbols::border::ONE_EIGHTH_RIGHT_EIGHT` | const |
| `symbols::border::ONE_EIGHTH_TALL` | const |
| `symbols::border::ONE_EIGHTH_TOP_EIGHT` | const |
| `symbols::border::ONE_EIGHTH_WIDE` | const |
| `symbols::border::PLAIN` | const |
| `symbols::border::PROPORTIONAL_TALL` | const |
| `symbols::border::PROPORTIONAL_WIDE` | const |
| `symbols::border::QUADRANT_BLOCK` | const |
| `symbols::border::QUADRANT_BOTTOM_HALF` | const |
| `symbols::border::QUADRANT_BOTTOM_LEFT` | const |
| `symbols::border::QUADRANT_BOTTOM_RIGHT` | const |
| `symbols::border::QUADRANT_INSIDE` | const |
| `symbols::border::QUADRANT_LEFT_HALF` | const |
| `symbols::border::QUADRANT_OUTSIDE` | const |
| `symbols::border::QUADRANT_RIGHT_HALF` | const |
| `symbols::border::QUADRANT_TOP_HALF` | const |
| `symbols::border::QUADRANT_TOP_LEFT` | const |
| `symbols::border::QUADRANT_TOP_LEFT_BOTTOM_LEFT_BOTTOM_RIGHT` | const |
| `symbols::border::QUADRANT_TOP_LEFT_BOTTOM_RIGHT` | const |
| `symbols::border::QUADRANT_TOP_LEFT_TOP_RIGHT_BOTTOM_LEFT` | const |
| `symbols::border::QUADRANT_TOP_LEFT_TOP_RIGHT_BOTTOM_RIGHT` | const |
| `symbols::border::QUADRANT_TOP_RIGHT` | const |
| `symbols::border::QUADRANT_TOP_RIGHT_BOTTOM_LEFT` | const |
| `symbols::border::QUADRANT_TOP_RIGHT_BOTTOM_LEFT_BOTTOM_RIGHT` | const |
| `symbols::border::ROUNDED` | const |
| `symbols::border::Set` | struct |
| `symbols::border::THICK` | const |
| `symbols::braille::BRAILLE` | const |
| `symbols::DOT` | const |
| `symbols::half_block::FULL` | const |
| `symbols::half_block::LOWER` | const |
| `symbols::half_block::UPPER` | const |
| `symbols::line::BOTTOM_LEFT` | const |
| `symbols::line::BOTTOM_RIGHT` | const |
| `symbols::line::CROSS` | const |
| `symbols::line::DOUBLE` | const |
| `symbols::line::DOUBLE_BOTTOM_LEFT` | const |
| `symbols::line::DOUBLE_BOTTOM_RIGHT` | const |
| `symbols::line::DOUBLE_CROSS` | const |
| `symbols::line::DOUBLE_HORIZONTAL` | const |
| `symbols::line::DOUBLE_HORIZONTAL_DOWN` | const |
| `symbols::line::DOUBLE_HORIZONTAL_UP` | const |
| `symbols::line::DOUBLE_TOP_LEFT` | const |
| `symbols::line::DOUBLE_TOP_RIGHT` | const |
| `symbols::line::DOUBLE_VERTICAL` | const |
| `symbols::line::DOUBLE_VERTICAL_LEFT` | const |
| `symbols::line::DOUBLE_VERTICAL_RIGHT` | const |
| `symbols::line::HEAVY_DOUBLE_DASH_HORIZONTAL` | const |
| `symbols::line::HEAVY_DOUBLE_DASH_VERTICAL` | const |
| `symbols::line::HEAVY_DOUBLE_DASHED` | const |
| `symbols::line::HEAVY_QUADRUPLE_DASH_HORIZONTAL` | const |
| `symbols::line::HEAVY_QUADRUPLE_DASH_VERTICAL` | const |
| `symbols::line::HEAVY_QUADRUPLE_DASHED` | const |
| `symbols::line::HEAVY_TRIPLE_DASH_HORIZONTAL` | const |
| `symbols::line::HEAVY_TRIPLE_DASH_VERTICAL` | const |
| `symbols::line::HEAVY_TRIPLE_DASHED` | const |
| `symbols::line::HORIZONTAL` | const |
| `symbols::line::HORIZONTAL_DOWN` | const |
| `symbols::line::HORIZONTAL_UP` | const |
| `symbols::line::LIGHT_DOUBLE_DASH_HORIZONTAL` | const |
| `symbols::line::LIGHT_DOUBLE_DASH_VERTICAL` | const |
| `symbols::line::LIGHT_DOUBLE_DASHED` | const |
| `symbols::line::LIGHT_QUADRUPLE_DASH_HORIZONTAL` | const |
| `symbols::line::LIGHT_QUADRUPLE_DASH_VERTICAL` | const |
| `symbols::line::LIGHT_QUADRUPLE_DASHED` | const |
| `symbols::line::LIGHT_TRIPLE_DASH_HORIZONTAL` | const |
| `symbols::line::LIGHT_TRIPLE_DASH_VERTICAL` | const |
| `symbols::line::LIGHT_TRIPLE_DASHED` | const |
| `symbols::line::NORMAL` | const |
| `symbols::line::ROUNDED` | const |
| `symbols::line::ROUNDED_BOTTOM_LEFT` | const |
| `symbols::line::ROUNDED_BOTTOM_RIGHT` | const |
| `symbols::line::ROUNDED_TOP_LEFT` | const |
| `symbols::line::ROUNDED_TOP_RIGHT` | const |
| `symbols::line::Set` | struct |
| `symbols::line::THICK` | const |
| `symbols::line::THICK_BOTTOM_LEFT` | const |
| `symbols::line::THICK_BOTTOM_RIGHT` | const |
| `symbols::line::THICK_CROSS` | const |
| `symbols::line::THICK_HORIZONTAL` | const |
| `symbols::line::THICK_HORIZONTAL_DOWN` | const |
| `symbols::line::THICK_HORIZONTAL_UP` | const |
| `symbols::line::THICK_TOP_LEFT` | const |
| `symbols::line::THICK_TOP_RIGHT` | const |
| `symbols::line::THICK_VERTICAL` | const |
| `symbols::line::THICK_VERTICAL_LEFT` | const |
| `symbols::line::THICK_VERTICAL_RIGHT` | const |
| `symbols::line::TOP_LEFT` | const |
| `symbols::line::TOP_RIGHT` | const |
| `symbols::line::VERTICAL` | const |
| `symbols::line::VERTICAL_LEFT` | const |
| `symbols::line::VERTICAL_RIGHT` | const |
| `symbols::marker::DOT` | const |
| `symbols::marker::Marker` | enum |
| `symbols::merge::MergeStrategy` | enum |
| `symbols::pixel::OCTANTS` | const |
| `symbols::pixel::QUADRANTS` | const |
| `symbols::pixel::SEXTANTS` | const |
| `symbols::scrollbar::DOUBLE_HORIZONTAL` | const |
| `symbols::scrollbar::DOUBLE_VERTICAL` | const |
| `symbols::scrollbar::HORIZONTAL` | const |
| `symbols::scrollbar::Set` | struct |
| `symbols::scrollbar::VERTICAL` | const |
| `symbols::shade::DARK` | const |
| `symbols::shade::EMPTY` | const |
| `symbols::shade::FULL` | const |
| `symbols::shade::LIGHT` | const |
| `symbols::shade::MEDIUM` | const |
| `TerminalOptions` | struct |
| `text::Masked` | struct |
| `text::StyledGrapheme` | struct |
| `text::ToLine` | trait |
| `text::ToSpan` | trait |
| `text::ToText` | trait |
| `try_init` | fn |
| `try_init_with_options` | fn |
| `try_restore` | fn |
| `Viewport` | enum |
| `widgets::BlockExt` | trait |
| `widgets::Borders` | struct |
| `widgets::calendar::DateStyler` | trait |
| `widgets::canvas::Circle` | struct |
| `widgets::canvas::Context` | struct |
| `widgets::canvas::FilledLine` | struct |
| `widgets::canvas::Label` | struct |
| `widgets::canvas::Line` | struct |
| `widgets::canvas::Painter` | struct |
| `widgets::canvas::Points` | struct |
| `widgets::canvas::Rectangle` | struct |
| `widgets::canvas::Shape` | trait |
| `widgets::CellEffect` | trait |
| `widgets::dimmed` | fn |
| `widgets::Dimmed` | struct |
| `widgets::Fill` | struct |
| `widgets::FrameExt` | trait |
| `widgets::HighlightSpacing` | enum |
| `widgets::Padding` | struct |
| `widgets::RatatuiLogo` | struct |
| `widgets::RenderDirection` | enum |
| `widgets::ScrollDirection` | enum |
| `widgets::Shadow` | struct |
| `widgets::SparklineBar` | struct |
| `widgets::StatefulWidget` | trait |
| `widgets::StatefulWidgetRef` | trait |
| `widgets::TitlePosition` | enum |
| `widgets::Widget` | trait |
| `widgets::WidgetRef` | trait |
| `widgets::Wrap` | struct |

### 10.3 internal (96)

| Public path | Kind |
|---|---|
| `crossterm::ansi_support::supports_ansi` | fn |
| `crossterm::csi` | macro |
| `crossterm::cursor::sys::move_down` | fn |
| `crossterm::cursor::sys::move_left` | fn |
| `crossterm::cursor::sys::move_right` | fn |
| `crossterm::cursor::sys::move_to` | fn |
| `crossterm::cursor::sys::move_to_column` | fn |
| `crossterm::cursor::sys::move_to_next_line` | fn |
| `crossterm::cursor::sys::move_to_previous_line` | fn |
| `crossterm::cursor::sys::move_to_row` | fn |
| `crossterm::cursor::sys::move_up` | fn |
| `crossterm::cursor::sys::position` | fn |
| `crossterm::cursor::sys::restore_position` | fn |
| `crossterm::cursor::sys::save_position` | fn |
| `crossterm::cursor::sys::show_cursor` | fn |
| `crossterm::cursor::sys::unix::position` | fn |
| `crossterm::cursor::sys::windows::move_down` | fn |
| `crossterm::cursor::sys::windows::move_left` | fn |
| `crossterm::cursor::sys::windows::move_right` | fn |
| `crossterm::cursor::sys::windows::move_to` | fn |
| `crossterm::cursor::sys::windows::move_to_column` | fn |
| `crossterm::cursor::sys::windows::move_to_next_line` | fn |
| `crossterm::cursor::sys::windows::move_to_previous_line` | fn |
| `crossterm::cursor::sys::windows::move_to_row` | fn |
| `crossterm::cursor::sys::windows::move_up` | fn |
| `crossterm::cursor::sys::windows::parse_relative_y` | fn |
| `crossterm::cursor::sys::windows::position` | fn |
| `crossterm::cursor::sys::windows::restore_position` | fn |
| `crossterm::cursor::sys::windows::save_position` | fn |
| `crossterm::cursor::sys::windows::show_cursor` | fn |
| `crossterm::event::filter::CursorPositionFilter` | struct |
| `crossterm::event::filter::EventFilter` | struct |
| `crossterm::event::filter::Filter` | trait |
| `crossterm::event::filter::KeyboardEnhancementFlagsFilter` | struct |
| `crossterm::event::filter::PrimaryDeviceAttributesFilter` | struct |
| `crossterm::event::InternalEvent` | enum |
| `crossterm::event::lock_internal_event_reader` | fn |
| `crossterm::event::poll_internal` | fn |
| `crossterm::event::read_internal` | fn |
| `crossterm::event::read::InternalEventReader` | struct |
| `crossterm::event::source::EventSource` | trait |
| `crossterm::event::source::unix::mio::UnixInternalEventSource` | struct |
| `crossterm::event::source::unix::tty::UnixInternalEventSource` | struct |
| `crossterm::event::source::unix::UnixInternalEventSource` | struct |
| `crossterm::event::source::windows::WindowsEventSource` | struct |
| `crossterm::event::stream::EventStream` | struct |
| `crossterm::event::sys::unix::parse::next_parsed` | fn |
| `crossterm::event::sys::unix::parse::parse_csi` | fn |
| `crossterm::event::sys::unix::parse::parse_csi_bracketed_paste` | fn |
| `crossterm::event::sys::unix::parse::parse_csi_cursor_position` | fn |
| `crossterm::event::sys::unix::parse::parse_csi_modifier_key_code` | fn |
| `crossterm::event::sys::unix::parse::parse_csi_normal_mouse` | fn |
| `crossterm::event::sys::unix::parse::parse_csi_rxvt_mouse` | fn |
| `crossterm::event::sys::unix::parse::parse_csi_sgr_mouse` | fn |
| `crossterm::event::sys::unix::parse::parse_csi_special_key_code` | fn |
| `crossterm::event::sys::unix::parse::parse_csi_u_encoded_key_code` | fn |
| `crossterm::event::sys::unix::parse::parse_event` | fn |
| `crossterm::event::sys::unix::parse::parse_utf8_char` | fn |
| `crossterm::event::sys::unix::waker::mio::Waker` | struct |
| `crossterm::event::sys::unix::waker::tty::Waker` | struct |
| `crossterm::event::sys::unix::waker::Waker` | struct |
| `crossterm::event::sys::Waker` | struct |
| `crossterm::event::sys::windows::disable_mouse_capture` | fn |
| `crossterm::event::sys::windows::enable_mouse_capture` | fn |
| `crossterm::event::sys::windows::parse::handle_key_event` | fn |
| `crossterm::event::sys::windows::parse::handle_mouse_event` | fn |
| `crossterm::event::sys::windows::parse::MouseButtonsPressed` | struct |
| `crossterm::event::sys::windows::parse::parse_relative_y` | fn |
| `crossterm::event::sys::windows::poll::Waker` | struct |
| `crossterm::event::sys::windows::poll::WinApiPoll` | struct |
| `crossterm::event::sys::windows::waker::Waker` | struct |
| `crossterm::event::timeout::PollTimeout` | struct |
| `crossterm::impl_display` | macro |
| `crossterm::impl_from` | macro |
| `crossterm::macros::csi` | macro |
| `crossterm::macros::execute` | macro |
| `crossterm::macros::impl_display` | macro |
| `crossterm::macros::impl_from` | macro |
| `crossterm::macros::osc` | macro |
| `crossterm::macros::queue` | macro |
| `crossterm::osc` | macro |
| `crossterm::terminal::sys::clear` | fn |
| `crossterm::terminal::sys::disable_raw_mode` | fn |
| `crossterm::terminal::sys::enable_raw_mode` | fn |
| `crossterm::terminal::sys::file_descriptor::FileDesc` | struct |
| `crossterm::terminal::sys::file_descriptor::tty_fd` | fn |
| `crossterm::terminal::sys::is_raw_mode_enabled` | fn |
| `crossterm::terminal::sys::scroll_down` | fn |
| `crossterm::terminal::sys::scroll_up` | fn |
| `crossterm::terminal::sys::set_size` | fn |
| `crossterm::terminal::sys::set_window_title` | fn |
| `crossterm::terminal::sys::size` | fn |
| `crossterm::terminal::sys::supports_keyboard_enhancement` | fn |
| `crossterm::terminal::sys::temp_screen_buffer` | fn |
| `crossterm::terminal::sys::window_size` | fn |
| `widgets::RatatuiLogoSize` | enum |

### 10.4 duplicate-alias (264)

| Public path | Kind |
|---|---|
| `macros::AccentedPalette` | struct |
| `macros::Alignment` | type |
| `macros::AMBER` | const |
| `macros::AMBER` | const |
| `macros::assert_buffer_eq` | macro |
| `macros::Backend` | trait |
| `macros::BLACK` | const |
| `macros::BLACK` | const |
| `macros::BLUE` | const |
| `macros::BLUE` | const |
| `macros::BLUE_GRAY` | const |
| `macros::BOTTOM_LEFT` | const |
| `macros::BOTTOM_RIGHT` | const |
| `macros::BRAILLE` | const |
| `macros::BROWN` | const |
| `macros::Buffer` | struct |
| `macros::BufferDiff` | struct |
| `macros::Cell` | struct |
| `macros::CellDiffOption` | enum |
| `macros::CellWidth` | trait |
| `macros::ClearType` | enum |
| `macros::Color` | enum |
| `macros::Columns` | struct |
| `macros::CompletedFrame` | struct |
| `macros::Constraint` | enum |
| `macros::CROSS` | const |
| `macros::CYAN` | const |
| `macros::CYAN` | const |
| `macros::DARK` | const |
| `macros::DEEP_ORANGE` | const |
| `macros::DEEP_PURPLE` | const |
| `macros::Direction` | enum |
| `macros::DOT` | const |
| `macros::DOT` | const |
| `macros::DOUBLE` | const |
| `macros::DOUBLE` | const |
| `macros::DOUBLE_BOTTOM_LEFT` | const |
| `macros::DOUBLE_BOTTOM_RIGHT` | const |
| `macros::DOUBLE_CROSS` | const |
| `macros::DOUBLE_HORIZONTAL` | const |
| `macros::DOUBLE_HORIZONTAL` | const |
| `macros::DOUBLE_HORIZONTAL_DOWN` | const |
| `macros::DOUBLE_HORIZONTAL_UP` | const |
| `macros::DOUBLE_TOP_LEFT` | const |
| `macros::DOUBLE_TOP_RIGHT` | const |
| `macros::DOUBLE_VERTICAL` | const |
| `macros::DOUBLE_VERTICAL` | const |
| `macros::DOUBLE_VERTICAL_LEFT` | const |
| `macros::DOUBLE_VERTICAL_RIGHT` | const |
| `macros::EMERALD` | const |
| `macros::EMPTY` | const |
| `macros::EMPTY` | const |
| `macros::FIVE_EIGHTHS` | const |
| `macros::FIVE_EIGHTHS` | const |
| `macros::Flex` | enum |
| `macros::Frame` | struct |
| `macros::FUCHSIA` | const |
| `macros::FULL` | const |
| `macros::FULL` | const |
| `macros::FULL` | const |
| `macros::FULL` | const |
| `macros::FULL` | const |
| `macros::GRAY` | const |
| `macros::GRAY` | const |
| `macros::GREEN` | const |
| `macros::GREEN` | const |
| `macros::HALF` | const |
| `macros::HALF` | const |
| `macros::HEAVY_DOUBLE_DASH_HORIZONTAL` | const |
| `macros::HEAVY_DOUBLE_DASH_VERTICAL` | const |
| `macros::HEAVY_DOUBLE_DASHED` | const |
| `macros::HEAVY_DOUBLE_DASHED` | const |
| `macros::HEAVY_QUADRUPLE_DASH_HORIZONTAL` | const |
| `macros::HEAVY_QUADRUPLE_DASH_VERTICAL` | const |
| `macros::HEAVY_QUADRUPLE_DASHED` | const |
| `macros::HEAVY_QUADRUPLE_DASHED` | const |
| `macros::HEAVY_TRIPLE_DASH_HORIZONTAL` | const |
| `macros::HEAVY_TRIPLE_DASH_VERTICAL` | const |
| `macros::HEAVY_TRIPLE_DASHED` | const |
| `macros::HEAVY_TRIPLE_DASHED` | const |
| `macros::HORIZONTAL` | const |
| `macros::HORIZONTAL` | const |
| `macros::HORIZONTAL_DOWN` | const |
| `macros::HORIZONTAL_UP` | const |
| `macros::HorizontalAlignment` | enum |
| `macros::INDIGO` | const |
| `macros::INDIGO` | const |
| `macros::Layout` | struct |
| `macros::LIGHT` | const |
| `macros::LIGHT_BLUE` | const |
| `macros::LIGHT_DOUBLE_DASH_HORIZONTAL` | const |
| `macros::LIGHT_DOUBLE_DASH_VERTICAL` | const |
| `macros::LIGHT_DOUBLE_DASHED` | const |
| `macros::LIGHT_DOUBLE_DASHED` | const |
| `macros::LIGHT_GREEN` | const |
| `macros::LIGHT_QUADRUPLE_DASH_HORIZONTAL` | const |
| `macros::LIGHT_QUADRUPLE_DASH_VERTICAL` | const |
| `macros::LIGHT_QUADRUPLE_DASHED` | const |
| `macros::LIGHT_QUADRUPLE_DASHED` | const |
| `macros::LIGHT_TRIPLE_DASH_HORIZONTAL` | const |
| `macros::LIGHT_TRIPLE_DASH_VERTICAL` | const |
| `macros::LIGHT_TRIPLE_DASHED` | const |
| `macros::LIGHT_TRIPLE_DASHED` | const |
| `macros::LIME` | const |
| `macros::LIME` | const |
| `macros::Line` | struct |
| `macros::LOWER` | const |
| `macros::Margin` | struct |
| `macros::Marker` | enum |
| `macros::Marker` | enum |
| `macros::Masked` | struct |
| `macros::MEDIUM` | const |
| `macros::MergeStrategy` | enum |
| `macros::Modifier` | struct |
| `macros::NEUTRAL` | const |
| `macros::NINE_LEVELS` | const |
| `macros::NINE_LEVELS` | const |
| `macros::NonAccentedPalette` | struct |
| `macros::NORMAL` | const |
| `macros::OCTANTS` | const |
| `macros::Offset` | struct |
| `macros::ONE_EIGHTH` | const |
| `macros::ONE_EIGHTH` | const |
| `macros::ONE_EIGHTH_BOTTOM_EIGHT` | const |
| `macros::ONE_EIGHTH_LEFT_EIGHT` | const |
| `macros::ONE_EIGHTH_RIGHT_EIGHT` | const |
| `macros::ONE_EIGHTH_TALL` | const |
| `macros::ONE_EIGHTH_TOP_EIGHT` | const |
| `macros::ONE_EIGHTH_WIDE` | const |
| `macros::ONE_QUARTER` | const |
| `macros::ONE_QUARTER` | const |
| `macros::ORANGE` | const |
| `macros::ORANGE` | const |
| `macros::Palette` | struct |
| `macros::ParseColorError` | struct |
| `macros::PINK` | const |
| `macros::PINK` | const |
| `macros::PLAIN` | const |
| `macros::Position` | struct |
| `macros::Positions` | struct |
| `macros::PROPORTIONAL_TALL` | const |
| `macros::PROPORTIONAL_WIDE` | const |
| `macros::PURPLE` | const |
| `macros::PURPLE` | const |
| `macros::QUADRANT_BLOCK` | const |
| `macros::QUADRANT_BOTTOM_HALF` | const |
| `macros::QUADRANT_BOTTOM_LEFT` | const |
| `macros::QUADRANT_BOTTOM_RIGHT` | const |
| `macros::QUADRANT_INSIDE` | const |
| `macros::QUADRANT_LEFT_HALF` | const |
| `macros::QUADRANT_OUTSIDE` | const |
| `macros::QUADRANT_RIGHT_HALF` | const |
| `macros::QUADRANT_TOP_HALF` | const |
| `macros::QUADRANT_TOP_LEFT` | const |
| `macros::QUADRANT_TOP_LEFT_BOTTOM_LEFT_BOTTOM_RIGHT` | const |
| `macros::QUADRANT_TOP_LEFT_BOTTOM_RIGHT` | const |
| `macros::QUADRANT_TOP_LEFT_TOP_RIGHT_BOTTOM_LEFT` | const |
| `macros::QUADRANT_TOP_LEFT_TOP_RIGHT_BOTTOM_RIGHT` | const |
| `macros::QUADRANT_TOP_RIGHT` | const |
| `macros::QUADRANT_TOP_RIGHT_BOTTOM_LEFT` | const |
| `macros::QUADRANT_TOP_RIGHT_BOTTOM_LEFT_BOTTOM_RIGHT` | const |
| `macros::QUADRANTS` | const |
| `macros::ratatui_core::assert_buffer_eq` | macro |
| `macros::ratatui_core::backend::Backend` | trait |
| `macros::ratatui_core::backend::ClearType` | enum |
| `macros::ratatui_core::backend::TestBackend` | struct |
| `macros::ratatui_core::backend::WindowSize` | struct |
| `macros::ratatui_core::terminal::CompletedFrame` | struct |
| `macros::ratatui_core::terminal::Frame` | struct |
| `macros::ratatui_core::terminal::Terminal` | struct |
| `macros::ratatui_core::terminal::TerminalOptions` | struct |
| `macros::ratatui_core::terminal::Viewport` | enum |
| `macros::ratatui_core::widgets::StatefulWidget` | trait |
| `macros::ratatui_core::widgets::Widget` | trait |
| `macros::Rect` | struct |
| `macros::RED` | const |
| `macros::RED` | const |
| `macros::ROSE` | const |
| `macros::ROUNDED` | const |
| `macros::ROUNDED` | const |
| `macros::ROUNDED_BOTTOM_LEFT` | const |
| `macros::ROUNDED_BOTTOM_RIGHT` | const |
| `macros::ROUNDED_TOP_LEFT` | const |
| `macros::ROUNDED_TOP_RIGHT` | const |
| `macros::Rows` | struct |
| `macros::Set` | struct |
| `macros::Set` | struct |
| `macros::Set` | struct |
| `macros::Set` | struct |
| `macros::Set` | struct |
| `macros::SEVEN_EIGHTHS` | const |
| `macros::SEVEN_EIGHTHS` | const |
| `macros::SEXTANTS` | const |
| `macros::Size` | struct |
| `macros::SKY` | const |
| `macros::SLATE` | const |
| `macros::Spacing` | enum |
| `macros::Span` | struct |
| `macros::StatefulWidget` | trait |
| `macros::STONE` | const |
| `macros::Style` | struct |
| `macros::Styled` | trait |
| `macros::StyledGrapheme` | struct |
| `macros::Stylize` | trait |
| `macros::TEAL` | const |
| `macros::TEAL` | const |
| `macros::Terminal` | struct |
| `macros::TerminalOptions` | struct |
| `macros::TestBackend` | struct |
| `macros::Text` | struct |
| `macros::THICK` | const |
| `macros::THICK` | const |
| `macros::THICK_BOTTOM_LEFT` | const |
| `macros::THICK_BOTTOM_RIGHT` | const |
| `macros::THICK_CROSS` | const |
| `macros::THICK_HORIZONTAL` | const |
| `macros::THICK_HORIZONTAL_DOWN` | const |
| `macros::THICK_HORIZONTAL_UP` | const |
| `macros::THICK_TOP_LEFT` | const |
| `macros::THICK_TOP_RIGHT` | const |
| `macros::THICK_VERTICAL` | const |
| `macros::THICK_VERTICAL_LEFT` | const |
| `macros::THICK_VERTICAL_RIGHT` | const |
| `macros::THREE_EIGHTHS` | const |
| `macros::THREE_EIGHTHS` | const |
| `macros::THREE_LEVELS` | const |
| `macros::THREE_LEVELS` | const |
| `macros::THREE_QUARTERS` | const |
| `macros::THREE_QUARTERS` | const |
| `macros::ToLine` | trait |
| `macros::TOP_LEFT` | const |
| `macros::TOP_RIGHT` | const |
| `macros::ToSpan` | trait |
| `macros::ToText` | trait |
| `macros::UPPER` | const |
| `macros::VERTICAL` | const |
| `macros::VERTICAL` | const |
| `macros::VERTICAL_LEFT` | const |
| `macros::VERTICAL_RIGHT` | const |
| `macros::VerticalAlignment` | enum |
| `macros::Viewport` | enum |
| `macros::VIOLET` | const |
| `macros::WHITE` | const |
| `macros::WHITE` | const |
| `macros::Widget` | trait |
| `macros::WindowSize` | struct |
| `macros::YELLOW` | const |
| `macros::YELLOW` | const |
| `macros::ZINC` | const |
| `prelude::Backend` | trait |
| `prelude::BlockExt` | trait |
| `prelude::CrosstermBackend` | struct |
| `prelude::Frame` | struct |
| `prelude::FromCrossterm` | trait |
| `prelude::FromTermion` | trait |
| `prelude::FromTermwiz` | trait |
| `prelude::IntoCrossterm` | trait |
| `prelude::IntoTermion` | trait |
| `prelude::IntoTermwiz` | trait |
| `prelude::StatefulWidget` | trait |
| `prelude::Terminal` | struct |
| `prelude::TermionBackend` | struct |
| `prelude::TermwizBackend` | struct |
| `prelude::Widget` | trait |

### 10.5 dropped (14)

| Public path | Kind |
|---|---|
| `backend::FromTermion` | trait |
| `backend::FromTermwiz` | trait |
| `backend::IntoTermion` | trait |
| `backend::IntoTermwiz` | trait |
| `backend::TermionBackend` | struct |
| `backend::TermwizBackend` | struct |
| `termion::FromTermion` | trait |
| `termion::IntoTermion` | trait |
| `termion::ResetRegion` | struct |
| `termion::SetRegion` | struct |
| `termion::TermionBackend` | struct |
| `termwiz::FromTermwiz` | trait |
| `termwiz::IntoTermwiz` | trait |
| `termwiz::TermwizBackend` | struct |

Totals: 50 bound + 362 missing + 96 internal + 264 duplicate-alias + 14 dropped = **786** upstream public paths, i.e. every single one of the 786 audited paths is accounted for.

## 11. Suggested implementation order (small PR-sized batches)

| # | Batch | Scope | Source |
|---|---|---|---|
| 1 | Crossterm event model | `Event` enum + `KeyCode`/`KeyModifiers`/`KeyEventKind`/`KeyEventState`/`MediaKeyCode`/`ModifierKeyCode`, `MouseEvent`/`MouseButton`/`MouseEventKind`, `FocusGained/Lost`, `Paste`, `Resize`; then `poll`/`read` and a `Terminal.event()` API. This is the biggest platform-completeness win. | §5 event (23) |
| 2 | Crossterm terminal & cursor commands | `window_size`, `size`, `enable/disable_raw_mode`, `EnterAlternateScreen`, `LeaveAlternateScreen`, `SetTitle`, `Clear`, scroll/line-wrap commands, cursor move/show/hide/save/restore/`SetCursorStyle`, `position()`; expose as `Terminal.*` methods and/or command objects. | §5 cursor(20) + terminal(25) + style(17) + tty/clipboard |
| 3 | Symbols module | 134 constants + 7 `Set` types — cheap to add (static data) and unblocks custom borders, gauges, scrollbars, sparkline/bar symbols. | §3.5 |
| 4 | Missing widgets | `Borders`, `Padding`, `Shadow`, `Dimmed`, `TitlePosition`, `Fill`, `RatatuiLogo`, `Wrap`, `HighlightSpacing`, `RenderDirection`, `ScrollDirection`, `SparklineBar`, `dimmed()`, plus canvas shapes (`Circle`, `Rectangle`, `Points`, `FilledLine`, `Label`, `Line`, `Context`, `Painter`). | §2 |
| 5 | Method/variant gaps on bound types | Start with constructors and plain builders/getters; enum gaps first (`GraphType::Area`, `Marker::Custom`). | §4 |
| 6 | Layout helpers | `Margin`, `Offset`, `Position`, `Size`, `Spacing`, `Flex`, `HorizontalAlignment`/`VerticalAlignment`, `Columns`/`Rows`/`Positions`, `Layout.vertical/horizontal/split_with_spacers`. | §3.1 |
| 7 | Text & buffer | `Masked`, `StyledGrapheme`, span/line/text helpers; `Buffer.empty/filled/cell/set_line/set_style/resize/pos_of/content`, `buffer::Cell`, `BufferDiff`, `CellDiffOption`, `CellWidth`. | §3.2 / §3.4 |
| 8 | Terminal/Frame/bootstrap | `Terminal.new/with_options/try_draw/insert_before/resize/size/...`, `Frame.size/render_stateful_widget/set_cursor_position/set_cursor`, `TerminalOptions`, `Viewport`, `CompletedFrame`, `DefaultTerminal`, `init/restore/run/try_*`. | §6 + §4 |
| 9 | Backend surface | `TestBackend` (headless tests), `WindowSize`, `ClearType`; document the Python `Backend` protocol / keep crossterm-only. | §3.6 |
| 10 | Feature flags | Enable `underline-color` (needed for style parity); optionally `macros`, `palette`, `unstable`. Keep termion/termwiz/termina off. | §9 |
| 11 | Macro ergonomics (optional) | Python helpers equivalent to `line!`, `span!`, `text!`, `row!`, `constraint(s)!`, `vertical!`, `horizontal!`; `border!` → `symbols::border` constants. | §6 |

**Definition of done for each binding task:** Rust `#[pyclass]`/`#[pymethods]` in `src/`, exported in `python/pytatui/__init__.py`, typed in `python/pytatui/_pytatui.pyi`, listed in `__all__`, covered by a Python test, and (when relevant) re-exported from the top-level package.

---

Generated by the audit pipeline in this repo (`.audit-tmp` during generation): sources pinned to exact crates.io releases, item inventory cross-validated against docs.rs "all items" pages, and diffed against `python/pytatui/_pytatui.pyi` + `python/pytatui/app.py`. Audit date: 2026-11-12.
