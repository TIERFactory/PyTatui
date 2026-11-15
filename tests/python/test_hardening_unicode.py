import pytest
from pytatui import Buffer, BufferCell, Color, Line, Modifier, Paragraph, Rect, Span, Style, Text
from pytatui import TestBackend as Backend


def cells(buffer):
    return [
        [buffer.get(x, y).symbol for x in range(buffer.area.x, buffer.area.x + buffer.area.width)]
        for y in range(buffer.area.y, buffer.area.y + buffer.area.height)
    ]


def test_backend_with_lines_does_not_clip_halfwidth_voiced_katakana():
    text = "ｶﾞ"
    buffer = Buffer.with_lines([text])
    backend = Backend.with_lines([text])

    assert buffer.area.width == 2
    assert backend.buffer.area.width == 2
    assert backend.buffer.get(0, 0).symbol == text


@pytest.mark.parametrize(
    ("text", "text_width", "rendered_cells"),
    [
        ("abc", 3, ["a", "b", "c"]),
        ("界", 2, ["界", " "]),
        ("e\u0301", 1, ["e\u0301"]),
        ("ｶﾞ", 1, ["ｶﾞ", " "]),
        ("ﾊﾟ", 1, ["ﾊﾟ", " "]),
        ("ﾞ", 0, ["ﾞ"]),
        ("❤", 1, ["❤"]),
        ("❤\ufe0e", 1, ["❤\ufe0e"]),
        ("❤\ufe0f", 2, ["❤\ufe0f", " "]),
        ("😀", 2, ["😀", " "]),
        ("👩\u200d💻", 2, ["👩\u200d💻", " "]),
        ("🇺🇸", 2, ["🇺🇸", " "]),
        ("1\ufe0f\u20e3", 2, ["1\ufe0f\u20e3", " "]),
        ("لا", 1, ["ل", "ا"]),
        ("\u200d", 0, []),
        ("a\tZ", 3, ["a", "Z"]),
        ("\n", 1, []),
    ],
)
def test_text_width_and_auto_sized_rendered_cells(text, text_width, rendered_cells):
    span = Span(text)
    line = Line([span])
    assert span.width() == text_width
    assert line.width() == text_width

    for value in (text, line, [span]):
        buffer = Buffer.with_lines([value])
        backend_buffer = Backend.with_lines([value]).buffer
        assert (buffer.area.width, buffer.area.height) == (len(rendered_cells), 1)
        assert cells(buffer) == [rendered_cells]
        assert (backend_buffer.area.width, backend_buffer.area.height) == (len(rendered_cells), 1)
        assert cells(backend_buffer) == [rendered_cells]


@pytest.mark.parametrize(
    ("text", "expected"),
    [
        ("abc", 3),
        ("界", 2),
        ("e\u0301", 1),
        ("ｶﾞ", 2),
        ("ﾞ", 1),
        ("❤\ufe0f", 2),
        ("👩\u200d💻", 2),
        ("لا", 2),
        ("a\tZ", 2),
        ("\r\n", 0),
    ],
)
def test_rendered_width_reports_filtered_grapheme_cells(text, expected):
    span = Span(text)
    line = Line([span])
    assert span.rendered_width() == expected
    assert line.rendered_width() == expected
    assert Text([line]).rendered_width() == expected


def test_rendered_width_sums_spans_and_takes_the_widest_text_line():
    line = Line([Span("ｶﾞ"), Span("X")])
    text = Text([Line([Span("界")]), line])
    assert line.rendered_width() == 3
    assert text.rendered_width() == 3
    assert Line([Span("A\tB"), Span("ｶﾞ"), Span("X")]).rendered_width() == 5
    assert Text().rendered_width() == 0


