# Widgets

[Index](README.md) · [Behavior and limits](behavior.md)

## Module functions

- `dimmed() -> Dimmed` — Create a `Dimmed` shadow effect.

## `Block`

A bordered container widget.

**Behavior:** `Block()` has no borders or titles. Builder methods return a new block. Titles accept `str`, `Span`, `Line`, or single-line `Text`; multiple titles are accumulated.

- `Block()` — constructor
- `title(title: str | Span | Line | Text) -> Block` — Add a title and return a new block; the original is unchanged.
- `title_bottom(title: str | Span | Line | Text) -> Block` — Set a title at the bottom of the block.
- `bordered() -> Block` — Enable all four borders.
- `borders(top: bool=True, right: bool=True, bottom: bool=True, left: bool=True) -> Block` — Enable specific borders.
- `border_type(bt: BorderType) -> Block` — Set the border visual type.
- `style(style: Style) -> Block` — Set the block background / text style.
- `title_style(style: Style) -> Block` — Style applied to the title text.
- `border_style(style: Style) -> Block` — Style applied to the border characters.
- `padding(left: int=0, right: int=0, top: int=0, bottom: int=0) -> Block` — Set inner padding.
- `title_alignment(alignment: str) -> Block` — Set the horizontal alignment of the title ("left", "center", "right").
- `inner(area: Rect) -> Rect` — Return the inner area of the block for a given outer `area`.
- `title_top(title: str | Span | Line | Text) -> Block` — Add a title explicitly rendered on the top border.
- `title_position(position: TitlePosition) -> Block` — Set the default position for titles added with `title`: `TitlePosition.Top` (default) or `TitlePosition.Bottom`.
- `border_set(border_set: BorderSet) -> Block` — Set custom border symbols from a `BorderSet`.
- `merge_borders(strategy: MergeStrategy) -> Block` — Set the border merging strategy used when borders overlap.
- `shadow(shadow: Shadow) -> Block` — Render a soft shadow behind the block (see `Shadow`).
- `borders_mask(flags: Borders) -> Block` — Object-based companion to `borders`: set the visible borders from a `Borders` bitmask.
- `with_padding(padding: Padding) -> Block` — Object-based companion to `padding`: set the inner padding from a `Padding` value.
- `horizontal_space() -> tuple[int, int]` — Space taken up on the left and right by borders and padding, as a `(left, right)` tuple.
- `vertical_space() -> tuple[int, int]` — Space taken up on the top and bottom by borders, titles and padding, as a `(top, bottom)` tuple.

## `Paragraph`

A widget that renders a block of text with optional wrapping and scrolling.

**Behavior:** `text` must be `Text`; use `from_string` for plain strings. Builder methods return a new paragraph. Wrapping is disabled until enabled.

- `Paragraph(text: Text)` — constructor
- `from_string(s: str) -> Paragraph` — static; Create a paragraph from a plain string.
- `block(block: Block) -> Paragraph` — Return a paragraph with the given enclosing block.
- `style(style: Style) -> Paragraph` — Return a paragraph with the given style.
- `wrap(wrap: bool=True, trim: bool=True) -> Paragraph` — Enable or disable word wrapping. `trim` controls leading whitespace on wrapped lines. Returns a new paragraph.
- `scroll(y: int=0, x: int=0) -> Paragraph` — Return a paragraph scrolled by `y` rows and `x` columns.
- `alignment(alignment: str) -> Paragraph` — Set text alignment: `center` or `right`; other strings fall back to left.
- `left_aligned() -> Paragraph` — Return a left-aligned paragraph.
- `centered() -> Paragraph` — Return a centered paragraph.
- `right_aligned() -> Paragraph` — Return a right-aligned paragraph.
- `wrapping(wrap: Wrap) -> Paragraph` — Enable wrapping with a `Wrap` configuration object.
- `line_count(width: int) -> int` — Number of lines needed to render the paragraph in `width` columns.
- `line_width() -> int` — Maximum upstream Unicode string width, including block borders/padding.

## `Wrap`

How a `Paragraph` wraps text across lines.

**Behavior:** `Wrap()` defaults to `trim=False`; `Paragraph.wrap()` defaults to `trim=True`.

