import pytest
from pytatui import (
    SCROLLBAR_DOUBLE_HORIZONTAL,
    Bar,
    BarChart,
    BarGroup,
    Block,
    BorderSet,
    BorderType,
    Cell,
    Color,
    Constraint,
    Gauge,
    HighlightSpacing,
    Line,
    LineGauge,
    LineSet,
    List,
    ListItem,
    ListState,
    Paragraph,
    Row,
    Scrollbar,
    ScrollbarOrientation,
    ScrollbarSet,
    ScrollbarState,
    Span,
    Style,
    Table,
    TableState,
    Tabs,
    Text,
)
from pytatui import (
    TestBackend as MemoryBackend,
)

RED = Style().fg(Color.red())
BLUE = Style().fg(Color.blue())
GREEN = Style().fg(Color.green())
YELLOW = Style().fg(Color.yellow())


def render(widget, width, height, state=None):
    backend = MemoryBackend(width, height)
    if state is None:
        backend.draw(lambda frame: frame.render_widget(widget, frame.area))
    else:
        backend.draw(lambda frame: frame.render_stateful_widget(widget, frame.area, state))
    return backend.buffer


def test_block_titles_preserve_styles_alignment_and_border_setter_order():
    title = Text(
        [Line([Span("R"), Span("B", BLUE)])],
        RED,
    ).right_aligned()
    block = Block().bordered().title_top(title).title_bottom(Span("C", GREEN))
    buf = render(block, 10, 3)
    assert buf.get(7, 0).symbol == "R"
    assert buf.get(7, 0).fg == Color.red()
    assert buf.get(8, 0).symbol == "B"
    assert buf.get(8, 0).fg == Color.blue()
    assert buf.get(1, 2).symbol == "C"
    assert buf.get(1, 2).fg == Color.green()

    custom = BorderSet(top_left="+")
    assert render(Block().bordered().border_type(BorderType.Rounded).border_set(custom), 4, 3).get(
        0, 0
    ).symbol == "+"
    assert render(Block().bordered().border_set(custom).border_type(BorderType.Rounded), 4, 3).get(
        0, 0
    ).symbol == "╭"


@pytest.mark.parametrize(("method", "y"), [("title", 0), ("title_top", 0), ("title_bottom", 2)])
def test_each_block_title_method_accepts_styled_lines(method, y):
    title = Line([Span("A", RED), Span("B", BLUE)])
    block = getattr(Block().bordered(), method)(title)
    buf = render(block, 6, 3)
    assert buf.get(1, y).fg == Color.red()
    assert buf.get(2, y).fg == Color.blue()


def test_paragraph_inherits_text_alignment_unless_explicitly_overridden():
    text = Text.from_string("A").right_aligned()
    assert render(Paragraph(text), 5, 1).get_string(0, 0, 5) == "    A"
    assert render(Paragraph(text).left_aligned(), 5, 1).get_string(0, 0, 5) == "A    "


def test_bar_chart_constructor_defaults_and_styled_labels():
    first = Bar(1, Span("A", RED))
    second = Bar(2).label(Line([Span("B", BLUE)]))
    single = render(BarChart([first, second]), 5, 3)
    assert single.get(0, 2).symbol == "A"
    assert single.get(0, 2).fg == Color.red()
    assert single.get(2, 2).symbol == "B"
    assert single.get(2, 2).fg == Color.blue()

    groups = [
        BarGroup([first]).label(Text([Line([Span("G")])], GREEN)),
        BarGroup.with_label(Span("H", YELLOW), [Bar.with_label(Span("B", BLUE), 2)]),
    ]
    grouped = render(BarChart.grouped(groups), 5, 4)
    assert grouped.get(0, 2).symbol == "A"
    assert grouped.get(2, 2).symbol == "B"
    assert grouped.get(0, 3).symbol == "G"
    assert grouped.get(0, 3).fg == Color.green()
    assert grouped.get(2, 3).symbol == "H"
    assert grouped.get(2, 3).fg == Color.yellow()
    assert BarChart() is not None
    assert BarChart(bars=[]) is not None


def test_styled_highlight_symbols_and_table_spacing_default():
    symbol = Line([Span(">", RED), Span("!", BLUE)])
    state = ListState()
    state.select(0)
    buf = render(List([ListItem("x")]).highlight_symbol(symbol), 6, 1, state)
    assert buf.get(0, 0).symbol == ">"
    assert buf.get(0, 0).fg == Color.red()
    assert buf.get(1, 0).symbol == "!"
    assert buf.get(1, 0).fg == Color.blue()

    table = Table([Row([Cell("x")])], [Constraint.length(1)]).highlight_symbol(">>")
    assert render(table, 6, 1, TableState()).get_string(0, 0, 3) == "x  "
    assert render(table.highlight_spacing(HighlightSpacing.Always), 6, 1, TableState()).get_string(
        0, 0, 3
    ) == "  x"

    multiline = Text([Line([Span("1", RED)]), Line([Span("2", BLUE)])])
    table = Table([Row([Cell("x")]).height(2)], [Constraint.length(1)]).highlight_symbol(multiline)
    state = TableState()
    state.select(0)
    buf = render(table, 4, 2, state)
    assert buf.get(0, 0).symbol == "1"
    assert buf.get(0, 0).fg == Color.red()
    assert buf.get(0, 1).symbol == "2"
    assert buf.get(0, 1).fg == Color.blue()