def test_multiline_width_and_per_span_styles():
    line = Line([Span("ｶﾞ", Style().red()), Span("X", Style().blue())])
    assert line.width() == 2
    expected = [["a", " ", " "], ["ｶﾞ", " ", "X"], ["👩\u200d💻", " ", "Z"]]

    for buffer in (
        Buffer.with_lines(["a", line, "👩\u200d💻Z"]),
        Backend.with_lines(["a", line, "👩\u200d💻Z"]).buffer,
    ):
        assert (buffer.area.width, buffer.area.height) == (3, 3)
        assert cells(buffer) == expected
        assert buffer.get(0, 1).fg == Color.red()
        assert buffer.get(2, 1).fg == Color.blue()


def test_span_boundaries_change_grapheme_segmentation():
    split_marks = Line([Span("ｶ"), Span("ﾞ"), Span("X")])
    split_combining = Line([Span("e"), Span("\u0301"), Span("X")])
    assert split_marks.width() == 2
    assert split_combining.width() == 2
    expected = [["ｶ", "ﾞ", "X"], ["e", "X", " "]]

    for buffer in (
        Buffer.with_lines([split_marks, split_combining]),
        Backend.with_lines([split_marks, split_combining]).buffer,
    ):
        assert (buffer.area.width, buffer.area.height) == (3, 2)
        assert cells(buffer) == expected


def test_with_lines_accepts_one_shot_iterables():
    expected = [["ｶﾞ", " "], ["X", " "]]
    for buffer in (
        Buffer.with_lines(iter(["ｶﾞ", "X"])),
        Backend.with_lines(iter(["ｶﾞ", "X"])).buffer,
    ):
        assert (buffer.area.width, buffer.area.height) == (2, 2)
        assert cells(buffer) == expected


@pytest.mark.parametrize(("lines", "height"), [([], 0), ([""], 1)])
def test_auto_sized_empty_lines_preserve_height(lines, height):
    for buffer in (Buffer.with_lines(lines), Backend.with_lines(lines).buffer):
        assert (buffer.area.width, buffer.area.height) == (0, height)
        assert cells(buffer) == [[] for _ in range(height)]


@pytest.mark.parametrize(
    ("width", "expected"),
    [
        (0, []),
        (1, ["A"]),
        (2, ["A", " "]),
        (3, ["A", "ｶﾞ", " "]),
        (4, ["A", "ｶﾞ", " ", "B"]),
        (5, ["A", "ｶﾞ", " ", "B", " "]),
    ],
)
def test_explicit_area_clips_whole_graphemes(width, expected):
    buffer = Buffer.with_lines(Rect(5, 7, width, 1), ["AｶﾞB"])
    assert cells(buffer) == [expected]


def test_clipping_continues_with_the_next_span():
    line = Line([Span("A"), Span("ｶﾞ"), Span("B")])
    buffer = Buffer.with_lines(Rect(5, 7, 2, 1), [line])
    assert cells(buffer) == [["A", "B"]]


@pytest.mark.parametrize(
    ("lines", "message"),
    [
        (["a" * 65536], "line is too wide"),
        ([""] * 65536, "too many lines"),
    ],
)
def test_auto_sized_constructors_reject_unrepresentable_dimensions(lines, message):
    with pytest.raises(ValueError, match=message):
        Buffer.with_lines(lines)
    with pytest.raises(ValueError, match=message):
        Backend.with_lines(lines)


def test_backend_with_lines_can_assert_its_styled_screen_and_scrollback():
    line = Line([Span("ｶﾞ", Style().red().bold()), Span("X", Style().blue())])
    backend = Backend.with_lines(iter([line]))
    assert backend.buffer.area.width == 3
    backend.assert_buffer_lines([line])
    backend.append_lines(1)
    backend.assert_scrollback_lines([line])