- `Wrap(trim: bool=False)` — constructor
- `trim: bool` — read-only property. Whether leading whitespace is trimmed from wrapped lines.
- `__repr__() -> str` — Return repr(self).
- `__eq__(other: object, /) -> bool` — Return self==value.

## `Borders`

Bitflags selecting which borders of a `Block` are drawn.

- `Borders(bits: int=0)` — constructor
- `TOP: Borders` — class attribute.
- `RIGHT: Borders` — class attribute.
- `BOTTOM: Borders` — class attribute.
- `LEFT: Borders` — class attribute.
- `ALL: Borders` — class attribute.
- `NONE: Borders` — class attribute.
- `from_bits(bits: int) -> Borders | None` — static; Build a border bitmask from raw bits, returning `None` when invalid.
- `all() -> Borders` — static; All four borders.
- `empty() -> Borders` — static; No borders.
- `contains(other: Borders) -> bool` — `True` when every flag set in `other` is also set in `self`.
- `intersects(other: Borders) -> bool` — `True` when at least one flag set in `other` is also set in `self`.
- `is_empty() -> bool` — `True` when no border is selected.
- `is_all() -> bool` — `True` when all four borders are selected.
- `bits() -> int` — Raw bit representation (`TOP=1`, `RIGHT=2`, `BOTTOM=4`, `LEFT=8`).
- `__or__(other: Borders, /) -> Borders` — Return self|value.
- `__and__(other: Borders, /) -> Borders` — Return self&value.
- `__xor__(other: Borders, /) -> Borders` — Return self^value.
- `__sub__(other: Borders, /) -> Borders` — Return self-value.
- `__ror__(other: Borders, /) -> Borders` — Return value|self.
- `__rand__(other: Borders, /) -> Borders` — Return value&self.
- `__rxor__(other: Borders, /) -> Borders` — Return value^self.
- `__rsub__(other: Borders, /) -> Borders` — Return value-self.
- `__invert__() -> Borders` — ~self
- `__eq__(other: object, /) -> bool` — Return self==value.
- `__hash__() -> int` — Return hash(self).
- `__repr__() -> str` — Return repr(self).

## `BorderType`

The visual style of a block border.

- `Plain: BorderType` — class attribute.
- `Rounded: BorderType` — class attribute.
- `Double: BorderType` — class attribute.
- `Thick: BorderType` — class attribute.
- `QuadrantInside: BorderType` — class attribute.
- `QuadrantOutside: BorderType` — class attribute.
- `LightDoubleDashed: BorderType` — class attribute.
- `HeavyDoubleDashed: BorderType` — class attribute.
- `LightTripleDashed: BorderType` — class attribute.
- `HeavyTripleDashed: BorderType` — class attribute.
- `LightQuadrupleDashed: BorderType` — class attribute.
- `HeavyQuadrupleDashed: BorderType` — class attribute.
- `border_symbols(border_type: BorderType) -> BorderSet` — static; The complete set of border symbols used by this border type.
- `to_border_set() -> BorderSet` — The complete set of border symbols used by this border type.

## `Padding`

Inner padding of a `Block` (upstream `block::Padding`).

- `Padding(left: int=0, right: int=0, top: int=0, bottom: int=0)` — constructor
- `zero() -> Padding` — static; Padding with all four sides set to `0`.
- `horizontal(value: int) -> Padding` — static; Equal padding on the left and right, `0` on top and bottom.
- `vertical(value: int) -> Padding` — static; Equal padding on the top and bottom, `0` on left and right.
- `uniform(value: int) -> Padding` — static; Equal padding on all four sides.
- `proportional(value: int) -> Padding` — static; Visually proportional padding: `2 * value` horizontally, `value` vertically (terminal cells are taller than they are wide).
- `symmetric(x: int, y: int) -> Padding` — static; Symmetric padding: `x` on the left/right, `y` on the top/bottom.
- `from_left(value: int) -> Padding` — static; Padding on the left side only.
- `from_right(value: int) -> Padding` — static; Padding on the right side only.
- `from_top(value: int) -> Padding` — static; Padding on the top side only.
- `from_bottom(value: int) -> Padding` — static; Padding on the bottom side only.
- `left: int` — read-only property. Left padding.
- `right: int` — read-only property. Right padding.
- `top: int` — read-only property. Top padding.
- `bottom: int` — read-only property. Bottom padding.
- `__eq__(other: object, /) -> bool` — Return self==value.
- `__repr__() -> str` — Return repr(self).

