# Text and styling

[Index](README.md) · [Behavior and limits](behavior.md)

## `Color`

A terminal colour value.

**Behavior:** `from_hsl` uses hue in degrees and saturation/lightness in 0–1; `from_hsluv` uses hue in degrees and saturation/lightness in 0–100. Both wrap hue and clamp saturation/lightness. `rgb_components` is `None` for non-RGB colors.

- `variant: str` — read-only property. Variant name: a named colour, `"indexed"`, or `"rgb"`.
- `rgb_components: tuple[int, int, int] | None` — read-only property. RGB components, or `None` for other variants.
- `index: int | None` — read-only property. Palette index, or `None` for other variants.
- `reset() -> Color` — static; The terminal default/reset colour.
- `black() -> Color` — static; Return the named terminal color.
- `red() -> Color` — static; Return the named terminal color.
- `green() -> Color` — static; Return the named terminal color.
- `yellow() -> Color` — static; Return the named terminal color.
- `blue() -> Color` — static; Return the named terminal color.
- `magenta() -> Color` — static; Return the named terminal color.
- `cyan() -> Color` — static; Return the named terminal color.
- `gray() -> Color` — static; Return the named terminal color.
- `dark_gray() -> Color` — static; Return the named terminal color.
- `light_red() -> Color` — static; Return the named terminal color.
- `light_green() -> Color` — static; Return the named terminal color.
- `light_yellow() -> Color` — static; Return the named terminal color.
- `light_blue() -> Color` — static; Return the named terminal color.
- `light_magenta() -> Color` — static; Return the named terminal color.
- `light_cyan() -> Color` — static; Return the named terminal color.
- `white() -> Color` — static; Return the named terminal color.
- `indexed(index: int) -> Color` — static; 256-colour indexed palette entry.
- `rgb(r: int, g: int, b: int) -> Color` — static; True-colour RGB value.
- `from_u32(value: int) -> Color` — static; Build an RGB colour from a packed `0x00RRGGBB` integer.
- `from_hsl(hue: float, saturation: float, lightness: float) -> Color` — static; Build an RGB colour from HSL components.
- `from_hsluv(hue: float, saturation: float, lightness: float) -> Color` — static; Build an RGB colour from HSLuv components.
- `from_str(text: str) -> Color` — static; Parse named colors, decimal indexes, `#RRGGBB`, `#RGB`, `indexed:<n>`, or `rgb:<r>,<g>,<b>`; invalid text raises `ParseColorError`.
- `parse(text: str) -> Color` — static; Alias for `Color.from_str`.

## `Modifier`

Bitfield of text modifiers (bold, italic, underlined, …).

- `Modifier()` — constructor
- `from_bits(bits: int) -> Modifier | None` — static; Build a modifier set from known bits, or return `None` for unknown bits.
- `empty() -> Modifier` — static; An empty modifier set.
- `all() -> Modifier` — static; All known modifier flags.
- `bold() -> Modifier` — static; Return a set containing this modifier.
- `dim() -> Modifier` — static; Return a set containing this modifier.
- `italic() -> Modifier` — static; Return a set containing this modifier.
- `underlined() -> Modifier` — static; Return a set containing this modifier.
- `slow_blink() -> Modifier` — static; Return a set containing this modifier.
- `rapid_blink() -> Modifier` — static; Return a set containing this modifier.
- `reversed() -> Modifier` — static; Return a set containing this modifier.
- `hidden() -> Modifier` — static; Return a set containing this modifier.
- `crossed_out() -> Modifier` — static; Return a set containing this modifier.
- `__or__(other: Modifier, /) -> Modifier` — Return self|value.
- `__and__(other: Modifier, /) -> Modifier` — Return self&value.
- `__xor__(other: Modifier, /) -> Modifier` — Return self^value.
- `__sub__(other: Modifier, /) -> Modifier` — Return self-value.
- `__ror__(other: Modifier, /) -> Modifier` — Return value|self.
- `__rand__(other: Modifier, /) -> Modifier` — Return value&self.
- `__rxor__(other: Modifier, /) -> Modifier` — Return value^self.
- `__rsub__(other: Modifier, /) -> Modifier` — Return value-self.
- `__invert__() -> Modifier` — ~self
- `contains(other: Modifier) -> bool` — `True` when all flags in `other` are present.
- `intersects(other: Modifier) -> bool` — `True` when at least one flag in `other` is present.
- `is_empty() -> bool` — Return whether no modifier flags are set.
- `is_all() -> bool` — Return whether all modifier flags are set.
- `bits() -> int` — Raw bit representation.

