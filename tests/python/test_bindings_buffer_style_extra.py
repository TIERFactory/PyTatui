import pytest
from pytatui import (
    AccentedPalette,
    Buffer,
    BufferCell,
    CellDiffOption,
    Color,
    MergeStrategy,
    Modifier,
    NonAccentedPalette,
    Palette,
    Rect,
    Span,
    Style,
)


def test_filled_accepts_and_copies_full_cells_and_legacy_symbols():
    area = Rect(3, 4, 2, 1)
    fill = (
        BufferCell("界")
        .set_style(Style().red().on_blue().bold().underline_color(Color.green()))
        .set_diff_option(CellDiffOption.forced_width(3))
        .set_skip(True)
    )
    for buf in (Buffer.filled(area, fill), Buffer.filled(area, cell=fill)):
        for x in (3, 4):
            cell = buf.get(x, 4)
            assert cell == fill
            assert (cell.symbol, cell.fg, cell.bg) == ("界", Color.red(), Color.blue())
            assert cell.underline_color == Color.green()
            assert cell.modifier == Modifier.bold()
            assert cell.diff_option == CellDiffOption.forced_width(3)
            assert cell.skip
        fill_copy = buf.get(3, 4)
        fill_copy.set_symbol("X")
        assert buf.get(3, 4).symbol == "界"

    assert Buffer.filled(area, symbol="x").get_string(3, 4, 2) == "xx"
    default_fill = Buffer.filled(area)
    assert default_fill.get_string(3, 4, 2) == "  "
    assert default_fill.get(3, 4).merge_symbol("│", "exact").symbol == " "
    empty_fill = Buffer.filled(area, BufferCell())
    assert empty_fill.get(3, 4).merge_symbol("│", "exact").symbol == "│"
    with pytest.raises(TypeError):
        Buffer.filled(area, 123)
    with pytest.raises(TypeError):
        Buffer.filled(area, "x", cell=fill)


def test_set_span_uses_remaining_cell_width_and_returns_end_coordinates():
    buf = Buffer(Rect(10, 20, 6, 1))
    span = Span("ｶﾞX", Style().red())
    assert buf.set_span(10, 20, span) == (13, 20)
    assert buf.get(10, 20).symbol == "ｶﾞ"
    assert buf.get(10, 20).fg == Color.red()
    assert buf.get(11, 20).symbol == " "
    assert buf.get(12, 20).symbol == "X"

    buf.reset()
    assert buf.set_span(10, 20, span, max_width=1) == (10, 20)
    assert buf.get_string(10, 20, 6) == "      "
    assert buf.set_span(10, 20, span, 2) == (12, 20)
    assert buf.get(10, 20).symbol == "ｶﾞ"
    assert buf.get(12, 20).symbol == " "
    assert buf.set_span(15, 20, Span("界")) == (15, 20)
    assert buf.set_span(16, 20, Span("x")) == (16, 20)
    with pytest.raises(IndexError):
        buf.set_span(9, 20, span)
    with pytest.raises(IndexError):
        buf.set_span(10, 21, span)


def test_with_lines_auto_size_uses_the_same_width_as_rendering():
    buf = Buffer.with_lines(["ｶﾞ", "a", "ﾊﾟX"])
    assert (buf.area.width, buf.area.height) == (3, 3)
    assert buf.get(0, 0).symbol == "ｶﾞ"
    assert buf.get(0, 2).symbol == "ﾊﾟ"
    assert buf.get(2, 2).symbol == "X"
    split = Buffer.with_lines([[Span("ｶﾞ"), Span("x")]])
    assert split.area.width == 3
    assert split.get(2, 0).symbol == "x"
    assert Buffer.with_lines(["\n"]).area.width == 0


def test_existing_string_setters_still_accept_strings_and_styles():
    buf = Buffer(Rect(10, 20, 6, 1))
    assert buf.set_string(10, 20, "ok") is None
    assert buf.set_stringn(12, 20, "界x", 2, Style().blue()) == (14, 20)
    assert buf.get_string(10, 20, 2) == "ok"
    assert (buf.get(12, 20).symbol, buf.get(12, 20).fg) == ("界", Color.blue())
    assert buf.get(14, 20).symbol == " "


def test_cell_default_preserves_empty_symbol_merge_semantics_and_setters_chain():
    empty = BufferCell()
    explicit_space = BufferCell(" ")
    assert empty == explicit_space
    assert empty.merge_symbol("│", MergeStrategy.Exact) is empty
    assert empty.symbol == "│"
    assert explicit_space.merge_symbol("│", "EXACT") is explicit_space
    assert explicit_space.symbol == " "

    empty.reset()
    assert empty.merge_symbol("─", "fuzzy").symbol == "─"
    assert empty.set_symbol("│").merge_symbol("─", "exact").symbol == "┼"
    assert empty.set_char("x").set_fg(Color.red()).set_bg(Color.blue()) is empty
    assert empty.set_style(Style().italic()).set_diff_option(CellDiffOption.skip()) is empty
    assert empty.modifier == Modifier.italic()
    assert empty.diff_option == CellDiffOption.skip()
    assert empty.set_skip(True) is empty
    with pytest.raises(ValueError):
        empty.set_char("xy")
    assert empty.symbol == "x"
    with pytest.raises(ValueError):
        empty.merge_symbol("y", "unknown")
    with pytest.raises(TypeError):
        empty.merge_symbol("y", 123)
    assert empty.symbol == "x"