## `Shadow`

A soft shadow rendered behind a `Block`.

**Behavior:** `custom` and `new` accept `Dimmed`, not arbitrary Python cell-effect callbacks.

- `overlay() -> Shadow` — static; A shadow that only applies style (leaves cell symbols untouched).
- `block() -> Shadow` — static; A shadow filled with full block symbols.
- `light_shade() -> Shadow` — static; A shadow filled with light shade symbols.
- `medium_shade() -> Shadow` — static; A shadow filled with medium shade symbols.
- `dark_shade() -> Shadow` — static; A shadow filled with dark shade symbols.
- `symbol(symbol: str) -> Shadow` — static; A shadow filled with `symbol` in every covered cell.
- `custom(effect: Dimmed) -> Shadow` — static; A shadow using a cell effect; only `Dimmed` is supported because `CellEffect` is a Rust trait.
- `new(effect: Dimmed) -> Shadow` — static; Alias of `custom`.
- `style(style: Style) -> Shadow` — Set the style applied to the shadow cells.
- `offset(offset: Offset) -> Shadow` — Set the shadow offset relative to the block area (positive values move right/down).
- `__repr__() -> str` — Return repr(self).

## `Dimmed`

The built-in shadow effect that dims the cells covered by a shadow.

- `Dimmed()` — constructor
- `apply(shadow_area: Rect, base_area: Rect, buffer: Buffer) -> None` — Apply the dim effect to `shadow_area`, skipping cells inside `base_area`.
- `__repr__() -> str` — Return repr(self).

## `TitlePosition`

Default position of a block title: `TitlePosition.Top` or `.Bottom`.

- `Top: TitlePosition` — class attribute.
- `Bottom: TitlePosition` — class attribute.
- `__repr__() -> str` — Return repr(self).

## `Fill`

A widget that fills its whole area with a single repeated symbol and style.

- `Fill(symbol: str=' ')` — constructor
- `style(style: Style) -> Fill` — Set the style painted into every cell.
- `symbol(symbol: str) -> Fill` — Set the symbol painted into every cell.
- `__repr__() -> str` — Return repr(self).

## `Clear`

A widget that clears its area (paints it with the default style).

- `Clear()` — constructor

## `RatatuiLogo`

A widget that renders the Ratatui logo.

- `RatatuiLogo(size: RatatuiLogoSize | None=None)` — constructor
- `tiny() -> RatatuiLogo` — static; Create the tiny (default) logo.
- `small() -> RatatuiLogo` — static; Create the small logo.
- `size(size: RatatuiLogoSize) -> RatatuiLogo` — Set the logo size.
- `__repr__() -> str` — Return repr(self).

## `RatatuiLogoSize`

Size of the `RatatuiLogo` widget.

- `Tiny: RatatuiLogoSize` — class attribute.
- `Small: RatatuiLogoSize` — class attribute.
- `__repr__() -> str` — Return repr(self).
- `__str__() -> str` — Return str(self).

## `RatatuiMascot`

A widget that renders the Ratatui mascot.

- `RatatuiMascot(eye_color: MascotEyeColor | None=None)` — constructor
- `set_eye(rat_eye: MascotEyeColor) -> RatatuiMascot` — Set the eye color/state.

## `MascotEyeColor`

State for the mascot's eye.

- `Default: MascotEyeColor` — class attribute.
- `Red: MascotEyeColor` — class attribute.

## `List`

A scrollable, selectable list of items.

**Behavior:** Builder methods return a new list widget; selection state is held separately.