## `Style`

A complete style descriptor: foreground colour, background colour, modifiers.

**Behavior:** Style builders return new styles. Named color methods set the foreground; `on_*` methods set the background; `not_*` methods remove modifiers.

- `Style()` — constructor
- `fg(color: Color) -> Style` — Set the foreground colour.
- `bg(color: Color) -> Style` — Set the background colour.
- `add_modifier(modifier: Modifier) -> Style` — Add a modifier (bold, italic, …).
- `remove_modifier(modifier: Modifier) -> Style` — Remove a modifier.
- `patch(other: Style) -> Style` — Patch this style with another, overriding only set fields.
- `bold() -> Style` — Return a style that adds this modifier.
- `italic() -> Style` — Return a style that adds this modifier.
- `underlined() -> Style` — Return a style that adds this modifier.
- `dim() -> Style` — Return a style that adds this modifier.
- `reversed() -> Style` — Return a style that adds this modifier.
- `hidden() -> Style` — Return a style that adds this modifier.
- `crossed_out() -> Style` — Return a style that adds this modifier.
- `slow_blink() -> Style` — Return a style that adds this modifier.
- `rapid_blink() -> Style` — Return a style that adds this modifier.
- `not_bold() -> Style` — Return a style that removes this modifier.
- `not_dim() -> Style` — Return a style that removes this modifier.
- `not_italic() -> Style` — Return a style that removes this modifier.
- `not_underlined() -> Style` — Return a style that removes this modifier.
- `not_slow_blink() -> Style` — Return a style that removes this modifier.
- `not_rapid_blink() -> Style` — Return a style that removes this modifier.
- `not_reversed() -> Style` — Return a style that removes this modifier.
- `not_hidden() -> Style` — Return a style that removes this modifier.
- `not_crossed_out() -> Style` — Return a style that removes this modifier.
- `black() -> Style` — Return a style with this foreground color.
- `red() -> Style` — Return a style with this foreground color.
- `green() -> Style` — Return a style with this foreground color.
- `yellow() -> Style` — Return a style with this foreground color.
- `blue() -> Style` — Return a style with this foreground color.
- `magenta() -> Style` — Return a style with this foreground color.
- `cyan() -> Style` — Return a style with this foreground color.
- `gray() -> Style` — Return a style with this foreground color.
- `dark_gray() -> Style` — Return a style with this foreground color.
- `light_red() -> Style` — Return a style with this foreground color.
- `light_green() -> Style` — Return a style with this foreground color.
- `light_yellow() -> Style` — Return a style with this foreground color.
- `light_blue() -> Style` — Return a style with this foreground color.
- `light_magenta() -> Style` — Return a style with this foreground color.
- `light_cyan() -> Style` — Return a style with this foreground color.
- `white() -> Style` — Return a style with this foreground color.
- `on_black() -> Style` — Return a style with this background color.
- `on_red() -> Style` — Return a style with this background color.
- `on_green() -> Style` — Return a style with this background color.
- `on_yellow() -> Style` — Return a style with this background color.
- `on_blue() -> Style` — Return a style with this background color.
- `on_magenta() -> Style` — Return a style with this background color.
- `on_cyan() -> Style` — Return a style with this background color.
- `on_gray() -> Style` — Return a style with this background color.
- `on_dark_gray() -> Style` — Return a style with this background color.
- `on_light_red() -> Style` — Return a style with this background color.
- `on_light_green() -> Style` — Return a style with this background color.
- `on_light_yellow() -> Style` — Return a style with this background color.
- `on_light_blue() -> Style` — Return a style with this background color.
- `on_light_magenta() -> Style` — Return a style with this background color.
- `on_light_cyan() -> Style` — Return a style with this background color.
- `on_white() -> Style` — Return a style with this background color.
- `foreground: Color | None` — read-only property. Return the foreground colour, or `None` if unset.
- `background: Color | None` — read-only property. Return the background colour, or `None` if unset.
- `added_modifiers: Modifier` — read-only property. Modifier flags this style adds.
- `removed_modifiers: Modifier` — read-only property. Modifier flags this style removes.
- `reset() -> Style` — static; Return a `Style` that resets every property.
- `underline_color(color: Color) -> Style` — Get the underline colour, or build a new `Style` with one.
- `underline_color(color: None=None) -> Color | None` — Get the underline colour, or build a new `Style` with one.
- `has_modifier(modifier: Modifier) -> bool` — Return `True` if `modifier` is applied to this style.