@pytest.mark.parametrize("scrollback", [False, True])
def test_backend_line_assertions_compare_rendered_width_and_rich_styles(scrollback):
    base = Style().on_blue().bold().underline_color(Color.green())
    line = Line([Span("ｶﾞ", Style().red()), Span("X", Style().yellow().italic())], base)
    backend = Backend(3, 1)
    backend.draw_cells(
        [
            (
                0,
                0,
                BufferCell("ｶﾞ").set_style(
                    Style().red().on_blue().bold().underline_color(Color.green())
                ),
            ),
            (
                2,
                0,
                BufferCell("X").set_style(
                    Style().yellow().on_blue().bold().italic().underline_color(Color.green())
                ),
            ),
        ]
    )
    if scrollback:
        backend.append_lines(1)
        assert_lines = backend.assert_scrollback_lines
    else:
        assert_lines = backend.assert_buffer_lines

    assert_lines(iter([line]))
    wrong_style = Line([Span("ｶﾞ", Style().blue()), Span("X", Style().yellow().italic())], base)
    with pytest.raises(AssertionError, match="mismatch"):
        assert_lines([wrong_style])


@pytest.mark.parametrize("scrollback", [False, True])
def test_backend_line_assertions_report_mismatches_and_invalid_inputs(scrollback):
    backend = Backend.with_lines(["a"])
    if scrollback:
        backend.append_lines(1)
        assert_lines = backend.assert_scrollback_lines
    else:
        assert_lines = backend.assert_buffer_lines

    with pytest.raises(AssertionError, match="mismatch"):
        assert_lines(["b"])
    with pytest.raises(AssertionError, match="mismatch"):
        assert_lines([Line([Span("a", Style().red())])])
    with pytest.raises(TypeError, match="line must be"):
        assert_lines([object()])


@pytest.mark.parametrize("scrollback", [False, True])
@pytest.mark.parametrize(
    ("lines", "message"),
    [(["a" * 65536], "line is too wide"), ([""] * 65536, "too many lines")],
)
def test_backend_line_assertions_reject_unrepresentable_dimensions(scrollback, lines, message):
    backend = Backend.with_lines(["a"])
    if scrollback:
        backend.append_lines(1)
        assert_lines = backend.assert_scrollback_lines
    else:
        assert_lines = backend.assert_buffer_lines

    with pytest.raises(ValueError, match=message):
        assert_lines(lines)


@pytest.mark.parametrize(
    ("width", "expected"),
    [(2, ["ｶﾞ", " "]), (3, ["ｶﾞ", " ", "X"])],
)
def test_paragraph_widget_renders_styled_spans_using_cell_width(width, expected):
    line = Line([Span("ｶﾞ", Style().red()), Span("X", Style().blue())])
    paragraph = Paragraph(Text([line]))
    assert paragraph.line_width() == 2
    assert Buffer.with_lines([line]).area.width == 3
    backend = Backend(width, 1)
    backend.draw(lambda frame: frame.render_widget(paragraph, frame.area))

    assert cells(backend.buffer) == [expected]
    assert backend.buffer.get(0, 0).fg == Color.red()
    if width == 3:
        assert backend.buffer.get(2, 0).fg == Color.blue()


def test_frame_buffer_write_renders_styled_spans_using_cell_width():
    line = Line([Span("ｶﾞ", Style().red()), Span("X", Style().blue())])
    backend = Backend(3, 1)
    backend.draw(lambda frame: frame.edit_buffer(lambda buffer: buffer.set_line(0, 0, line, 3)))

    assert cells(backend.buffer) == [["ｶﾞ", " ", "X"]]
    assert backend.buffer.get(0, 0).fg == Color.red()
    assert backend.buffer.get(2, 0).fg == Color.blue()


