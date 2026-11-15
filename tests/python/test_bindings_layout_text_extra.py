"""Focused checks for layout and text binding parity."""

from itertools import islice

import pytest
from pytatui import (
    Buffer,
    Color,
    Columns,
    Constraint,
    Direction,
    Layout,
    Line,
    Margin,
    Masked,
    Modifier,
    Offset,
    Position,
    Positions,
    Rect,
    Rows,
    Size,
    Spacing,
    Span,
    Style,
    Text,
)


def test_layout_construction_and_mixed_constraint_iterables() -> None:
    area = Rect(0, 0, 20, 5)
    layout = Layout(Direction.Horizontal, (item for item in [3, Constraint.fill(1), 2]))
    assert [rect.width for rect in layout.split(area)] == [3, 15, 2]
    assert Layout.horizontal([3, 2]).split(area) == layout.constraints([3, 2]).split(area)
    assert [rect.height for rect in Layout.vertical([1, 2]).split(area)] == [1, 2]
    assert Layout(direction=Direction.Horizontal, constraints=[3]).split(area)[0].width == 3
    with pytest.raises(OverflowError):
        Layout.horizontal([-1])
    with pytest.raises(TypeError):
        Layout.vertical([1, "2"])


def test_layout_margin_call_order_and_rect_margin_input() -> None:
    area = Rect(0, 0, 30, 20)
    base = Layout.vertical([Constraint.fill(1)])
    assert base.horizontal_margin(4).vertical_margin(5).margin(2).split(area) == [
        Rect(2, 2, 26, 16)
    ]
    assert base.margin(2).horizontal_margin(4).split(area) == [Rect(4, 2, 22, 16)]
    assert base.margin(Margin(3, 2)).horizontal_margin(4).split(area) == [
        Rect(4, 2, 22, 16)
    ]
    assert area.inner() == Rect(1, 1, 28, 18)
    assert area.inner(2, 1) == area.inner(Margin(2, 1))
    assert area.inner(2, 1) == area.inner(margin=Margin(2, 1))
    assert area.inner(vertical=2) == Rect(1, 2, 28, 16)
    with pytest.raises(TypeError):
        area.inner(Margin(2, 1), 1)
    with pytest.raises(TypeError):
        area.inner(1, margin=Margin(2, 1))


def test_spacing_and_empty_layouts() -> None:
    area = Rect(0, 0, 20, 10)
    layout = Layout.horizontal([5, 5])
    overlapping = layout.spacing(-2).split(area)
    assert overlapping == layout.spacing(Spacing.overlap(2)).split(area)
    assert overlapping[1].x == overlapping[0].right - 2
    assert layout.spacing(-2).spacing(1).split(area) == layout.spacing(1).split(area)
    with pytest.raises(ValueError):
        layout.spacing(32768)
    with pytest.raises(ValueError):
        layout.spacing(Spacing.overlap(32768))

    empty = Layout().margin(Margin(2, 1))
    assert empty.split(area) == area.layout_vec(empty) == []
    assert empty.split_with_spacers(area) == ([], [Rect(2, 1, 16, 8)])


def test_rect_intersection_and_geometry_constants() -> None:
    first = Rect(0, 0, 5, 5)
    second = Rect(5, 2, 3, 2)
    assert first.intersection(second) is None
    assert first.intersection_rect(second) == Rect(5, 2, 0, 2)
    distant = Rect(10, 10, 2, 2)
    assert first.intersection_rect(distant) == Rect(10, 10, 0, 0)
    assert Rect.ZERO == Rect.MIN == Rect(0, 0, 0, 0)
    assert Rect.MAX == Rect(0, 0, 65535, 65535)
    assert Size.ZERO == Size.MIN == Size.zero()
    assert Size.MAX == Size(65535, 65535)
    assert Position.ORIGIN == Position.MIN == Position(0, 0)
    assert Position.MAX == Position(65535, 65535)
    assert Offset.ZERO == Offset(0, 0)
    assert Offset.MIN == Offset(-(2**31), -(2**31))
    assert Offset.MAX == Offset(2**31 - 1, 2**31 - 1)


def test_offset_arithmetic_and_overflow() -> None:
    offset = Offset(3, -2)
    assert -offset == Offset(-3, 2)
    assert Position(1, 1) + offset == offset + Position(1, 1) == Position(4, 0)
    assert Position(1, 1) - offset == Position(0, 3)
    assert Rect(2, 2, 4, 3) + offset == offset + Rect(2, 2, 4, 3) == Rect(5, 0, 4, 3)
    assert Rect(2, 2, 4, 3) - Offset.MIN == Rect(65531, 65532, 4, 3)
    with pytest.raises(OverflowError):
        _ = -Offset.MIN