- `List(items: list[ListItem])` — constructor
- `block(block: Block) -> List` — Return a copy with the specified enclosing block.
- `style(style: Style) -> List` — Return a copy with the specified style.
- `highlight_style(style: Style) -> List` — Set the style used for the selection highlight.
- `highlight_symbol(sym: str | Span | Line | Text) -> List` — Set the symbol displayed with the selection.
- `direction(dir: ListDirection) -> List` — Set the rendering direction.
- `repeat_highlight_symbol(v: bool) -> List` — Control whether the highlight symbol repeats on multi-line items.
- `items(items: list[ListItem]) -> List` — Replace the items of the list (`List::items`).
- `highlight_spacing(spacing: HighlightSpacing) -> List` — Set when the highlight-symbol column is allocated (`List::highlight_spacing`).
- `scroll_padding(padding: int) -> List` — Keep `padding` items visible above and below the selected item (`List::scroll_padding`).
- `len() -> int` — Number of items in the list (`List::len`).
- `is_empty() -> bool` — True when the list has no items (`List::is_empty`).

## `ListState`

Mutable selection state for a `List`.

**Behavior:** Selection and scroll methods mutate state; `with_*` methods return copies. `select(None)` resets the offset, unlike assigning `selected = None`.

- `ListState()` — constructor
- `select(index: int | None=None) -> None` — Select an index, or clear the selection and reset the offset with `None`.
- `select_next() -> None` — Move the selection to the next item; mutates the state.
- `select_previous() -> None` — Move the selection to the previous item; mutates the state.
- `select_first() -> None` — Move the selection to the first item; mutates the state.
- `select_last() -> None` — Move the selection to the last item; mutates the state.
- `scroll_down_by(amount: int) -> None` — Scroll the selection down by `amount` items (`ListState::scroll_down_by`).
- `scroll_up_by(amount: int) -> None` — Scroll the selection up by `amount` items (`ListState::scroll_up_by`).
- `with_offset(offset: int) -> ListState` — Return a copy of this state with the scroll offset set (`ListState::with_offset`).
- `with_selected(index: int | None=None) -> ListState` — Return a copy of this state with the selected index set (`ListState::with_selected`).
- `selected: int | None` — read/write property. Selected index; assignment does not reset the offset. `select(None)` does.
- `offset: int` — read/write property.

## `ListItem`

A single item in a `List`.

**Behavior:** Builder methods return a new item.

- `ListItem(text: str, style: Style | None=None)` — constructor
- `from_text(text: Text) -> ListItem` — static; Create a list item from a copy of the given styled text.
- `style(style: Style) -> ListItem` — Return a copy with the specified style.
- `height() -> int` — Height of the item in lines (`ListItem::height` upstream).
- `width() -> int` — Width of the widest line of the item (`ListItem::width` upstream).

## `ListDirection`

Direction in which the list scrolls.

- `TopToBottom: ListDirection` — class attribute.
- `BottomToTop: ListDirection` — class attribute.

## `Table`

A scrollable table widget with row and column selection.

**Behavior:** Builder methods return a new table widget; selection state is held separately.

- `Table(rows: list[Row], column_widths: list[Constraint] | None=None, header: Row | None=None, footer: Row | None=None)` — constructor
- `header(row: Row) -> Table` — Set the table header row.
- `footer(row: Row) -> Table` — Set the table footer row.
- `block(block: Block) -> Table` — Return a copy with the specified enclosing block.
- `column_widths(widths: list[Constraint]) -> Table` — Replace the column width constraints; alias of `widths`.
- `style(style: Style) -> Table` — Return a copy with the specified style.
- `highlight_style(style: Style) -> Table` — Set the style used for the selection highlight.
- `highlight_symbol(sym: str | Span | Line | Text) -> Table` — Set the symbol displayed with the selection.
- `column_spacing(n: int) -> Table` — Set the number of cells between columns.
- `rows(rows: list[Row]) -> Table` — Replace the rows of the table (`Table::rows`).
- `widths(widths: list[Constraint]) -> Table` — Set the column width constraints (`Table::widths`).
- `row_highlight_style(style: Style) -> Table` — Set the style of the selected row (`Table::row_highlight_style`).
- `column_highlight_style(style: Style) -> Table` — Set the style of the selected column (`Table::column_highlight_style`).
- `cell_highlight_style(style: Style) -> Table` — Set the style of the selected cell (`Table::cell_highlight_style`).
- `highlight_spacing(spacing: HighlightSpacing) -> Table` — Set when the highlight-symbol column is allocated (`Table::highlight_spacing`).
- `flex(flex: Flex) -> Table` — Set how extra horizontal space is distributed among the columns (`Table::flex`).