@pytest.mark.parametrize(
    ("alignment", "width", "expected"),
    [
        ("left_aligned", 2, ["Q", "Q", "A", "Q", "Q", "Q", "Q", "Q", "Q", "Q"]),
        ("centered", 2, ["Q", "Q", "ｶﾞ", " ", "Q", "Q", "Q", "Q", "Q", "Q"]),
        ("right_aligned", 2, ["Q", "Q", "Q", "B", "Q", "Q", "Q", "Q", "Q", "Q"]),
        ("left_aligned", 6, ["Q", "Q", "A", "ｶﾞ", " ", "B", "Q", "Q", "Q", "Q"]),
        ("centered", 6, ["Q", "Q", "Q", "A", "ｶﾞ", " ", "B", "Q", "Q", "Q"]),
        ("right_aligned", 6, ["Q", "Q", "Q", "Q", "A", "ｶﾞ", " ", "B", "Q", "Q"]),
    ],
)
def test_line_widget_uses_cell_width_for_alignment_and_clipping(alignment, width, expected):
    line = Line([Span("A"), Span("ｶﾞ"), Span("B")])
    line = getattr(line, alignment)()
    backend = Backend(10, 2)

    def render(frame):
        frame.render_widget("Q" * 10, Rect(0, 1, 10, 1))
        frame.render_widget(line, Rect(2, 1, width, 1))

    backend.draw(render)
    assert cells(backend.buffer)[1] == expected


@pytest.mark.parametrize(
    ("alignment", "expected"),
    [
        ("left_aligned", ["Q", "Q", "a", "界", " ", "b", "c", "Q", "Q", "Q"]),
        ("centered", ["Q", "Q", "界", " ", "b", "c", "界", " ", "Q", "Q"]),
        ("right_aligned", ["Q", "Q", "Q", "b", "c", "界", " ", "d", "Q", "Q"]),
    ],
)
def test_line_widget_preserves_upstream_clipping_for_regular_wide_text(alignment, expected):
    line = Line([Span("a界b"), Span("c界d")])
    line = getattr(line, alignment)()
    backend = Backend(10, 2)

    def render(frame):
        frame.render_widget("Q" * 10, Rect(0, 1, 10, 1))
        frame.render_widget(line, Rect(2, 1, 6, 1))

    backend.draw(render)
    assert cells(backend.buffer)[1] == expected


@pytest.mark.parametrize("glyph", ["界", "ｶﾞ"])
def test_text_widget_inherits_alignment_and_patches_text_line_and_span_styles(glyph):
    line_style = Style().on_green().italic()
    spans = [Span(glyph, Style().red().not_bold()), Span("X", Style().yellow().underlined())]
    text = Text(
        [Line(spans, line_style), Line(spans, line_style).centered(), Line([Span("")], line_style)],
        Style().on_blue().bold(),
    ).right_aligned()
    backend = Backend(9, 4)

    def render(frame):
        for y in range(1, 4):
            frame.render_widget("Q" * 9, Rect(0, y, 9, 1))
        frame.render_widget(text, Rect(2, 1, 5, 3))

    backend.draw(render)
    buffer = backend.buffer
    assert cells(buffer)[1] == ["Q", "Q", "Q", "Q", glyph, " ", "X", "Q", "Q"]
    assert cells(buffer)[2] == ["Q", "Q", "Q", glyph, " ", "X", "Q", "Q", "Q"]
    assert cells(buffer)[3] == ["Q"] * 9

    first = buffer.get(4, 1)
    assert (first.fg, first.bg) == (Color.red(), Color.green())
    assert first.modifier.contains(Modifier.italic())
    assert not first.modifier.contains(Modifier.bold())
    second = buffer.get(6, 1)
    assert (second.fg, second.bg) == (Color.yellow(), Color.green())
    assert second.modifier.contains(Modifier.bold())
    assert second.modifier.contains(Modifier.italic())
    assert second.modifier.contains(Modifier.underlined())
    assert buffer.get(2, 1).bg == Color.green()
    assert buffer.get(2, 3).bg == Color.blue()
    assert buffer.get(1, 3).bg == Color.reset()


@pytest.mark.parametrize(
    ("width", "expected"),
    [
        (6, ["A", "B", "Q", "ｶﾞ", " ", "X"]),
        (5, ["B", "Q", "ｶﾞ", " ", "X"]),
        (4, ["B", "ｶﾞ", " ", "X"]),
    ],
)
def test_line_widget_preserves_control_spacing_while_clipping(width, expected):
    line = Line([Span("A\tB"), Span("ｶﾞ"), Span("X")]).right_aligned()
    backend = Backend(width, 1)

    def render(frame):
        frame.render_widget("Q" * width, frame.area)
        frame.render_widget(line, frame.area)

    backend.draw(render)
    assert cells(backend.buffer) == [expected]


