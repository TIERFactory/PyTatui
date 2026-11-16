# Charts, canvas, and calendar

[Index](README.md) · [Behavior and limits](behavior.md)

## `Chart`

**Behavior:** Builder methods return a new chart.

- `Chart(datasets: list[Dataset])` — constructor
- `add_dataset(dataset: Dataset) -> Chart` — Append a dataset.
- `block(block: Block) -> Chart` — Return a copy with the specified enclosing block.
- `datasets(datasets: list[Dataset]) -> Chart` — Replace all datasets.
- `hidden_legend_constraints(width: Constraint, height: Constraint) -> Chart` — Set the width and height constraints used to decide when the legend is hidden.
- `legend_position(position: LegendPosition | None=None) -> Chart` — Set legend position, or hide the legend with `None`.
- `style(style: Style) -> Chart` — Return a copy with the specified style.
- `x_axis(axis: Axis) -> Chart` — Set the horizontal axis.
- `y_axis(axis: Axis) -> Chart` — Set the vertical axis.

## `Axis`

**Behavior:** Builder methods return a new axis.

- `Axis()` — constructor
- `title(title: str | Span | Line) -> Axis` — Set the axis title.
- `bounds(min: float, max: float) -> Axis` — Set the minimum and maximum axis values.
- `labels(labels: Iterable[str | Span | Line]) -> Axis` — Replace the axis labels.
- `style(style: Style) -> Axis` — Return a copy with the specified style.
- `labels_alignment(alignment: str | Alignment | HorizontalAlignment) -> Axis` — Set label alignment. Strings must be `left`, `center`, or `right`; invalid strings raise `ValueError`.

## `Dataset`

**Behavior:** Builder methods return a new dataset.

- `Dataset(data: list[tuple[float, float]])` — constructor
- `name(name: str | Span | Line) -> Dataset` — Set the dataset name shown in the legend.
- `data(data: list[tuple[float, float]]) -> Dataset` — Replace the dataset's `(x, y)` points.
- `marker(marker: Marker) -> Dataset` — Set the marker used to draw dataset points.
- `graph_type(graph_type: GraphType) -> Dataset` — Set the dataset's graph type.
- `style(style: Style) -> Dataset` — Return a copy with the specified style.
- `fill_to_y(fill_to_y: float) -> Dataset` — Y coordinate the area is filled to when `graph_type` is `GraphType.Area`.

## `GraphType`

- `Scatter: GraphType` — class attribute.
- `Line: GraphType` — class attribute.
- `Bar: GraphType` — class attribute.
- `Area: GraphType` — class attribute.

## `LegendPosition`

- `Top: LegendPosition` — class attribute.
- `TopRight: LegendPosition` — class attribute.
- `TopLeft: LegendPosition` — class attribute.
- `Left: LegendPosition` — class attribute.
- `Right: LegendPosition` — class attribute.
- `Bottom: LegendPosition` — class attribute.
- `BottomRight: LegendPosition` — class attribute.
- `BottomLeft: LegendPosition` — class attribute.

## `Marker`

- `Dot: Marker` — class attribute.
- `Block: Marker` — class attribute.
- `Bar: Marker` — class attribute.
- `Braille: Marker` — class attribute.
- `HalfBlock: Marker` — class attribute.
- `Quadrant: Marker` — class attribute.
- `Sextant: Marker` — class attribute.
- `Octant: Marker` — class attribute.
- `Custom(c: str) -> Marker` — static; A marker that paints every point with the given character.
- `custom(c: str) -> Marker` — static; Alias for `Marker.Custom(c)` following the snake_case constructor style.
- `custom_char: str | None` — read-only property. The custom character, or `None` for the predefined markers.

## `Canvas`

A drawable canvas: collect shapes, then render with `frame.render_widget`.

**Behavior:** Shape additions via `draw`/`draw_line`/`draw_point`/`draw_rect` mutate the canvas. `print` also appends a label. Configuration methods including `paint` return a new canvas. Callbacks are invoked during rendering and their exceptions propagate. The default marker is `Braille`; unset bounds are `[0, max(width, 1)]` and `[0, max(height, 1)]`.

- `Canvas(width: int, height: int)` — constructor
- `draw_line(x1: float, y1: float, x2: float, y2: float) -> None` — Append a white line between the two canvas coordinates; mutates the canvas.
- `draw_point(x: float, y: float) -> None` — Append a white point at the canvas coordinates; mutates the canvas.
- `draw_rect(x: float, y: float, w: float, h: float) -> None` — Append a white rectangle at the canvas coordinates; mutates the canvas.
- `clear() -> None` — Remove recorded shapes and labels; the paint callback remains configured.
- `len: int` — read-only property. Number of recorded shapes and labels; excludes the paint callback.
- `block(block: Block) -> Canvas` — Wrap the canvas in a `Block`.
- `x_bounds(bounds: Sequence[float]) -> Canvas` — Set the horizontal coordinate range; `bounds` must contain exactly two values.
- `y_bounds(bounds: Sequence[float]) -> Canvas` — Set the vertical coordinate range; `bounds` must contain exactly two values.
- `background_color(color: Color) -> Canvas` — Change the background colour of the entire canvas.
- `marker(marker: Marker) -> Canvas` — Change the marker (dot pattern) used to paint the shapes.
- `paint(callable: Callable[[Painter], None]) -> Canvas` — Set a Python callback invoked with a `Painter` on every render.
- `draw(shape: Circle | Rectangle | CanvasLine | FilledLine | Points | Label | Map | _CanvasShape | Callable[[Painter], object]) -> None` — Draw a built-in shape or a Python callable / object with `draw(painter)`. Custom shapes are called on every render.
- `print(x: float, y: float, text: str | Span | Line, style: Style | None=None) -> None` — Print a string, `Line`, or `Span` at `(x, y)`.