## `TableState`

Mutable selection state for a `Table`.

**Behavior:** Selection and scroll methods mutate state; `with_*` methods return copies. Rows, columns, and cells have separate selection accessors.

- `TableState()` — constructor
- `offset: int` — read/write property.
- `select(index: int | None=None) -> None` — Select a row index, or clear row selection with `None`.
- `select_next() -> None` — Move the selection to the next item; mutates the state.
- `select_previous() -> None` — Move the selection to the previous item; mutates the state.
- `select_first() -> None` — Move the selection to the first item; mutates the state.
- `select_last() -> None` — Move the selection to the last item; mutates the state.
- `selected: int | None` — read/write property.
- `selected_column: int | None` — read/write property. Index of the selected column (`TableState::selected_column`).
- `selected_cell: tuple[int, int] | None` — read-only property. Indexes of the selected cell as `(row, column)`, or `None` (`TableState::selected_cell`).
- `with_offset(offset: int) -> TableState` — Return a copy of this state with the row offset set (`TableState::with_offset`).
- `with_selected(index: int | None=None) -> TableState` — Return a copy of this state with the selected row set (`TableState::with_selected`). Pass `None` to clear it.
- `with_selected_column(index: int | None=None) -> TableState` — Return a copy of this state with the selected column set (`TableState::with_selected_column`). Pass `None` to clear it.
- `with_selected_cell(indexes: tuple[int, int] | None=None) -> TableState` — Return a copy of this state with the selected cell set (`TableState::with_selected_cell`).
- `select_column(index: int | None=None) -> None` — Select a column, or clear the column selection with `None` (`TableState::select_column`).
- `select_cell(indexes: tuple[int, int] | None=None) -> None` — Select a `(row, column)` cell; `None` clears both selections and resets the row offset.
- `select_next_column() -> None` — Select the next column or the first one (`TableState::select_next_column`).
- `select_previous_column() -> None` — Select the previous column or the last one (`TableState::select_previous_column`).
- `select_first_column() -> None` — Select the first column (`TableState::select_first_column`).
- `select_last_column() -> None` — Select the last column (`TableState::select_last_column`).
- `scroll_down_by(amount: int) -> None` — Scroll the selected row down by `amount` (`TableState::scroll_down_by`).
- `scroll_up_by(amount: int) -> None` — Scroll the selected row up by `amount` (`TableState::scroll_up_by`).
- `scroll_right_by(amount: int) -> None` — Scroll the selected column right by `amount` (`TableState::scroll_right_by`).
- `scroll_left_by(amount: int) -> None` — Scroll the selected column left by `amount` (`TableState::scroll_left_by`).

## `Row`

A row of cells in a table.

**Behavior:** Builder methods return a new row.

- `Row(cells: list[Cell])` — constructor
- `from_strings(texts: list[str]) -> Row` — static; Create a row with one cell for each string.
- `style(style: Style) -> Row` — Return a copy with the specified style.
- `height(height: int) -> Row` — Set the content height in terminal rows.
- `cells(cells: list[Cell]) -> Row` — Replace the cells of the row (`Row::cells`).
- `top_margin(margin: int) -> Row` — Blank lines inserted before the row (`Row::top_margin`). Default `0`.
- `bottom_margin(margin: int) -> Row` — Blank lines inserted after the row (`Row::bottom_margin`). Default `0`.
- `height_with_margin() -> int` — Total height of the row including both margins (`Row::height_with_margin`).

## `Cell`

A single styled cell in a table row.

**Behavior:** Builder methods return a new cell.

- `Cell(text: str, style: Style | None=None)` — constructor
- `style(style: Style) -> Cell` — Return a copy with the specified style.
- `content(content: Text | str) -> Cell` — Replace the cell content (`Cell::content`).
- `column_span(column_span: int) -> Cell` — Number of table columns this cell spans (`Cell::column_span`).

