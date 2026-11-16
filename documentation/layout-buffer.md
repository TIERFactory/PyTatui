# Layout and buffers

[Index](README.md) · [Behavior and limits](behavior.md)

## `Rect`

A rectangular region on the terminal screen.

- `ZERO: Rect` — class attribute.
- `MIN: Rect` — class attribute.
- `MAX: Rect` — class attribute.
- `Rect(x: int, y: int, width: int, height: int)` — constructor
- `x: int` — read-only property.
- `y: int` — read-only property.
- `width: int` — read-only property.
- `height: int` — read-only property.
- `right: int` — read-only property.
- `bottom: int` — read-only property.
- `left: int` — read-only property.
- `top: int` — read-only property.
- `area() -> int` — Return the rectangle's width multiplied by its height, in cells.
- `is_empty() -> bool` — Return whether the rectangle has zero area.
- `inner(horizontal: int | Margin | None=None, vertical: int | None=None, *, margin: Margin | None=None) -> Rect` — Shrink by a `Margin`, or by separate horizontal and vertical amounts.
- `intersection(other: Rect) -> Rect | None` — Return the overlapping rectangle, or `None` if there is no overlap.
- `intersection_rect(other: Rect) -> Rect` — Return the upstream intersection, including its empty geometry.
- `union(other: Rect) -> Rect` — Return the smallest rectangle covering both rectangles.
- `outer(margin: Margin) -> Rect` — Return the rect grown by `margin` on every side.
- `offset(offset: Offset) -> Rect` — Move the rect by `offset` without changing its size.
- `resize(size: Size) -> Rect` — Resize the rect to `size`, keeping the top-left corner.
- `intersects(other: Rect) -> bool` — True when this rect and `other` overlap.
- `clamp(other: Rect) -> Rect` — Move/resize this rect so that it fits inside `other`.
- `rows() -> list[Rect]` — One `Rect` of height 1 per row, top to bottom.
- `columns() -> list[Rect]` — One `Rect` of width 1 per column, left to right.
- `positions() -> list[Position]` — Every cell position within the rect, in row-major order.
- `iter_rows() -> Rows` — Iterate over rows without first allocating a list.
- `iter_columns() -> Columns` — Iterate over columns without first allocating a list.
- `iter_positions() -> Positions` — Iterate over positions without first allocating a list.
- `as_position() -> Position` — The top-left corner of the rect as a `Position`.
- `as_size() -> Size` — The size of the rect as a `Size`.
- `centered_horizontally(constraint: Constraint | int) -> Rect` — Center a rect of the given width / constraint inside this rect.
- `centered_vertically(constraint: Constraint | int) -> Rect` — Center a rect of the given height / constraint inside this rect.
- `centered(horizontal_constraint: Constraint | int, vertical_constraint: Constraint | int) -> Rect` — Center a rect horizontally and vertically inside this rect.
- `layout_vec(layout: Layout) -> list[Rect]` — Split this rect using `layout` and return the resulting rects.
- `indent_x(offset: int) -> Rect` — Shift the rect right by `offset` and shrink its width by the same amount.
- `contains(other: Rect | Position) -> bool` — Test whether `other` is inside this rect.
- `__add__(offset: Offset, /) -> Rect` — Return self+value.
- `__radd__(offset: Offset, /) -> Rect` — Return value+self.
- `__sub__(offset: Offset, /) -> Rect` — Return self-value.

## `Constraint`

A sizing rule for layout children.

**Behavior:** Solver priorities are `min`, `max`, `length`, `percentage`, `ratio`, then `fill`. Percentages and ratios apply to the whole available space, not just the remainder.

- `kind: str` — read-only property. The constraint variant, in lowercase.
- `value: int | tuple[int, int]` — read-only property. The amount, or `(numerator, denominator)` for a ratio.
- `length(n: int) -> Constraint` — static; Request a fixed length in cells.
- `percentage(pct: int) -> Constraint` — static; Request a percentage of the available length.
- `fill(n: int) -> Constraint` — static; Share excess space in proportion to this fill weight.
- `min(n: int) -> Constraint` — static; Request at least this many cells.
- `max(n: int) -> Constraint` — static; Request at most this many cells.
- `ratio(num: int, den: int) -> Constraint` — static; Request the given numerator/denominator fraction of the available length.
- `apply(length: int) -> int` — Resolve one constraint against `length`; unlike layout `fill`, this treats fill as a length. A zero ratio denominator is treated as one.
- `from_lengths(lengths: list[int]) -> list[Constraint]` — static; Build a list of `Constraint.length` values.
- `from_ratios(ratios: list[tuple[int, int]]) -> list[Constraint]` — static; Build a list of `Constraint.ratio` values from `(numerator, denominator)` pairs.
- `from_percentages(percentages: list[int]) -> list[Constraint]` — static; Build a list of `Constraint.percentage` values.
- `from_maxes(maxes: list[int]) -> list[Constraint]` — static; Build a list of `Constraint.max` values.
- `from_mins(mins: list[int]) -> list[Constraint]` — static; Build a list of `Constraint.min` values.
- `from_fills(proportional_factors: list[int]) -> list[Constraint]` — static; Build a list of `Constraint.fill` values.

