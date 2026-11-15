import pytest
from pytatui import (
    Alignment,
    Axis,
    CalendarDate,
    CalendarEventStore,
    Canvas,
    Chart,
    Color,
    Dataset,
    HorizontalAlignment,
    Label,
    Line,
    Map,
    MapResolution,
    Marker,
    Monthly,
    Points,
    Span,
    Style,
)
from pytatui import (
    TestBackend as MemoryBackend,
)


def render(backend, widget):
    backend.draw(lambda frame: frame.render_widget(widget, frame.area))
    return backend.buffer


def colored_cell(buffer, width, height, symbol, color):
    return any(
        (cell := buffer.get(x, y)).symbol == symbol and cell.fg == color
        for y in range(height)
        for x in range(width)
    )


def test_map_can_be_composed_and_keeps_standalone_api():
    world = Map(MapResolution.High, Color.red()).resolution(MapResolution.Low)
    canvas = Canvas(60, 20).x_bounds((-180, 180)).y_bounds((-90, 90)).marker(Marker.Dot)
    canvas.draw(world)
    canvas.draw(Points([(180, 90)], Color.blue()))

    backend = MemoryBackend(60, 20)
    buffer = render(backend, canvas)
    assert buffer.get(59, 0).fg == Color.blue()
    assert any(buffer.get(x, y).fg == Color.red() for y in range(20) for x in range(60))

    buffer = render(backend, world.color(Color.green()))
    assert any(buffer.get(x, y).fg == Color.green() for y in range(20) for x in range(60))

    callback_canvas = (
        Canvas(60, 20)
        .x_bounds((-180, 180))
        .y_bounds((-90, 90))
        .marker(Marker.Dot)
        .paint(lambda painter: painter.draw(world))
    )
    buffer = render(backend, callback_canvas)
    assert any(buffer.get(x, y).fg == Color.red() for y in range(20) for x in range(60))


def test_canvas_text_preserves_line_and_span_styles_in_all_print_paths():
    red = Style().fg(Color.red())
    blue = Style().fg(Color.blue())
    green = Style().fg(Color.green())
    label = Label(0, 2, Span("C", green))
    assert label.text == "C"
    assert Label(0, 0, "first\nsecond").text == "first\nsecond"

    canvas = Canvas(16, 4).x_bounds((0, 15)).y_bounds((0, 3))
    canvas.print(0, 3, Line([Span("A", red), Span("B", blue)]), Style().bg(Color.white()))
    canvas.draw(label)

    def paint(painter):
        painter.print(0, 1, Span("D", red))
        painter.context().print(0, 0, Line([Span("E", blue)]))

    canvas = canvas.paint(paint)
    buffer = render(MemoryBackend(16, 4), canvas)
    assert buffer.get(0, 0).fg == Color.red()
    assert buffer.get(1, 0).fg == Color.blue()
    assert buffer.get(0, 0).bg == Color.white()
    assert buffer.get(0, 1).fg == Color.green()
    assert buffer.get(0, 2).fg == Color.red()
    assert buffer.get(0, 3).fg == Color.blue()


def test_python_shapes_are_live_and_use_a_shared_painter():
    state = {"color": Color.red()}

    class Shape:
        def draw(self, painter):
            point = painter.get_point(2, 2)
            assert point == (2, 2)
            painter.paint(*point, state["color"])
            painter.context().draw(lambda nested: nested.paint(0, 0, Color.blue()))

    canvas = Canvas(5, 5).x_bounds((0, 4)).y_bounds((0, 4)).marker(Marker.Dot)
    canvas.draw(Shape())
    backend = MemoryBackend(5, 5)
    assert render(backend, canvas).get(2, 2).fg == Color.red()
    state["color"] = Color.green()
    buffer = render(backend, canvas)
    assert buffer.get(2, 2).fg == Color.green()
    assert buffer.get(0, 0).fg == Color.blue()


def test_custom_shape_marker_changes_reach_later_callbacks():
    points = []
    canvas = Canvas(2, 2).x_bounds((0, 1)).y_bounds((0, 1)).marker(Marker.Dot)
    canvas.draw(lambda painter: painter.marker(Marker.Braille))
    canvas.draw(lambda painter: points.append(painter.get_point(1, 0)))
    canvas = canvas.paint(lambda painter: points.append(painter.get_point(1, 0)))
    render(MemoryBackend(2, 2), canvas)
    assert points == [(3, 7), (3, 7)]