## `HighlightSpacing`

When to allocate the column reserved for the highlight symbol.

- `Always: HighlightSpacing` — class attribute.
- `WhenSelected: HighlightSpacing` — class attribute.
- `Never: HighlightSpacing` — class attribute.
- `should_add(has_selection: bool) -> bool` — Whether the selection column should be allocated.
- `__repr__() -> str` — Return repr(self).

## `Tabs`

A tab bar widget.

**Behavior:** Builder methods return new tabs. `divider` accepts at most one styled span.

- `Tabs(titles: Iterable[str | Span | Line | Text])` — constructor
- `select(index: int | None) -> Tabs` — Select a tab index, or deselect with `None`.
- `block(block: Block) -> Tabs` — Return a copy with the specified enclosing block.
- `style(style: Style) -> Tabs` — Return a copy with the specified style.
- `highlight_style(style: Style) -> Tabs` — Set the style used for the selection highlight.
- `divider(d: str | Span | Line | Text) -> Tabs` — Set the divider between tabs; it may contain at most one styled span.
- `padding(left: str | Span | Line | Text, right: str | Span | Line | Text) -> Tabs` — Set the text drawn to the left and right of each tab title.
- `titles(titles: Iterable[str | Span | Line | Text]) -> Tabs` — Replace the tab titles.
- `padding_left(left: str | Span | Line | Text) -> Tabs` — Set the padding drawn on the left of each tab.
- `padding_right(right: str | Span | Line | Text) -> Tabs` — Set the padding drawn on the right of each tab.

## `Gauge`

A filled progress bar spanning the full area.

**Behavior:** Builder methods return a new gauge. Accepted `percent` values above 100 are clamped at 100; `ratio` is clamped to 0–1 and NaN raises `ValueError`. `label` accepts at most one styled span.

- `Gauge()` — constructor
- `block(block: Block) -> Gauge` — Return a copy with the specified enclosing block.
- `percent(pct: int) -> Gauge` — Set progress in percent; accepted values above 100 are clamped.
- `ratio(ratio: float) -> Gauge` — Set progress as a ratio, clamped to 0–1; NaN raises `ValueError`.
- `style(style: Style) -> Gauge` — Return a copy with the specified style.
- `gauge_style(style: Style) -> Gauge` — Set the style used for the progress indicator.
- `label(label: str | Span | Line | Text) -> Gauge` — Set the displayed label.
- `use_unicode(v: bool) -> Gauge` — Enable or disable Unicode block symbols for finer progress.

## `LineGauge`

A thin single-line progress indicator.

**Behavior:** Builder methods return a new gauge. `ratio` is clamped to 0–1; NaN raises `ValueError`.

- `LineGauge()` — constructor
- `block(block: Block) -> LineGauge` — Return a copy with the specified enclosing block.
- `ratio(ratio: float) -> LineGauge` — Set progress as a ratio, clamped to 0–1; NaN raises `ValueError`.
- `percent(pct: int) -> LineGauge` — Set progress in percent; accepted values above 100 are clamped.
- `style(style: Style) -> LineGauge` — Return a copy with the specified style.
- `gauge_style(style: Style) -> LineGauge` — Set the style used for the progress indicator.
- `label(label: str | Span | Line | Text) -> LineGauge` — Set the displayed label.
- `line_set(name: str | LineSet) -> LineGauge` — Set both symbols from a `LineSet` or a string: `double` and `thick` select those sets; other strings select the normal set.
- `filled_symbol(symbol: str) -> LineGauge` — Symbol used for the filled part of the gauge.
- `unfilled_symbol(symbol: str) -> LineGauge` — Symbol used for the unfilled part of the gauge.
- `filled_style(style: Style) -> LineGauge` — Style of the filled part of the gauge.
- `unfilled_style(style: Style) -> LineGauge` — Style of the unfilled part of the gauge.

## `BarChart`

A vertical or horizontal bar chart.

**Behavior:** Builder methods return a new chart.