## `Direction`

Split axis for a Layout.

- `Horizontal: Direction` — class attribute.
- `Vertical: Direction` — class attribute.
- `perpendicular() -> Direction` — The perpendicular direction: `Horizontal` -> `Vertical` and vice versa.

## `Alignment`

Horizontal alignment for text and widgets.

- `Left: Alignment` — class attribute.
- `Center: Alignment` — class attribute.
- `Right: Alignment` — class attribute.

## `HorizontalAlignment`

Horizontal content alignment (ratatui 0.30 name for `Alignment`).

- `Left: HorizontalAlignment` — class attribute.
- `Center: HorizontalAlignment` — class attribute.
- `Right: HorizontalAlignment` — class attribute.
- `__repr__() -> str` — Return repr(self).

## `VerticalAlignment`

Vertical content alignment.

- `Top: VerticalAlignment` — class attribute.
- `Center: VerticalAlignment` — class attribute.
- `Bottom: VerticalAlignment` — class attribute.
- `__repr__() -> str` — Return repr(self).

## `Layout`

A layout engine that splits a `Rect` into child `Rect`s.

**Behavior:** Builder methods return new layouts. An integer constraint is treated as `Constraint.length`; the default direction is vertical.

- `Layout(direction: Direction | None=None, constraints: Iterable[Constraint | int] | None=None)` — constructor
- `constraints(constraints: Iterable[Constraint | int]) -> Layout` — Replace constraints; plain integers represent fixed lengths.
- `direction(direction: Direction) -> Layout` — Set the split direction.
- `margin(margin: int | Margin) -> Layout` — Set both margins using an int, or set them separately with a `Margin`.
- `flex_mode(mode: str) -> Layout` — Set `legacy`, `start`, `end`, `center`, `space_between`, `space_evenly`, or `space_around`; unrecognized strings use `start`.
- `split(area: Rect) -> list[Rect]` — Split `area` and return a list of `Rect` — one per constraint.
- `vertical(constraints: Iterable[Constraint | int]) -> Layout` — static; Create a vertical layout with the given constraints.
- `horizontal(constraints: Iterable[Constraint | int]) -> Layout` — static; Create a horizontal layout with the given constraints.
- `horizontal_margin(horizontal: int) -> Layout` — Set the horizontal margin (overrides `margin` for the left/right sides).
- `vertical_margin(vertical: int) -> Layout` — Set the vertical margin (overrides `margin` for the top/bottom sides).
- `spacing(spacing: int | Spacing) -> Layout` — Set a gap (positive), overlap (negative), or `Spacing`. Magnitude above 32767 raises `ValueError`.
- `flex(flex: Flex) -> Layout` — Set how excess space is distributed (`Flex`).
- `split_with_spacers(area: Rect) -> tuple[list[Rect], list[Rect]]` — Split `area` and return `(areas, spacers)` as two lists of `Rect`.

## `Flex`

Flex justification mode for a `Layout`.

- `Legacy: Flex` — class attribute.
- `Start: Flex` — class attribute.
- `End: Flex` — class attribute.
- `Center: Flex` — class attribute.
- `SpaceBetween: Flex` — class attribute.
- `SpaceEvenly: Flex` — class attribute.
- `SpaceAround: Flex` — class attribute.
- `__repr__() -> str` — Return repr(self).

## `Margin`

Spacing around a rectangular area.

- `Margin(horizontal: int, vertical: int)` — constructor
- `horizontal: int` — read-only property. Spacing applied to the left and right sides.
- `vertical: int` — read-only property. Spacing applied to the top and bottom sides.
- `__repr__() -> str` — Return repr(self).
- `__eq__(other: object, /) -> bool` — Return self==value.

## `Offset`

A relative movement of a `Rect` (positive x/y move right/down).

- `ZERO: Offset` — class attribute.
- `MIN: Offset` — class attribute.
- `MAX: Offset` — class attribute.
- `Offset(x: int, y: int)` — constructor
- `x: int` — read-only property. Horizontal movement (positive moves right).
- `y: int` — read-only property. Vertical movement (positive moves down).
- `__repr__() -> str` — Return repr(self).
- `__eq__(other: object, /) -> bool` — Return self==value.
- `__neg__() -> Offset` — -self

## `Position`

A point in the terminal coordinate system (origin is the top-left corner).