## `CanvasLine`

A line drawn on a `Canvas` (upstream `widgets::canvas::Line`).

- `CanvasLine(x1: float, y1: float, x2: float, y2: float, color: Color | None=None)` — constructor
- `x1: float` — read-only property. `x` of the starting point.
- `y1: float` — read-only property. `y` of the starting point.
- `x2: float` — read-only property. `x` of the ending point.
- `y2: float` — read-only property. `y` of the ending point.
- `color: Color` — read-only property. The colour of the line.
- `__repr__() -> str` — Return repr(self).

## `Circle`

A circle drawn on a `Canvas` (upstream `widgets::canvas::Circle`).

- `Circle(x: float, y: float, radius: float, color: Color | None=None)` — constructor
- `x: float` — read-only property. The `x` coordinate of the centre.
- `y: float` — read-only property. The `y` coordinate of the centre.
- `radius: float` — read-only property. The radius of the circle.
- `color: Color` — read-only property. The colour of the circle.
- `__repr__() -> str` — Return repr(self).

## `Rectangle`

A rectangle drawn on a `Canvas` (upstream `widgets::canvas::Rectangle`).

- `Rectangle(x: float, y: float, width: float, height: float, color: Color | None=None)` — constructor
- `x: float` — read-only property. The `x` position of the bottom-left corner.
- `y: float` — read-only property. The `y` position of the bottom-left corner.
- `width: float` — read-only property. The width of the rectangle.
- `height: float` — read-only property. The height of the rectangle.
- `color: Color` — read-only property. The colour of the rectangle.
- `__repr__() -> str` — Return repr(self).

## `Points`

A scatter of points drawn on a `Canvas` (upstream `widgets::canvas::Points`).

- `Points(coords: list[tuple[float, float]], color: Color | None=None)` — constructor
- `coords: list[tuple[float, float]]` — read-only property. The `(x, y)` coordinates to draw.
- `color: Color` — read-only property. The colour of the points.
- `__repr__() -> str` — Return repr(self).

## `FilledLine`

A filled line drawn on a `Canvas` (upstream `widgets::canvas::FilledLine`).

- `FilledLine(x1: float, y1: float, x2: float, y2: float, fill_to_y: float, color: Color | None=None)` — constructor
- `x1: float` — read-only property. `x` of the starting point.
- `y1: float` — read-only property. `y` of the starting point.
- `x2: float` — read-only property. `x` of the ending point.
- `y2: float` — read-only property. `y` of the ending point.
- `fill_to_y: float` — read-only property. The `y` coordinate the area is filled to.
- `color: Color` — read-only property. The colour of the line and the filled area.
- `__repr__() -> str` — Return repr(self).

## `Label`

A text label printed on a `Canvas` (upstream `widgets::canvas::Label`).

- `Label(x: float, y: float, text: str | Span | Line, style: Style | None=None)` — constructor
- `x: float` — read-only property. The `x` coordinate of the label.
- `y: float` — read-only property. The `y` coordinate of the label.
- `text: str` — read-only property. The label text as a string, without styling.
- `style: Style | None` — read-only property. The optional style of the label.
- `__repr__() -> str` — Return repr(self).

## `Painter`

Records canvas drawing operations; passed to `Canvas.paint` callables.

- `Painter(width: int, height: int, x_bounds: Sequence[float] | None=None, y_bounds: Sequence[float] | None=None, marker: Marker | None=None)` — constructor
- `get_point(x: float, y: float) -> tuple[int, int] | None` — Convert `(x, y)` canvas coordinates to a grid point.
- `paint(x: int, y: int, color: Color) -> None` — Paint a single cell of the grid (grid coordinates, not canvas coordinates).
- `bounds() -> tuple[list[float], list[float]]` — The canvas coordinate bounds as `(x_bounds, y_bounds)`.
- `width: int` — read-only property. Width of the canvas in terminal cells.
- `height: int` — read-only property. Height of the canvas in terminal cells.
- `draw(shape: Circle | Rectangle | CanvasLine | FilledLine | Points | Label | Map | _CanvasShape | Callable[[Painter], object]) -> None` — Draw a built-in shape, callable, or object with `draw(painter)`.
- `layer() -> None` — Save the current grid as a layer and start a new one.
- `marker(marker: Marker) -> None` — Change the marker used to paint shapes.
- `print(x: float, y: float, text: str | Span | Line, style: Style | None=None) -> None` — Print text on the canvas at `(x, y)` in canvas coordinates.
- `context() -> Context` — A `Context` view sharing this painter's operations.
- `__repr__() -> str` — Return repr(self).