@pytest.mark.parametrize(
    ("constraint", "kind", "value"),
    [
        (Constraint.length(4), "length", 4),
        (Constraint.percentage(30), "percentage", 30),
        (Constraint.fill(2), "fill", 2),
        (Constraint.min(1), "min", 1),
        (Constraint.max(8), "max", 8),
        (Constraint.ratio(1, 3), "ratio", (1, 3)),
    ],
)
def test_constraint_inspection(constraint: Constraint, kind: str, value: object) -> None:
    assert constraint.kind == kind
    assert constraint.value == value
    assert constraint == constraint
    assert constraint != object()
    assert Constraint.length(4) == Constraint.length(4)
    assert Constraint.length(4) != Constraint.max(4)


def test_lazy_geometry_iterators_and_legacy_snapshots() -> None:
    rect = Rect(2, 3, 2, 2)
    for iterator, expected in [
        (Rows(rect), rect.rows()),
        (Columns(rect), rect.columns()),
        (Positions(rect), rect.positions()),
    ]:
        assert iter(iterator) is iterator
        assert len(iterator) == len(expected)
        assert next(iterator) == expected[0]
        assert len(iterator) == len(expected) - 1
        assert iterator.to_list() == expected  # legacy snapshot does not consume
        assert list(iterator) == expected[1:]
        assert len(iterator) == 0
        with pytest.raises(StopIteration):
            next(iterator)

    assert list(rect.iter_rows()) == rect.rows()
    assert list(rect.iter_columns()) == rect.columns()
    assert list(rect.iter_positions()) == rect.positions()
    assert list(Rect(0, 0, 0, 2).iter_positions()) == []
    assert list(Rect(0, 0, 2, 0).iter_positions()) == []
    assert list(Rect(0, 0, 0, 2).iter_rows()) == Rect(0, 0, 0, 2).rows()
    assert list(Rect(0, 0, 2, 0).iter_columns()) == Rect(0, 0, 2, 0).columns()
    large = Rect.MAX.iter_positions()
    assert list(islice(large, 3)) == [Position(0, 0), Position(1, 0), Position(2, 0)]
    assert len(large) == 65535**2 - 3


@pytest.mark.parametrize("content", ["", "hello", "a\nb", "a\r\nb\n", "\n\n"])
def test_line_from_string_matches_raw(content: str) -> None:
    assert [span.content for span in Line.from_string(content).spans] == [
        span.content for span in Line.raw(content).spans
    ]
    assert str(Line.from_string(content)) == str(Line.raw(content))


def test_text_styles_and_rich_editing() -> None:
    red = Style().fg(Color.red()).bold()
    blue = Style().fg(Color.blue())
    span = Span.from_styled("a", blue)
    assert span.with_content("b").style == blue
    line = Line.from_styled("a\nb", red).centered()
    assert line.current_style == red
    assert line.current_alignment == "center"
    assert [item.content for item in line.spans] == ["a", "b"]
    line.push_span(span)
    line.set_span(-2, "X")
    line.set_span(0, span)
    assert str(line) == "aXa"
    assert line.styled_graphemes()[0].style.foreground == Color.blue()
    assert line.styled_graphemes()[0].style.has_modifier(Modifier.bold())
    with pytest.raises(IndexError):
        line.set_span(-4, "bad")
    with pytest.raises(TypeError):
        line.push_span(1)

    text = Text.from_styled("first\nsecond", red).right_aligned()
    assert text.current_style == red
    assert text.current_alignment == "right"
    text.set_line(0, line)
    snapshot = text.lines[0]
    snapshot.set_span(0, "changed")
    assert str(text.lines[0]) == "aXa"
    text.set_line(0, snapshot)
    text.push_line("last")
    text.push_span("!")
    assert str(text) == "changedXa\nsecond\nlast!"
    assert str(text.with_lines([Line.from_string("replacement")])) == "replacement"
    assert str(line.with_spans([Span("replacement")])) == "replacement"
    with pytest.raises(IndexError):
        text.set_line(99, "bad")


def test_text_newlines_and_masked_conversion() -> None:
    empty = Text.from_string("")
    assert empty.height == 1
    assert empty.lines[0].spans == []
    assert str(Text.from_string("a\r\nb\n")) == "a\nb"
    text = Text()
    text.push_str("a\nb")
    assert text.height == 1
    assert str(text) == "ab"

    secret = Masked("päss", "*")
    assert secret.value() == "****"
    assert "päss" not in repr(secret)
    assert str(secret.to_text()) == "****"
    assert str(Text.from_masked(secret)) == "****"
    buffer = Buffer.empty(Rect(0, 0, 4, 1))
    buffer.set_line(0, 0, secret.to_text().lines[0])
    assert buffer.get_string(0, 0, 4) == "****"