- `BarChart(bars: list[Bar] | None=None)` — constructor
- `data(group: BarGroup) -> BarChart` — Append a non-empty bar group; an empty group is ignored.
- `block(block: Block) -> BarChart` — Return a copy with the specified enclosing block.
- `bar_width(w: int) -> BarChart` — Set the width of each bar in terminal cells.
- `bar_gap(g: int) -> BarChart` — Set the gap between bars in terminal cells.
- `group_gap(g: int) -> BarChart` — Set the gap between groups in terminal cells.
- `max(m: int) -> BarChart` — Set the maximum value used to scale the data.
- `style(s: Style) -> BarChart` — Return a copy with the specified style.
- `bar_style(s: Style) -> BarChart` — Set the style used for bars.
- `value_style(s: Style) -> BarChart` — Set the style used for displayed values.
- `label_style(s: Style) -> BarChart` — Set the style used for labels.
- `vertical(bars: list[Bar]) -> BarChart` — static; One group of bars rendered vertically (upstream `BarChart::vertical`).
- `horizontal(bars: list[Bar]) -> BarChart` — static; One group of bars rendered horizontally (upstream `BarChart::horizontal`).
- `grouped(groups: list[BarGroup]) -> BarChart` — static; A chart made of pre-built `BarGroup`s (upstream `BarChart::grouped`).
- `direction(direction: Direction) -> BarChart` — Set the rendering direction.
- `bar_set(bar_set: BarSet) -> BarChart` — Set of bar symbols used to draw the bars (e.g. `BAR_THREE_LEVELS`).

## `BarGroup`

A labelled group of bars.

**Behavior:** Builder methods return a new group.

- `BarGroup(bars: list[Bar], label: str | Span | Line | Text | None=None)` — constructor
- `with_label(label: str | Span | Line | Text, bars: list[Bar]) -> BarGroup` — static; Create a labelled group (upstream `BarGroup::with_label`).
- `label(label: str | Span | Line | Text) -> BarGroup` — Set the group label.
- `bars(bars: list[Bar]) -> BarGroup` — Replace the bars of the group.
- `max() -> int | None` — Highest bar value in this group (`None` for an empty group).

## `Bar`

A single bar in a bar chart.

**Behavior:** Builder methods return a new bar.

- `Bar(value: int, label: str | Span | Line | Text | None=None)` — constructor
- `style(style: Style) -> Bar` — Return a copy with the specified style.
- `value_style(style: Style) -> Bar` — Set the style used for displayed values.
- `text_value(tv: str) -> Bar` — Set the displayed value text without changing the numeric value.
- `with_label(label: str | Span | Line | Text, value: int) -> Bar` — static; Create a bar with a label (upstream `Bar::with_label`).
- `value(value: int) -> Bar` — Set the value displayed inside the bar.
- `label(label: str | Span | Line | Text) -> Bar` — Set the label drawn under (or inside) the bar.

## `Sparkline`

A compact single-row sparkline chart.

**Behavior:** Builder methods return a new sparkline.

- `Sparkline()` — constructor
- `block(block: Block) -> Sparkline` — Return a copy with the specified enclosing block.
- `max(m: int) -> Sparkline` — Set the maximum value used to scale the data.
- `style(style: Style) -> Sparkline` — Return a copy with the specified style.
- `data(data: Iterable[int | None | SparklineBar]) -> Sparkline` — Set the data: a sequence of `int`, `None` (absent) or `SparklineBar`.
- `absent_value_style(style: Style) -> Sparkline` — Style used for absent (`None`) values.
- `absent_value_symbol(symbol: str) -> Sparkline` — Symbol used for absent (`None`) values (default: `SHADE_EMPTY`).
- `bar_set(bar_set: BarSet) -> Sparkline` — Set of bar symbols used to draw the sparkline (e.g. `BAR_NINE_LEVELS`).
- `direction(direction: RenderDirection) -> Sparkline` — Render direction, either `RenderDirection.LeftToRight` (default) or `RenderDirection.RightToLeft`.

## `SparklineBar`

One bar of a `Sparkline`.

- `SparklineBar(value: int | None=None, style: Style | None=None)` — constructor
- `absent() -> SparklineBar` — static; An absent bar (equivalent to `SparklineBar(None)`).
- `style(style: Style) -> SparklineBar` — Set the style of this bar (patched on top of the sparkline style).
- `value: int | None` — read-only property. The value of the bar, or `None` when the bar is absent.
- `__repr__() -> str` — Return repr(self).