def test_cell_width_uses_upstream_width_and_forced_width():
    assert BufferCell().cell_width() == 1
    assert BufferCell("").cell_width() == 0
    assert BufferCell("e\u0301").cell_width() == 1
    assert BufferCell("界").cell_width() == 2
    assert BufferCell("ｶﾞ").cell_width() == 2
    assert BufferCell("\n").cell_width() == 1
    cell = BufferCell("界").set_diff_option(CellDiffOption.forced_width(5))
    assert cell.cell_width() == 5
    assert BufferCell("\n").set_diff_option(CellDiffOption.forced_width(2)).cell_width() == 2
    with pytest.raises(ValueError):
        CellDiffOption.forced_width(0)


def test_edit_cell_copies_back_only_on_success():
    buf = Buffer.empty(Rect(4, 5, 2, 1))
    retained = []

    def edit(cell):
        retained.append(cell)
        cell.set_symbol("A").set_fg(Color.red())

    assert buf.edit_cell(4, 5, edit) is None
    assert (buf.get(4, 5).symbol, buf.get(4, 5).fg) == ("A", Color.red())
    retained[0].set_symbol("B")
    assert buf.get(4, 5).symbol == "A"

    def fail(cell):
        cell.set_symbol("C")
        raise ValueError("callback failed")

    with pytest.raises(ValueError, match="callback failed"):
        buf.edit_cell(4, 5, fail)
    assert buf.get(4, 5).symbol == "A"
    with pytest.raises(TypeError):
        buf.edit_cell(4, 5, None)
    assert buf.get(4, 5).symbol == "A"
    with pytest.raises(RuntimeError):
        buf.edit_cell(4, 5, lambda cell: buf.get(4, 5))
    assert buf.get(4, 5).symbol == "A"
    with pytest.raises(IndexError):
        buf.edit_cell(3, 5, edit)

    detached = buf.cell_mut(5, 5)
    detached.set_symbol("D")
    assert buf.get(5, 5).symbol == " "
    buf.set_cell(5, 5, detached)
    assert buf.get(5, 5).symbol == "D"


def test_modifier_bit_operations_and_style_modifier_introspection():
    bold = Modifier.bold()
    italic = Modifier.italic()
    both = bold | italic
    assert both == Modifier.from_bits(both.bits())
    assert both != bold
    assert both.contains(bold)
    assert not bold.contains(both)
    assert both.intersects(italic)
    assert not bold.intersects(italic)
    assert (both ^ bold) == italic
    assert (both - italic) == bold
    assert (bold & ~bold).is_empty()
    assert (bold | ~bold).is_all()
    assert Modifier.empty() == Modifier()
    assert Modifier.from_bits(0) == Modifier.empty()
    assert Modifier.from_bits(0x200) is None
    assert Modifier.from_bits(Modifier.all().bits()).is_all()
    with pytest.raises(OverflowError):
        Modifier.from_bits(-1)

    style = Style().bold().italic().not_bold()
    assert style.added_modifiers == italic
    assert style.removed_modifiers == bold
    assert not style.has_modifier(bold)
    assert Style.reset().removed_modifiers.is_all()
    cell = BufferCell("x").set_style(Style().bold()).set_style(style)
    assert cell.modifier == italic


@pytest.mark.parametrize(
    "name",
    [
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
    ],
)
def test_named_color_inspection_and_style_shortcuts(name):
    color = getattr(Color, name)()
    assert color.variant == name
    assert color.rgb_components is None
    assert color.index is None
    original = Style()
    assert getattr(original, name)().foreground == color
    assert getattr(original, f"on_{name}")().background == color
    assert original.foreground is None
    assert original.background is None


@pytest.mark.parametrize(
    "name",
    [
        "bold",
        "dim",
        "italic",
        "underlined",
        "slow_blink",
        "rapid_blink",
        "reversed",
        "hidden",
        "crossed_out",
    ],
)
def test_not_modifier_shortcuts_remove_flags(name):
    modifier = getattr(Modifier, name)()
    original = getattr(Style(), name)()
    result = getattr(original, f"not_{name}")()
    assert original.added_modifiers == modifier
    assert result.added_modifiers.is_empty()
    assert result.removed_modifiers == modifier


def test_color_rgb_and_indexed_components():
    rgb = Color.rgb(1, 128, 255)
    assert rgb.variant == "rgb"
    assert rgb.rgb_components == (1, 128, 255)
    assert rgb.index is None
    indexed = Color.indexed(255)
    assert indexed.variant == "indexed"
    assert indexed.index == 255
    assert indexed.rgb_components is None
    assert Color.reset().variant == "reset"


@pytest.mark.parametrize(
    ("cls", "length", "names"),
    [
        (
            Palette,
            11,
            ("c50", "c100", "c200", "c300", "c400", "c500", "c600", "c700", "c800", "c900", "c950"),
        ),
        (
            NonAccentedPalette,
            10,
            ("c50", "c100", "c200", "c300", "c400", "c500", "c600", "c700", "c800", "c900"),
        ),
        (
            AccentedPalette,
            14,
            (
                "c50", "c100", "c200", "c300", "c400", "c500", "c600",
                "c700", "c800", "c900", "a100", "a200", "a400", "a700",
            ),
        ),
    ],
)
def test_palette_from_variants_validates_and_maps_each_shade(cls, length, names):
    variants = [0xFF010000 + i for i in range(length)]
    palette = cls.from_variants(variants)
    for i, name in enumerate(names):
        assert getattr(palette, name) == Color.rgb(1, 0, i)
    with pytest.raises(ValueError):
        cls.from_variants(variants[:-1])
    with pytest.raises(ValueError):
        cls.from_variants(variants + [0])
    with pytest.raises(OverflowError):
        cls.from_variants([-1] * length)
    with pytest.raises(TypeError):
        cls.from_variants(["red"] * length)