## `Span`

**Behavior:** Text builders return new spans. `width` uses upstream Unicode string-width semantics; `rendered_width` measures non-control buffer cells.

- `Span(content: str, style: Style | None=None)` — constructor
- `content: str` — read-only property.
- `style: Style | None` — read-only property. A copy of the explicitly assigned style, or `None`.
- `styled(style: Style) -> Span` — Return a copy with the specified style.
- `from_styled(content: str, style: Style) -> Span` — static; Construct a styled span without colliding with the `styled()` builder.
- `with_content(content: str) -> Span` — Return a copy with different content, preserving the style.
- `width() -> int` — Return the upstream Unicode string width, not necessarily rendered cell width.
- `rendered_width() -> int` — Sum ratatui's cell widths for this span's non-control graphemes.
- `__str__() -> str` — Return str(self).
- `raw(content: str) -> Span` — static; Create a span with the default (unstyled) style.
- `patch_style(style: Style) -> Span` — Patch this span's style with `style`, overriding only the fields `style` sets.
- `reset_style() -> Span` — Reset this span's style — equivalent to `patch_style(Style.reset())`.
- `styled_graphemes(base_style: Style | None=None) -> list[StyledGrapheme]` — Split this span into grapheme clusters, each paired with its resolved `Style`.
- `into_left_aligned_line() -> Line` — Convert this span into a left-aligned `Line`.
- `to_left_aligned_line() -> Line` — Upstream alias of `into_left_aligned_line()` (deprecated in Rust).
- `into_centered_line() -> Line` — Convert this span into a centered `Line`.
- `to_centered_line() -> Line` — Upstream alias of `into_centered_line()` (deprecated in Rust).
- `into_right_aligned_line() -> Line` — Convert this span into a right-aligned `Line`.
- `to_right_aligned_line() -> Line` — Upstream alias of `into_right_aligned_line()` (deprecated in Rust).

## `Line`

**Behavior:** Text builders return new lines; `push_span` and `set_span` mutate the line. `width` uses upstream Unicode string-width semantics; `rendered_width` measures non-control buffer cells.

- `Line(spans: list[Span] | None=None, style: Style | None=None)` — constructor
- `from_string(s: str) -> Line` — static; Create a line from the string; embedded newlines are removed.
- `from_styled(content: str, style: Style) -> Line` — static; Construct a styled line without colliding with the `styled()` builder.
- `left_aligned() -> Line` — Return a copy aligned to the left.
- `centered() -> Line` — Return a centered copy.
- `right_aligned() -> Line` — Return a copy aligned to the right.
- `styled(style: Style) -> Line` — Return a copy with the specified style.
- `push_span(span: Span | str) -> None` — Append a `Span` or a string.
- `set_span(index: int, span: Span | str) -> None` — Replace a span by index; negative indices count from the end.
- `with_spans(spans: list[Span]) -> Line` — Return a copy with the supplied spans.
- `current_style: Style | None` — read-only property. The line's explicitly assigned style, if any.
- `current_alignment: str | None` — read-only property. The line's explicitly assigned alignment, if any.
- `spans: list[Span]` — read-only property. A snapshot of the spans; use `set_span()` to edit this line.
- `width() -> int` — Sum the upstream Unicode string widths of the individual spans.
- `rendered_width() -> int` — Sum non-control grapheme cell widths across the spans.
- `__str__() -> str` — Return str(self).
- `raw(content: str) -> Line` — static; Create a line from raw content with the default style.
- `style(style: Style) -> Line` — Replace this line's style, discarding any previous style.
- `alignment(alignment: Alignment | HorizontalAlignment | str) -> Line` — Set the alignment of this line.
- `patch_style(style: Style) -> Line` — Patch this line's style with `style`, overriding only the fields `style` sets.
- `reset_style() -> Line` — Reset this line's style — equivalent to `patch_style(Style.reset())`.
- `styled_graphemes(base_style: Style | None=None) -> list[StyledGrapheme]` — Split this line into grapheme clusters, each paired with its resolved `Style`.

