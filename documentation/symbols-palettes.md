# Symbols and palettes

[Index](README.md) · [Behavior and limits](behavior.md)

## `BorderSet`

A complete set of border-drawing symbols (`symbols::border::Set`).

- `BorderSet(top_left: str | None=None, top_right: str | None=None, bottom_left: str | None=None, bottom_right: str | None=None, vertical_left: str | None=None, vertical_right: str | None=None, horizontal_top: str | None=None, horizontal_bottom: str | None=None)` — constructor
- `top_left: str` — read-only property. Top-left corner symbol.
- `top_right: str` — read-only property. Top-right corner symbol.
- `bottom_left: str` — read-only property. Bottom-left corner symbol.
- `bottom_right: str` — read-only property. Bottom-right corner symbol.
- `vertical_left: str` — read-only property. Left vertical edge symbol.
- `vertical_right: str` — read-only property. Right vertical edge symbol.
- `horizontal_top: str` — read-only property. Top horizontal edge symbol.
- `horizontal_bottom: str` — read-only property. Bottom horizontal edge symbol.

## `BarSet`

A set of bar symbols (`symbols::bar::Set`).

- `BarSet(full: str | None=None, seven_eighths: str | None=None, three_quarters: str | None=None, five_eighths: str | None=None, half: str | None=None, three_eighths: str | None=None, one_quarter: str | None=None, one_eighth: str | None=None, empty: str | None=None)` — constructor
- `full: str` — read-only property. Full bar symbol.
- `seven_eighths: str` — read-only property. Seven-eighths bar symbol.
- `three_quarters: str` — read-only property. Three-quarters bar symbol.
- `five_eighths: str` — read-only property. Five-eighths bar symbol.
- `half: str` — read-only property. Half bar symbol.
- `three_eighths: str` — read-only property. Three-eighths bar symbol.
- `one_quarter: str` — read-only property. One-quarter bar symbol.
- `one_eighth: str` — read-only property. One-eighth bar symbol.
- `empty: str` — read-only property. Empty (zero) symbol.

## `ScrollbarSet`

A set of scrollbar symbols (`symbols::scrollbar::Set`).

- `ScrollbarSet(track: str | None=None, thumb: str | None=None, begin: str | None=None, end: str | None=None)` — constructor
- `track: str` — read-only property. Track symbol (the line the thumb slides along).
- `thumb: str` — read-only property. Thumb symbol (the moving part).
- `begin: str` — read-only property. Begin symbol (arrow at the start of the track).
- `end: str` — read-only property. End symbol (arrow at the end of the track).

## `BlockSet`

A set of block (fractional fill) symbols (`symbols::block::Set`).

- `BlockSet(full: str | None=None, seven_eighths: str | None=None, three_quarters: str | None=None, five_eighths: str | None=None, half: str | None=None, three_eighths: str | None=None, one_quarter: str | None=None, one_eighth: str | None=None, empty: str | None=None)` — constructor
- `full: str` — read-only property. Full block symbol.
- `seven_eighths: str` — read-only property. Seven-eighths block symbol.
- `three_quarters: str` — read-only property. Three-quarters block symbol.
- `five_eighths: str` — read-only property. Five-eighths block symbol.
- `half: str` — read-only property. Half block symbol.
- `three_eighths: str` — read-only property. Three-eighths block symbol.
- `one_quarter: str` — read-only property. One-quarter block symbol.
- `one_eighth: str` — read-only property. One-eighth block symbol.
- `empty: str` — read-only property. Empty (unfilled) symbol.

## `LineSet`

A complete set of line-drawing symbols (`symbols::line::Set`).

- `LineSet(vertical: str | None=None, horizontal: str | None=None, top_right: str | None=None, top_left: str | None=None, bottom_right: str | None=None, bottom_left: str | None=None, vertical_left: str | None=None, vertical_right: str | None=None, horizontal_down: str | None=None, horizontal_up: str | None=None, cross: str | None=None)` — constructor
- `vertical: str` — read-only property. Vertical line symbol.
- `horizontal: str` — read-only property. Horizontal line symbol.
- `top_right: str` — read-only property. Top-right corner symbol.
- `top_left: str` — read-only property. Top-left corner symbol.
- `bottom_right: str` — read-only property. Bottom-right corner symbol.
- `bottom_left: str` — read-only property. Bottom-left corner symbol.
- `vertical_left: str` — read-only property. Junction with a line leaving to the left.
- `vertical_right: str` — read-only property. Junction with a line leaving to the right.
- `horizontal_down: str` — read-only property. Junction with a line going down.
- `horizontal_up: str` — read-only property. Junction with a line going up.
- `cross: str` — read-only property. Four-way crossing symbol.