- `ORIGIN: Position` — class attribute.
- `MIN: Position` — class attribute.
- `MAX: Position` — class attribute.
- `Position(x: int, y: int)` — constructor
- `x: int` — read-only property. The x coordinate (column).
- `y: int` — read-only property. The y coordinate (row).
- `offset(offset: Offset) -> Position` — Move the position by `offset`, clamping to the `u16` range.
- `__repr__() -> str` — Return repr(self).
- `__eq__(other: object, /) -> bool` — Return self==value.
- `__add__(offset: Offset, /) -> Position` — Return self+value.
- `__radd__(offset: Offset, /) -> Position` — Return value+self.
- `__sub__(offset: Offset, /) -> Position` — Return self-value.

## `Size`

A width/height pair in terminal cells.

- `ZERO: Size` — class attribute.
- `MIN: Size` — class attribute.
- `MAX: Size` — class attribute.
- `Size(width: int, height: int)` — constructor
- `zero() -> Size` — static; The zero size.
- `width: int` — read-only property. The width in columns.
- `height: int` — read-only property. The height in rows.
- `area() -> int` — Total number of cells covered by this size.
- `__repr__() -> str` — Return repr(self).
- `__eq__(other: object, /) -> bool` — Return self==value.

## `Spacing`

Spacing between layout segments: positive (`space`) or negative (`overlap`).

- `space(n: int) -> Spacing` — static; Positive spacing between segments.
- `overlap(n: int) -> Spacing` — static; Negative spacing: segments overlap by `n` cells.
- `value: int` — read-only property. The spacing amount (always positive; see `is_overlap`).
- `is_space() -> bool` — True for positive spacing.
- `is_overlap() -> bool` — True for negative (overlapping) spacing.
- `__repr__() -> str` — Return repr(self).
- `__eq__(other: object, /) -> bool` — Return self==value.

## `Columns`

Lazy iterator yielding one `Rect` of width 1 per column.

- `Columns(rect: Rect)` — constructor
- `to_list() -> list[Rect]` — Collect every column, independent of the current iterator position.
- `__len__() -> int` — Return len(self).
- `__iter__() -> Columns` — Implement iter(self).
- `__next__() -> Rect` — Implement next(self).
- `__repr__() -> str` — Return repr(self).

## `Positions`

Lazy iterator yielding every cell `Position` in a rectangle.

- `Positions(rect: Rect)` — constructor
- `to_list() -> list[Position]` — Collect every position, independent of the current iterator position.
- `__len__() -> int` — Return len(self).
- `__iter__() -> Positions` — Implement iter(self).
- `__next__() -> Position` — Implement next(self).
- `__repr__() -> str` — Return repr(self).

## `Rows`

Lazy iterator yielding one `Rect` of height 1 per row.

- `Rows(rect: Rect)` — constructor
- `to_list() -> list[Rect]` — Collect every row, independent of the current iterator position.
- `__len__() -> int` — Return len(self).
- `__iter__() -> Rows` — Implement iter(self).
- `__next__() -> Rect` — Implement next(self).
- `__repr__() -> str` — Return repr(self).

## `Buffer`

An in-memory grid of styled cells used as ratatui's render target.

**Behavior:** `get`, `get_mut`, `cell_mut`, and `content` expose detached cells. Commit edits with `set_cell` or the appropriate edit method. Dimensions and coordinates are terminal cells.

- `Buffer(area: Rect)` — constructor
- `area: Rect` — read-only property. The area this buffer covers.
- `set_string(x: int, y: int, text: str, style: Style | None=None) -> None` — Write a plain string at `(x, y)` using an optional style.
- `set_span(x: int, y: int, span: Span, max_width: int | None=None) -> tuple[int, int]` — Write a styled span at `(x, y)`, returning the end coordinates.
- `get_string(x: int, y: int, width: int) -> str` — Read the text content of `width` cells starting at `(x, y)`. Read `width` symbols starting at `(x, y)`.
- `reset() -> None` — Reset all cells to blank.
- `merge(other: Buffer) -> None` — Merge `other` into `self` (all overlapping cells, including blanks, overwrite).
- `empty(area: Rect) -> Buffer` — static; Create a blank buffer covering `area` (same as `Buffer(area)`).
- `filled(area: Rect, symbol: str | BufferCell | None=None, *, cell: BufferCell | None=None) -> Buffer` — static; Create a buffer filled with a symbol or a complete `BufferCell`.
- `with_lines(first: object, second: object=None) -> Buffer` — static; Build a buffer from an iterable of lines (`str`, `Line` or `list[Span]`).
- `content() -> list[BufferCell]` — All cells of the buffer, row-major, as detached `BufferCell` copies.
- `cell(x: int, y: int) -> BufferCell | None` — The cell at `(x, y)`, or `None` when the coordinates are outside the buffer area.
- `cell_mut(x: int, y: int) -> BufferCell | None` — The cell at `(x, y)` as an editable copy, or `None` when outside the buffer area.
- `get(x: int, y: int) -> BufferCell` — Like `cell`, but raises `IndexError` when `(x, y)` is outside the area.
- `get_mut(x: int, y: int) -> BufferCell` — Like `get`, returning an editable copy. Write it back with `set_cell`.
- `set_cell(x: int, y: int, cell: BufferCell) -> None` — Write `cell` at `(x, y)`. Raises `IndexError` when outside the area.
- `edit_cell(x: int, y: int, edit: Callable[[BufferCell], object]) -> None` — Edit a detached cell and copy it back only if `edit(cell)` succeeds.
- `index_of(x: int, y: int) -> int` — The flat content index of the cell at `(x, y)`.
- `pos_of(index: int) -> tuple[int, int]` — The global `(x, y)` coordinates of the flat content index `index`.
- `set_stringn(x: int, y: int, text: str, width: int, style: Style | None=None) -> tuple[int, int]` — Write at most `width` columns of `text` at `(x, y)`.
- `set_line(x: int, y: int, line: object, max_width: int | None=None) -> tuple[int, int]` — Write a line at `(x, y)`.
- `set_style(area: Rect, style: Style) -> None` — Apply `style` to every cell in `area` (clipped to the buffer).
- `resize(area: Rect) -> None` — Resize the buffer so its area becomes `area`.
- `diff(other: Buffer) -> BufferDiff` — Collect the cells that changed between `self` and `other`.