## `Text`

**Behavior:** Text builders return new values; `push_*` and `set_line` mutate the text. `width` uses upstream Unicode string-width semantics; `rendered_width` measures non-control buffer cells.

- `Text(lines: list[Line] | None=None, style: Style | None=None)` — constructor
- `from_string(s: str) -> Text` — static; Create text by splitting the string into lines.
- `from_styled(content: str, style: Style) -> Text` — static; Construct styled text without colliding with the `styled()` builder.
- `from_masked(value: Masked) -> Text` — static; Convert a masked value to text without exposing the original string.
- `push_line(line: Line | Span | str) -> None` — Append a `Line`, `Span`, or string as one line.
- `set_line(index: int, line: Line | Span | str) -> None` — Replace a line by index; negative indices count from the end.
- `with_lines(lines: list[Line]) -> Text` — Return a copy with the supplied lines.
- `push_str(s: str) -> None` — Append a string as one line, removing any embedded newlines.
- `height: int` — read-only property. Number of lines.
- `width() -> int` — Maximum upstream Unicode string width among the lines.
- `rendered_width() -> int` — Maximum non-control grapheme cell width among the lines.
- `centered() -> Text` — Return a centered copy.
- `right_aligned() -> Text` — Return a copy aligned to the right.
- `styled(style: Style) -> Text` — Return a copy with the specified style.
- `lines: list[Line]` — read-only property. A snapshot of the lines; use `set_line()` to edit this text.
- `current_style: Style | None` — read-only property. The text's explicitly assigned style, if any.
- `current_alignment: str | None` — read-only property. The text's explicitly assigned alignment, if any.
- `__str__() -> str` — Return str(self).
- `raw(content: str) -> Text` — static; Create text from raw content, splitting it into lines.
- `style(style: Style) -> Text` — Replace this text's style, discarding any previous style.
- `patch_style(style: Style) -> Text` — Patch this text's style with `style`, overriding only the fields `style` sets.
- `reset_style() -> Text` — Reset this text's style — equivalent to `patch_style(Style.reset())`.
- `alignment(alignment: Alignment | HorizontalAlignment | str) -> Text` — Set the alignment of this text.
- `left_aligned() -> Text` — Left-align this text (shortcut for `alignment("left")`).
- `push_span(span: Span | str) -> None` — Append a `Span` or string to the last line, creating a line if needed.

## `StyledGrapheme`

A single grapheme cluster paired with the style it renders with.

- `StyledGrapheme(symbol: str, style: Style | None=None)` — constructor
- `symbol: str` — read-only property. The grapheme cluster, e.g. `"a"` or `"👍"`.
- `style: Style` — read-only property. The resolved style for this grapheme.
- `is_whitespace() -> bool` — Whether the symbol is whitespace (zero-width space counts; NBSP does not).
- `__repr__() -> str` — Return repr(self).

## `Masked`

A string that is masked when displayed — useful for password fields.

- `Masked(value: str, mask_char: str)` — constructor
- `mask_char() -> str` — The character every displayed character is replaced with.
- `value() -> str` — The masked value — one `mask_char` per character of the original string.
- `to_text() -> Text` — Convert to renderable text containing only the masked value.
- `__str__() -> str` — Return str(self).
- `__repr__() -> str` — Return repr(self).