## `Palette`

A Tailwind CSS colour palette (`style::palette::tailwind::Palette`).

- `Palette(c50: Color | None=None, c100: Color | None=None, c200: Color | None=None, c300: Color | None=None, c400: Color | None=None, c500: Color | None=None, c600: Color | None=None, c700: Color | None=None, c800: Color | None=None, c900: Color | None=None, c950: Color | None=None)` — constructor
- `from_variants(variants: Sequence[int]) -> Palette` — static; Create a palette from eleven packed RGB values in shade order.
- `c50: Color` — read-only property. Shade 50 (lightest).
- `c100: Color` — read-only property. Shade 100.
- `c200: Color` — read-only property. Shade 200.
- `c300: Color` — read-only property. Shade 300.
- `c400: Color` — read-only property. Shade 400.
- `c500: Color` — read-only property. Shade 500 (the base colour).
- `c600: Color` — read-only property. Shade 600.
- `c700: Color` — read-only property. Shade 700.
- `c800: Color` — read-only property. Shade 800.
- `c900: Color` — read-only property. Shade 900.
- `c950: Color` — read-only property. Shade 950 (darkest).

## `AccentedPalette`

A Material Design palette with accent colours (`style::palette::material::AccentedPalette`).

- `AccentedPalette(c50: Color | None=None, c100: Color | None=None, c200: Color | None=None, c300: Color | None=None, c400: Color | None=None, c500: Color | None=None, c600: Color | None=None, c700: Color | None=None, c800: Color | None=None, c900: Color | None=None, a100: Color | None=None, a200: Color | None=None, a400: Color | None=None, a700: Color | None=None)` — constructor
- `from_variants(variants: Sequence[int]) -> AccentedPalette` — static; Create a palette from ten packed RGB shades followed by four accents.
- `c50: Color` — read-only property. Shade 50 (lightest).
- `c100: Color` — read-only property. Shade 100.
- `c200: Color` — read-only property. Shade 200.
- `c300: Color` — read-only property. Shade 300.
- `c400: Color` — read-only property. Shade 400.
- `c500: Color` — read-only property. Shade 500 (the base colour).
- `c600: Color` — read-only property. Shade 600.
- `c700: Color` — read-only property. Shade 700.
- `c800: Color` — read-only property. Shade 800.
- `c900: Color` — read-only property. Shade 900 (darkest base shade).
- `a100: Color` — read-only property. Accent shade 100.
- `a200: Color` — read-only property. Accent shade 200.
- `a400: Color` — read-only property. Accent shade 400.
- `a700: Color` — read-only property. Accent shade 700.

## `NonAccentedPalette`

A Material Design palette without accent colours (`style::palette::material::NonAccentedPalette`).

- `NonAccentedPalette(c50: Color | None=None, c100: Color | None=None, c200: Color | None=None, c300: Color | None=None, c400: Color | None=None, c500: Color | None=None, c600: Color | None=None, c700: Color | None=None, c800: Color | None=None, c900: Color | None=None)` — constructor
- `from_variants(variants: Sequence[int]) -> NonAccentedPalette` — static; Create a palette from ten packed RGB values in shade order.
- `c50: Color` — read-only property. Shade 50 (lightest).
- `c100: Color` — read-only property. Shade 100.
- `c200: Color` — read-only property. Shade 200.
- `c300: Color` — read-only property. Shade 300.
- `c400: Color` — read-only property. Shade 400.
- `c500: Color` — read-only property. Shade 500 (the base colour).
- `c600: Color` — read-only property. Shade 600.
- `c700: Color` — read-only property. Shade 700.
- `c800: Color` — read-only property. Shade 800.
- `c900: Color` — read-only property. Shade 900 (darkest).

## `MergeStrategy`

How two overlapping symbols should be merged.