## `BufferCell`

A single styled cell in a `Buffer` (ratatui's `buffer::Cell`).

**Behavior:** Cells retrieved from a buffer are detached copies; commit changes to the buffer.

- `BufferCell(symbol: str | None=None)` — constructor
- `symbol: str` — read-only property. The grapheme displayed in this cell (`" "` when unset).
- `set_symbol(symbol: str) -> BufferCell` — Set the displayed symbol (may be a multi-column grapheme cluster).
- `merge_symbol(symbol: str, strategy: str | MergeStrategy | None=None) -> BufferCell` — Merge `symbol` into the current symbol using the box-drawing merge strategy.
- `set_char(ch: str) -> BufferCell` — Set the symbol to a single character. Raises `ValueError` otherwise.
- `fg: Color` — read-only property. Foreground colour.
- `set_fg(color: Color) -> BufferCell` — Set the foreground colour.
- `bg: Color` — read-only property. Background colour.
- `set_bg(color: Color) -> BufferCell` — Set the background colour.
- `underline_color: Color` — read-only property. Underline colour.
- `modifier: Modifier` — read-only property. Text modifiers (bold, italic, …).
- `style() -> Style` — The cell's style (colours + modifiers).
- `set_style(style: Style) -> BufferCell` — Apply a style: set colours that are defined and add/remove modifiers.
- `skip: bool` — read-only property. Whether this cell is flagged with the legacy `skip` flag.
- `set_skip(skip: bool) -> BufferCell` — Set the legacy `skip` flag (prefer `set_diff_option` with `CellDiffOption.skip()`).
- `diff_option: CellDiffOption` — read-only property. How this cell participates in diffing.
- `set_diff_option(option: CellDiffOption) -> BufferCell` — Set how this cell participates in diffing.
- `cell_width() -> int` — Effective terminal width, including a forced diff width when present.
- `reset() -> None` — Reset the cell to a blank, unstyled state.
- `__eq__(other: object, /) -> bool` — Return self==value.

## `BufferDiff`

The changed cells between two `Buffer`s.

- `BufferDiff(prev: Buffer, next: Buffer)` — constructor
- `area: Rect` — read-only property. The diffed area (the union width, minimum height).
- `prev_buffer: Buffer` — read-only property. The previous buffer.
- `next_buffer: Buffer` — read-only property. The next (current) buffer.
- `changed_cells() -> list[tuple[int, int, BufferCell]]` — The changed cells as `(x, y, BufferCell)` tuples.
- `is_empty() -> bool` — `True` when no cell changed.
- `__len__() -> int` — Return len(self).
- `__iter__() -> object` — Implement iter(self).

## `CellDiffOption`

How a `BufferCell` participates when diffing two buffers.

- `none() -> CellDiffOption` — static; No special diff handling.
- `skip() -> CellDiffOption` — static; Skip this cell when diffing (do not emit it to the terminal).
- `always_update() -> CellDiffOption` — static; Always emit this cell, even when it compares equal to the previous one.
- `forced_width(width: int) -> CellDiffOption` — static; Pretend the symbol occupies `width` terminal columns regardless of its measured width. `width` must be non-zero.
- `variant: str` — read-only property. Name of the variant: `"none"`, `"skip"`, `"always_update"` or `"forced_width"`.
- `width: int | None` — read-only property. The forced width, or `None` for every other variant.