def test_line_widget_keeps_zero_width_graphemes_and_filters_controls():
    line = Line([Span("\u200dｶﾞ"), Span("\u200d"), Span("\t"), Span("X")])
    backend = Backend(4, 1)
    backend.draw(lambda frame: frame.render_widget(line, frame.area))
    assert cells(backend.buffer) == [["\u200dｶﾞ", " ", " ", "X"]]


def test_line_widget_renders_a_standalone_halfwidth_sound_mark():
    line = Line([Span("ﾞ", Style().red()), Span("X", Style().blue())])
    backend = Backend(2, 1)
    backend.draw(lambda frame: frame.render_widget(line, frame.area))
    assert cells(backend.buffer) == [["ﾞ", "X"]]
    assert backend.buffer.get(0, 0).fg == Color.red()
    assert backend.buffer.get(1, 0).fg == Color.blue()


def test_line_widget_clips_emoji_without_overwriting_the_partial_cell():
    line = Line([Span("👩\u200d💻"), Span("ｶﾞ"), Span("X")]).right_aligned()
    backend = Backend(4, 1)

    def render(frame):
        frame.render_widget("QQQQ", frame.area)
        frame.render_widget(line, frame.area)

    backend.draw(render)
    assert cells(backend.buffer) == [["Q", "ｶﾞ", " ", "X"]]


def test_text_widget_clips_its_area_to_the_frame():
    line = Line([Span("ｶﾞ"), Span("X")]).right_aligned()
    text = Text([line, Line([Span("Z")])])
    backend = Backend(4, 2)

    def render(frame):
        frame.render_widget("QQQQ", Rect(0, 0, 4, 1))
        frame.render_widget("QQQQ", Rect(0, 1, 4, 1))
        frame.render_widget(text, Rect(3, 1, 4, 3))

    backend.draw(render)
    assert cells(backend.buffer) == [list("QQQQ"), list("QQQX")]


def test_line_widget_clips_lines_wider_than_u16():
    line = Line([Span("a" * 65536 + "ｶﾞ"), Span("X")]).right_aligned()
    backend = Backend(4, 1)
    backend.draw(lambda frame: frame.render_widget(line, frame.area))
    assert cells(backend.buffer) == [["a", "ｶﾞ", " ", "X"]]


def test_empty_and_control_only_line_style_matches_upstream():
    backend = Backend(4, 2)
    empty = Line([Span("")], Style().on_green())
    control = Line([Span("\r\n")], Style().on_blue())

    def render(frame):
        frame.render_widget(empty, Rect(0, 0, 4, 1))
        frame.render_widget(control, Rect(0, 1, 4, 1))

    backend.draw(render)
    assert cells(backend.buffer) == [[" "] * 4, [" "] * 4]
    assert backend.buffer.get(0, 0).bg == Color.reset()
    assert backend.buffer.get(0, 1).bg == Color.blue()


def test_line_widget_preserves_a_span_after_halfwidth_voiced_katakana():
    line = Line([Span("ｶﾞ", Style().red()), Span("X", Style().blue())])
    backend = Backend(3, 1)
    backend.draw(lambda frame: frame.render_widget(line, frame.area))

    assert cells(backend.buffer) == [["ｶﾞ", " ", "X"]]
    assert backend.buffer.get(2, 0).fg == Color.blue()


def test_right_aligned_line_widget_clips_at_grapheme_cell_boundaries():
    line = Line([Span("ｶﾞX")]).right_aligned()
    backend = Backend(2, 1)
    backend.draw(lambda frame: frame.render_widget(line, frame.area))

    assert cells(backend.buffer) == [[" ", "X"]]