def test_tabs_rich_content_deselect_and_replacement_clamps_selection():
    tabs = (
        Tabs([Line([Span("A", RED)]), Span("B", BLUE)])
        .select(None)
        .highlight_style(YELLOW)
        .padding(Span("<", GREEN), Line([Span(">", GREEN)]))
        .divider(Span("|", RED))
    )
    buf = render(tabs, 8, 1)
    assert buf.get_string(0, 0, 7) == "<A>|<B>"
    assert buf.get(0, 0).fg == Color.green()
    assert buf.get(1, 0).fg == Color.red()
    assert buf.get(3, 0).fg == Color.red()
    assert buf.get(5, 0).fg == Color.blue()

    tabs = Tabs(["a", "b", "c"]).select(2).titles(["X", "Y"]).padding("", "").divider("|")
    buf = render(tabs.highlight_style(YELLOW), 3, 1)
    assert buf.get(2, 0).fg == Color.yellow()
    tabs = tabs.select(None).titles(["X", "Y"])
    assert render(tabs.highlight_style(YELLOW), 3, 1).get(0, 0).fg == Color.yellow()
    assert "selected=None" in repr(tabs.titles([]))

    tabs = (
        Tabs([Text([Line([Span("T")])], BLUE)])
        .select(None)
        .padding_left(Span("<", GREEN))
        .padding_right(Text([Line([Span(">")])], RED))
    )
    buf = render(tabs, 3, 1)
    assert buf.get_string(0, 0, 3) == "<T>"
    assert buf.get(0, 0).fg == Color.green()
    assert buf.get(1, 0).fg == Color.blue()
    assert buf.get(2, 0).fg == Color.red()


def test_gauge_and_line_gauge_rich_labels_and_setter_order():
    buf = render(Gauge().label(Span("X", RED)).ratio(0), 5, 1)
    assert buf.get(2, 0).symbol == "X"
    assert buf.get(2, 0).fg == Color.red()
    buf = render(Gauge().label(Text([Line([Span("X")], RED)])), 5, 1)
    assert buf.get(2, 0).fg == Color.red()

    label = Line([Span("L", RED), Span("G", GREEN)])
    style = Style().fg(Color.red()).bg(Color.blue())
    base = (
        LineGauge()
        .label(label)
        .ratio(0.5)
        .line_set(LineSet(horizontal="="))
        .filled_symbol("F")
        .unfilled_symbol("U")
        .filled_style(GREEN)
        .unfilled_style(YELLOW)
        .gauge_style(style)
    )
    buf = render(base, 10, 1)
    assert buf.get_string(0, 0, 10) == "LG FFFUUUU"
    assert buf.get(0, 0).fg == Color.red()
    assert buf.get(1, 0).fg == Color.green()
    assert buf.get(3, 0).fg == Color.red()
    assert buf.get(6, 0).fg == Color.blue()
    assert buf.get(3, 0).bg == Color.reset()
    assert buf.get(6, 0).bg == Color.reset()

    overridden = base.line_set(LineSet(horizontal="=")).filled_style(GREEN).unfilled_style(YELLOW)
    buf = render(overridden, 10, 1)
    assert buf.get_string(3, 0, 7) == "======="
    assert buf.get(3, 0).fg == Color.green()
    assert buf.get(6, 0).fg == Color.yellow()
    assert render(LineGauge().label("").ratio(0.5).line_set("double"), 8, 1).get_string(
        1, 0, 7
    ) == "═══════"


def test_scrollbar_symbol_sets_respect_order_and_hidden_parts():
    horizontal = ScrollbarOrientation.HorizontalBottom
    custom = ScrollbarSet(track=".", thumb="#", begin="<", end=">")
    state = ScrollbarState().content_length(100).viewport_content_length(1)
    bar = (
        Scrollbar(horizontal)
        .begin_symbol("X")
        .thumb_symbol("Q")
        .track_symbol("~")
        .end_symbol("Z")
        .symbols(custom)
    )
    buf = render(bar, 10, 1, state)
    assert buf.get_string(0, 0, 10) == "<#.......>"
    assert render(bar.begin_symbol("X"), 10, 1, state).get(0, 0).symbol == "X"

    reset = bar.orientation(ScrollbarOrientation.VerticalRight).orientation(horizontal)
    buf = render(reset, 10, 1, state)
    assert buf.get(0, 0).symbol == SCROLLBAR_DOUBLE_HORIZONTAL.begin
    assert buf.get(9, 0).symbol == SCROLLBAR_DOUBLE_HORIZONTAL.end

    hidden = (
        bar.begin_symbol(None)
        .end_symbol(None)
        .track_symbol(None)
        .orientation_and_symbol(horizontal, custom)
    )
    assert render(hidden, 10, 1, state).get_string(0, 0, 10) == "#         "
    assert render(hidden.symbols(custom), 10, 1, state).get_string(0, 0, 10) == "#         "
    hidden = hidden.orientation(ScrollbarOrientation.VerticalRight).orientation(horizontal)
    assert render(hidden, 10, 1, state).get_string(0, 0, 10) == (
        SCROLLBAR_DOUBLE_HORIZONTAL.thumb + " " * 9
    )
    assert render(hidden.begin_symbol("X"), 10, 1, state).get(0, 0).symbol == "X"


def test_unrepresentable_rich_content_and_nan_fail_without_panics():
    multiline = Text([Line.from_string("one"), Line.from_string("two")])
    with pytest.raises(ValueError, match="single-line"):
        Block().title(multiline)
    with pytest.raises(ValueError, match="at most one Span"):
        Gauge().label(Line([Span("a"), Span("b")]))
    with pytest.raises(ValueError, match="at most one Span"):
        Tabs(["a", "b"]).divider(Line([Span("a"), Span("b")]))
    for widget in (Gauge(), LineGauge()):
        with pytest.raises(ValueError, match="NaN"):
            widget.ratio(float("nan"))