def test_python_shape_errors_are_propagated():
    def broken(_painter):
        raise ValueError("shape failed")

    canvas = Canvas(5, 5)
    canvas.draw(broken)
    with pytest.raises(ValueError, match="shape failed"):
        render(MemoryBackend(5, 5), canvas)
    with pytest.raises(TypeError):
        canvas.draw(object())
    with pytest.raises(ValueError, match="shape failed"):
        render(MemoryBackend(5, 5), Canvas(5, 5).paint(lambda p: p.draw(broken)))


def test_chart_rich_text_and_alignment_enum_render():
    title = Line([Span("A", Style().fg(Color.red())), Span("B", Style().fg(Color.blue()))])
    labels = [
        Span("L", Style().fg(Color.green())),
        Line([Span("H", Style().fg(Color.yellow()))]),
    ]
    legend = Line([Span("N", Style().fg(Color.cyan())), Span("M", Style().fg(Color.magenta()))])
    x_axis = Axis().title(title).bounds(0, 1).labels(labels).labels_alignment(Alignment.Right)
    y_axis = (
        Axis()
        .title(Span("Y", Style().fg(Color.green())))
        .bounds(0, 1)
        .labels(["0", "1"])
        .labels_alignment(HorizontalAlignment.Center)
    )
    chart = Chart([Dataset([]).name(legend)]).x_axis(x_axis).y_axis(y_axis)
    buffer = render(MemoryBackend(80, 16), chart)
    for symbol, color in [
        ("A", Color.red()),
        ("B", Color.blue()),
        ("L", Color.green()),
        ("H", Color.yellow()),
        ("Y", Color.green()),
        ("N", Color.cyan()),
        ("M", Color.magenta()),
    ]:
        assert colored_cell(buffer, 80, 16, symbol, color)

    with pytest.raises(ValueError):
        Axis().labels_alignment("diagonal")
    with pytest.raises(TypeError):
        Axis().labels(["valid", object()])
    assert Dataset([]).name(Span("span")) is not None


def test_calendar_store_edits_are_visible_and_enumerable():
    date = CalendarDate.from_ymd(2024, 3, 15)
    earlier = CalendarDate.from_ymd(2024, 3, 1)
    red = Style().fg(Color.red())
    store = CalendarEventStore()
    calendar = Monthly(date, store).default_style(Style().fg(Color.blue()))
    backend = MemoryBackend(21, 6)

    def day_color():
        buffer = render(backend, calendar)
        for y in range(6):
            x = buffer.get_string(0, y, 21).find("15")
            if x >= 0:
                return buffer.get(x, y).fg
        raise AssertionError("day 15 missing")

    assert day_color() == Color.blue()
    store.add(date, red)
    store.add(earlier, Style())
    assert len(store) == 2
    assert store.items() == [(earlier, Style()), (date, red)]
    assert day_color() == Color.red()
    assert store.remove(date)
    assert not store.remove(date)
    assert day_color() == Color.blue()
    store.add(date, red)
    store.clear()
    assert len(store) == 0
    assert store.items() == []
    assert day_color() == Color.blue()


def test_calendar_dynamic_styler_and_errors():
    date = CalendarDate.from_ymd(2024, 3, 15)
    state = {"color": Color.red()}
    seen = []

    class Styler:
        def get_style(self, current):
            seen.append(current)
            return Style().fg(state["color"]) if current == date else None

    calendar = Monthly(date, Styler())
    assert calendar.width() == 21
    assert seen == []
    backend = MemoryBackend(21, 6)
    assert colored_cell(render(backend, calendar), 21, 6, "1", Color.red())
    state["color"] = Color.green()
    assert colored_cell(render(backend, calendar), 21, 6, "1", Color.green())
    assert date in seen

    def broken(_date):
        raise ValueError("date failed")

    with pytest.raises(ValueError, match="date failed"):
        render(backend, Monthly(date, broken))
    with pytest.raises(TypeError):
        render(backend, Monthly(date, lambda _date: "not a style"))


def test_calendar_today_helpers_allow_utc_and_local():
    before = CalendarDate.today()
    style = Style().fg(Color.red())
    static_store = CalendarEventStore.today_utc(style)
    added_store = CalendarEventStore()
    added_store.add_today(style)
    after = CalendarDate.today()
    assert static_store.items()[0][0] in (before, after)
    assert added_store.items()[0][0] in (before, after)
    local_before = CalendarDate.today_local()
    local_store = CalendarEventStore.today(style)
    local_added = CalendarEventStore()
    local_added.add_today_local(style)
    local_after = CalendarDate.today_local()
    assert local_store.items()[0][0] in (local_before, local_after)
    assert local_added.items()[0][0] in (local_before, local_after)