## `RenderDirection`

Direction in which a `Sparkline` is rendered.

- `LeftToRight: RenderDirection` — class attribute.
- `RightToLeft: RenderDirection` — class attribute.
- `__repr__() -> str` — Return repr(self).
- `__str__() -> str` — Return str(self).

## `Scrollbar`

A scroll indicator widget.

**Behavior:** Builder methods return a new scrollbar. Default orientation is `VerticalRight`. A scrollbar is rendered with `ScrollbarState`.

- `Scrollbar(orientation: ScrollbarOrientation | None=None)` — constructor
- `orientation(o: ScrollbarOrientation) -> Scrollbar` — Set orientation and restore visible symbols to its defaults; explicitly hidden parts remain hidden.
- `thumb_style(st: Style) -> Scrollbar` — Return a scrollbar with the specified thumb style.
- `track_style(st: Style) -> Scrollbar` — Return a scrollbar with the specified track style.
- `begin_style(st: Style) -> Scrollbar` — Return a scrollbar with the specified begin-symbol style.
- `end_style(st: Style) -> Scrollbar` — Return a scrollbar with the specified end-symbol style.
- `orientation_and_symbol(o: ScrollbarOrientation, symbols: ScrollbarSet) -> Scrollbar` — Set the orientation and the symbols for every part at once.
- `thumb_symbol(symbol: str) -> Scrollbar` — Set the thumb symbol.
- `track_symbol(symbol: str | None=None) -> Scrollbar` — Set the track symbol (`None` hides the track).
- `begin_symbol(symbol: str | None=None) -> Scrollbar` — Set the begin symbol (`None` hides it).
- `end_symbol(symbol: str | None=None) -> Scrollbar` — Set the end symbol (`None` hides it).
- `symbols(symbols: ScrollbarSet) -> Scrollbar` — Apply a whole symbol set (e.g. `SCROLLBAR_DOUBLE_VERTICAL`).
- `style(style: Style) -> Scrollbar` — Apply one style to the track, thumb, begin and end parts.

## `ScrollbarState`

Mutable scroll position state.

**Behavior:** `content_length`, `position`, and `viewport_content_length` return copies; scroll and navigation methods mutate the current state. A viewport content length of zero uses the rendered track length.

- `ScrollbarState()` — constructor
- `content_length(n: int) -> ScrollbarState` — Set the total length of the scrollable content (builder style).
- `position(p: int) -> ScrollbarState` — Set the scroll position (builder style — returns new state).
- `scroll_next() -> None` — Legacy alias for `next`.
- `scroll_prev() -> None` — Legacy alias for `prev`.
- `first() -> None` — Jump to the start of the content.
- `last() -> None` — Jump to the end of the content.
- `viewport_content_length(n: int) -> ScrollbarState` — Set the length of the content visible in the viewport (builder style).
- `prev() -> None` — Decrement the position by one (never below zero).
- `next() -> None` — Increment the position by one (never past the content length).
- `scroll(delta: ScrollDirection | int) -> None` — Scroll one step in the given direction.
- `get_position() -> int` — Current scroll position.

## `ScrollbarOrientation`

Orientation of a scrollbar.

- `VerticalRight: ScrollbarOrientation` — class attribute.
- `VerticalLeft: ScrollbarOrientation` — class attribute.
- `HorizontalBottom: ScrollbarOrientation` — class attribute.
- `HorizontalTop: ScrollbarOrientation` — class attribute.
- `is_vertical() -> bool` — `True` for `VerticalRight` / `VerticalLeft`.
- `is_horizontal() -> bool` — `True` for `HorizontalBottom` / `HorizontalTop`.

## `ScrollDirection`

Direction of a scroll, used by `ScrollbarState.scroll` and scroll helpers.

- `Forward: ScrollDirection` — class attribute.
- `Backward: ScrollDirection` — class attribute.
- `__repr__() -> str` — Return repr(self).
- `__str__() -> str` — Return str(self).