## `Context`

Canvas drawing context (upstream `widgets::canvas::Context`).

- `Context(width: int, height: int, x_bounds: Sequence[float] | None=None, y_bounds: Sequence[float] | None=None, marker: Marker | None=None)` — constructor
- `width: int` — read-only property. Width of the canvas in terminal cells.
- `height: int` — read-only property. Height of the canvas in terminal cells.
- `x_bounds: list[float]` — read-only property. The canvas `x` bounds as `[left, right]`.
- `y_bounds: list[float]` — read-only property. The canvas `y` bounds as `[bottom, top]`.
- `marker(marker: Marker) -> None` — Change the marker used to paint shapes.
- `draw(shape: Circle | Rectangle | CanvasLine | FilledLine | Points | Label | Map | _CanvasShape | Callable[[Painter], object]) -> None` — Draw a built-in shape, callable, or object with `draw(painter)`.
- `layer() -> None` — Save the current grid as a layer and start a new one.
- `print(x: float, y: float, text: str | Span | Line, style: Style | None=None) -> None` — Print text on the canvas at `(x, y)` in canvas coordinates.
- `painter() -> Painter` — A `Painter` view sharing this context's operations.
- `__repr__() -> str` — Return repr(self).

## `Map`

A world map usable as a standalone widget or as a canvas shape.

**Behavior:** Builder methods return new maps. Default resolution is `Low` and default color is white.

- `Map(resolution: MapResolution | None=None, color: Color | None=None)` — constructor
- `resolution(resolution: MapResolution) -> Map` — Return a map with the specified resolution.
- `color(color: Color) -> Map` — Return a map with the specified color.

## `MapResolution`

Detail level of the world map.

- `Low: MapResolution` — class attribute.
- `High: MapResolution` — class attribute.

## `Monthly`

Monthly calendar widget.

**Behavior:** A store remains live between renders and is snapshotted once per render. A callable or object with `get_style(date)` may supply date styles.

- `Monthly(display_date: CalendarDate, events: CalendarEventStore | Callable[[CalendarDate], Style | None] | _DateStyler)` — constructor
- `block(block: Block) -> Monthly` — Wrap the calendar in a `Block`.
- `default_style(style: Style) -> Monthly` — Set the default style applied to all un-styled days.
- `show_surrounding(style: Style) -> Monthly` — Show dates from the preceding/following months in `style`. Pass `Style()` (default) to show them unstyled.
- `show_month_header(style: Style) -> Monthly` — Show the month/year header line in `style`.
- `show_weekdays_header(style: Style) -> Monthly` — Show the weekday abbreviations header (Su Mo Tu …) in `style`.
- `width() -> int` — Width in columns needed to render the calendar (accounts for the block).
- `height() -> int` — Height in lines needed to render the calendar (accounts for the block).

## `CalendarDate`

A calendar date (year, month, day) used with the Monthly calendar widget.

**Behavior:** `today` uses UTC; `today_local` uses local time with UTC fallback.

- `from_ymd(year: int, month: int, day: int) -> CalendarDate` — static; Construct a date from year, month (1-12), and day.
- `today() -> CalendarDate` — static; Today's date in UTC.
- `today_local() -> CalendarDate` — static; Today's local date, falling back to UTC when the local offset is unavailable.
- `year: int` — read-only property. Year component.
- `month: int` — read-only property. Month component (1-12).
- `day: int` — read-only property. Day component.

## `CalendarEventStore`

A store for calendar events: maps dates to display styles.

**Behavior:** `add_today` uses UTC; `add_today_local` uses local time. `today` and `today_highlighted` use local time; `today_utc` is explicit.

- `CalendarEventStore()` — constructor
- `add(date: CalendarDate, style: Style) -> None` — Mark a date with a style.
- `add_today(style: Style) -> None` — Highlight today's date with the given style.
- `add_today_local(style: Style) -> None` — Highlight today's local date, falling back to UTC if necessary.
- `remove(date: CalendarDate) -> bool` — Remove an event, returning whether the date was present.
- `clear() -> None` — Remove every event.
- `items() -> list[tuple[CalendarDate, Style]]` — List event dates and styles in date order.
- `__len__() -> int` — Return len(self).
- `today_highlighted(style: Style) -> CalendarEventStore` — static; Return a new store with today highlighted in the given style.
- `today(style: Style) -> CalendarEventStore` — static; Return a new store with today's date styled.
- `today_utc(style: Style) -> CalendarEventStore` — static; Return a new store with today's UTC date styled.
- `get_style(date: CalendarDate) -> Style` — Style configured for `date`, or the default style when it has no event.