- `Replace: MergeStrategy` — class attribute.
- `Exact: MergeStrategy` — class attribute.
- `Fuzzy: MergeStrategy` — class attribute.
- `merge(prev: str, next: str) -> str` — Merge the `prev` symbol into the `next` symbol using this strategy.

## Constants

Names are exported from `pytatui`. String values are shown literally; symbol sets and palettes expose their fields through their respective classes. Pixel tables are lists indexed by their pattern bit mask.

- `BAR_FULL: str = '█'`
- `BAR_SEVEN_EIGHTHS: str = '▇'`
- `BAR_THREE_QUARTERS: str = '▆'`
- `BAR_FIVE_EIGHTHS: str = '▅'`
- `BAR_HALF: str = '▄'`
- `BAR_THREE_EIGHTHS: str = '▃'`
- `BAR_ONE_QUARTER: str = '▂'`
- `BAR_ONE_EIGHTH: str = '▁'`
- `BAR_THREE_LEVELS: BarSet`
- `BAR_NINE_LEVELS: BarSet`
- `BLOCK_FULL: str = '█'`
- `BLOCK_SEVEN_EIGHTHS: str = '▉'`
- `BLOCK_THREE_QUARTERS: str = '▊'`
- `BLOCK_FIVE_EIGHTHS: str = '▋'`
- `BLOCK_HALF: str = '▌'`
- `BLOCK_THREE_EIGHTHS: str = '▍'`
- `BLOCK_ONE_QUARTER: str = '▎'`
- `BLOCK_ONE_EIGHTH: str = '▏'`
- `BLOCK_THREE_LEVELS: BlockSet`
- `BLOCK_NINE_LEVELS: BlockSet`
- `BORDER_PLAIN: BorderSet`
- `BORDER_ROUNDED: BorderSet`
- `BORDER_DOUBLE: BorderSet`
- `BORDER_THICK: BorderSet`
- `BORDER_LIGHT_DOUBLE_DASHED: BorderSet`
- `BORDER_HEAVY_DOUBLE_DASHED: BorderSet`
- `BORDER_LIGHT_TRIPLE_DASHED: BorderSet`
- `BORDER_HEAVY_TRIPLE_DASHED: BorderSet`
- `BORDER_LIGHT_QUADRUPLE_DASHED: BorderSet`
- `BORDER_HEAVY_QUADRUPLE_DASHED: BorderSet`
- `BORDER_QUADRANT_OUTSIDE: BorderSet`
- `BORDER_QUADRANT_INSIDE: BorderSet`
- `BORDER_ONE_EIGHTH_WIDE: BorderSet`
- `BORDER_ONE_EIGHTH_TALL: BorderSet`
- `BORDER_PROPORTIONAL_WIDE: BorderSet`
- `BORDER_PROPORTIONAL_TALL: BorderSet`
- `BORDER_FULL: BorderSet`
- `BORDER_EMPTY: BorderSet`
- `BORDER_QUADRANT_TOP_LEFT: str = '▘'`
- `BORDER_QUADRANT_TOP_RIGHT: str = '▝'`
- `BORDER_QUADRANT_BOTTOM_LEFT: str = '▖'`
- `BORDER_QUADRANT_BOTTOM_RIGHT: str = '▗'`
- `BORDER_QUADRANT_TOP_HALF: str = '▀'`
- `BORDER_QUADRANT_BOTTOM_HALF: str = '▄'`
- `BORDER_QUADRANT_LEFT_HALF: str = '▌'`
- `BORDER_QUADRANT_RIGHT_HALF: str = '▐'`
- `BORDER_QUADRANT_TOP_LEFT_BOTTOM_LEFT_BOTTOM_RIGHT: str = '▙'`
- `BORDER_QUADRANT_TOP_LEFT_TOP_RIGHT_BOTTOM_LEFT: str = '▛'`
- `BORDER_QUADRANT_TOP_LEFT_TOP_RIGHT_BOTTOM_RIGHT: str = '▜'`
- `BORDER_QUADRANT_TOP_RIGHT_BOTTOM_LEFT_BOTTOM_RIGHT: str = '▟'`
- `BORDER_QUADRANT_TOP_LEFT_BOTTOM_RIGHT: str = '▚'`
- `BORDER_QUADRANT_TOP_RIGHT_BOTTOM_LEFT: str = '▞'`
- `BORDER_QUADRANT_BLOCK: str = '█'`
- `BORDER_ONE_EIGHTH_TOP_EIGHT: str = '▔'`
- `BORDER_ONE_EIGHTH_BOTTOM_EIGHT: str = '▁'`
- `BORDER_ONE_EIGHTH_LEFT_EIGHT: str = '▏'`
- `BORDER_ONE_EIGHTH_RIGHT_EIGHT: str = '▕'`
- `LINE_NORMAL: LineSet`
- `LINE_ROUNDED: LineSet`
- `LINE_DOUBLE: LineSet`
- `LINE_THICK: LineSet`
- `LINE_LIGHT_DOUBLE_DASHED: LineSet`
- `LINE_HEAVY_DOUBLE_DASHED: LineSet`
- `LINE_LIGHT_TRIPLE_DASHED: LineSet`
- `LINE_HEAVY_TRIPLE_DASHED: LineSet`
- `LINE_LIGHT_QUADRUPLE_DASHED: LineSet`
- `LINE_HEAVY_QUADRUPLE_DASHED: LineSet`
- `LINE_VERTICAL: str = '│'`
- `LINE_DOUBLE_VERTICAL: str = '║'`
- `LINE_THICK_VERTICAL: str = '┃'`
- `LINE_LIGHT_DOUBLE_DASH_VERTICAL: str = '╎'`
- `LINE_HEAVY_DOUBLE_DASH_VERTICAL: str = '╏'`
- `LINE_LIGHT_TRIPLE_DASH_VERTICAL: str = '┆'`
- `LINE_HEAVY_TRIPLE_DASH_VERTICAL: str = '┇'`
- `LINE_LIGHT_QUADRUPLE_DASH_VERTICAL: str = '┊'`
- `LINE_HEAVY_QUADRUPLE_DASH_VERTICAL: str = '┋'`
- `LINE_HORIZONTAL: str = '─'`
- `LINE_DOUBLE_HORIZONTAL: str = '═'`
- `LINE_THICK_HORIZONTAL: str = '━'`
- `LINE_LIGHT_DOUBLE_DASH_HORIZONTAL: str = '╌'`
- `LINE_HEAVY_DOUBLE_DASH_HORIZONTAL: str = '╍'`
- `LINE_LIGHT_TRIPLE_DASH_HORIZONTAL: str = '┄'`
- `LINE_HEAVY_TRIPLE_DASH_HORIZONTAL: str = '┅'`
- `LINE_LIGHT_QUADRUPLE_DASH_HORIZONTAL: str = '┈'`
- `LINE_HEAVY_QUADRUPLE_DASH_HORIZONTAL: str = '┉'`
- `LINE_TOP_RIGHT: str = '┐'`
- `LINE_ROUNDED_TOP_RIGHT: str = '╮'`
- `LINE_DOUBLE_TOP_RIGHT: str = '╗'`
- `LINE_THICK_TOP_RIGHT: str = '┓'`
- `LINE_TOP_LEFT: str = '┌'`
- `LINE_ROUNDED_TOP_LEFT: str = '╭'`
- `LINE_DOUBLE_TOP_LEFT: str = '╔'`
- `LINE_THICK_TOP_LEFT: str = '┏'`
- `LINE_BOTTOM_RIGHT: str = '┘'`
- `LINE_ROUNDED_BOTTOM_RIGHT: str = '╯'`
- `LINE_DOUBLE_BOTTOM_RIGHT: str = '╝'`
- `LINE_THICK_BOTTOM_RIGHT: str = '┛'`
- `LINE_BOTTOM_LEFT: str = '└'`
- `LINE_ROUNDED_BOTTOM_LEFT: str = '╰'`
- `LINE_DOUBLE_BOTTOM_LEFT: str = '╚'`
- `LINE_THICK_BOTTOM_LEFT: str = '┗'`
- `LINE_VERTICAL_LEFT: str = '┤'`
- `LINE_DOUBLE_VERTICAL_LEFT: str = '╣'`
- `LINE_THICK_VERTICAL_LEFT: str = '┫'`
- `LINE_VERTICAL_RIGHT: str = '├'`
- `LINE_DOUBLE_VERTICAL_RIGHT: str = '╠'`
- `LINE_THICK_VERTICAL_RIGHT: str = '┣'`
- `LINE_HORIZONTAL_DOWN: str = '┬'`
- `LINE_DOUBLE_HORIZONTAL_DOWN: str = '╦'`
- `LINE_THICK_HORIZONTAL_DOWN: str = '┳'`
- `LINE_HORIZONTAL_UP: str = '┴'`
- `LINE_DOUBLE_HORIZONTAL_UP: str = '╩'`
- `LINE_THICK_HORIZONTAL_UP: str = '┻'`
- `LINE_CROSS: str = '┼'`
- `LINE_DOUBLE_CROSS: str = '╬'`
- `LINE_THICK_CROSS: str = '╋'`
- `SCROLLBAR_DOUBLE_VERTICAL: ScrollbarSet`
- `SCROLLBAR_DOUBLE_HORIZONTAL: ScrollbarSet`
- `SCROLLBAR_VERTICAL: ScrollbarSet`
- `SCROLLBAR_HORIZONTAL: ScrollbarSet`
- `SHADE_EMPTY: str = ' '`
- `SHADE_LIGHT: str = '░'`
- `SHADE_MEDIUM: str = '▒'`
- `SHADE_DARK: str = '▓'`
- `SHADE_FULL: str = '█'`
- `HALF_BLOCK_UPPER: str = '▀'`
- `HALF_BLOCK_LOWER: str = '▄'`
- `HALF_BLOCK_FULL: str = '█'`
- `DOT: str = '•'`
- `BRAILLE: list[str]; length 256`
- `PIXEL_QUADRANTS: list[str]; length 16`
- `PIXEL_SEXTANTS: list[str]; length 64`
- `PIXEL_OCTANTS: list[str]; length 256`
- `TAILWIND_SLATE: Palette`
- `TAILWIND_GRAY: Palette`
- `TAILWIND_ZINC: Palette`
- `TAILWIND_NEUTRAL: Palette`
- `TAILWIND_STONE: Palette`
- `TAILWIND_RED: Palette`
- `TAILWIND_ORANGE: Palette`
- `TAILWIND_AMBER: Palette`
- `TAILWIND_YELLOW: Palette`
- `TAILWIND_LIME: Palette`
- `TAILWIND_GREEN: Palette`
- `TAILWIND_EMERALD: Palette`
- `TAILWIND_TEAL: Palette`
- `TAILWIND_CYAN: Palette`
- `TAILWIND_SKY: Palette`
- `TAILWIND_BLUE: Palette`
- `TAILWIND_INDIGO: Palette`
- `TAILWIND_VIOLET: Palette`
- `TAILWIND_PURPLE: Palette`
- `TAILWIND_FUCHSIA: Palette`
- `TAILWIND_PINK: Palette`
- `TAILWIND_ROSE: Palette`
- `MATERIAL_RED: AccentedPalette`
- `MATERIAL_PINK: AccentedPalette`
- `MATERIAL_PURPLE: AccentedPalette`
- `MATERIAL_DEEP_PURPLE: AccentedPalette`
- `MATERIAL_INDIGO: AccentedPalette`
- `MATERIAL_BLUE: AccentedPalette`
- `MATERIAL_LIGHT_BLUE: AccentedPalette`
- `MATERIAL_CYAN: AccentedPalette`
- `MATERIAL_TEAL: AccentedPalette`
- `MATERIAL_GREEN: AccentedPalette`
- `MATERIAL_LIGHT_GREEN: AccentedPalette`
- `MATERIAL_LIME: AccentedPalette`
- `MATERIAL_YELLOW: AccentedPalette`
- `MATERIAL_AMBER: AccentedPalette`
- `MATERIAL_ORANGE: AccentedPalette`
- `MATERIAL_DEEP_ORANGE: AccentedPalette`
- `MATERIAL_BROWN: NonAccentedPalette`
- `MATERIAL_GRAY: NonAccentedPalette`
- `MATERIAL_BLUE_GRAY: NonAccentedPalette`
- `TAILWIND_BLACK: Color`
- `TAILWIND_WHITE: Color`
- `MATERIAL_BLACK: Color`
- `MATERIAL_WHITE: Color`
