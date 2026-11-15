//! Python bindings for ratatui's style primitives.
//!
//! Exposes:
//! - `Color` — terminal colour (named, indexed, RGB, Reset)
//! - `Modifier` — text modifier flags (bold, italic, underlined, …)
//! - `Style` — combined colour + modifier descriptor
//! - `Stylize` mixin applied as builder methods on `Style`

use pyo3::prelude::*;
use ratatui::style::{Color as RColor, Modifier as RModifier, Style as RStyle};

use crate::errors::ParseColorError;

// ─── Colour-space and parsing helpers ────────────────────────────────────────
//
// Upstream ratatui implements `Color::from_hsl`/`Color::from_hsluv` behind its
// optional `palette` feature and `FromStr for Color` behind nothing in
// particular, but `palette` is not a dependency of this crate. The functions
// below re-implement the same conversions with the standard algorithms and the
// same constants `palette` uses, so the Python constructors produce the same
// `Color::Rgb` values as the upstream feature-gated APIs.

/// Round a normalised sRGB channel to an 8-bit component.
///
/// `palette` converts float channels to `u8` with round-to-nearest,
/// ties-to-even, so `0.5` becomes `128` (not `127`) — the values in upstream's
/// `from_hsl`/`from_hsluv` tests rely on this.
fn channel_to_u8(channel: f64) -> u8 {
    let scaled = channel.clamp(0.0, 1.0) * 255.0;
    scaled.round_ties_even() as u8
}

/// Convert HSL (hue in degrees, saturation/lightness in `0.0..=1.0`) to RGB.
///
/// Hue wraps around 360; saturation and lightness are clamped before the
/// conversion, mirroring `palette::Hsl::clamp` followed by the sRGB
/// conversion upstream performs in `Color::from_hsl`.
fn hsl_to_rgb(hue: f64, saturation: f64, lightness: f64) -> (u8, u8, u8) {
    let hue = hue.rem_euclid(360.0);
    let saturation = saturation.clamp(0.0, 1.0);
    let lightness = lightness.clamp(0.0, 1.0);

    let chroma = (1.0 - (2.0 * lightness - 1.0).abs()) * saturation;
    let sector = hue / 60.0;
    // `sector % 2.0`, written without `%` like palette does.
    let sector_mod_two = sector - (sector * 0.5).floor() * 2.0;
    let x = chroma * (1.0 - (sector_mod_two - 1.0).abs());
    let m = lightness - chroma * 0.5;

    let (red, green, blue) = if sector < 1.0 {
        (chroma, x, 0.0)
    } else if sector < 2.0 {
        (x, chroma, 0.0)
    } else if sector < 3.0 {
        (0.0, chroma, x)
    } else if sector < 4.0 {
        (0.0, x, chroma)
    } else if sector < 5.0 {
        (x, 0.0, chroma)
    } else {
        (chroma, 0.0, x)
    };

    (
        channel_to_u8(red + m),
        channel_to_u8(green + m),
        channel_to_u8(blue + m),
    )
}

/// XYZ -> linear-sRGB matrix used by `palette` for its sRGB space.
const HSLUV_XYZ_TO_RGB: [[f64; 3]; 3] = [
    [3.2404542, -1.5371385, -0.4985314],
    [-0.969266, 1.8760108, 0.041556],
    [0.0556434, -0.2040259, 1.0572252],
];

/// D65 white point as defined by `palette::white_point::D65`.
const HSLUV_WHITE_POINT: [f64; 3] = [0.95047, 1.0, 1.08883];

/// Matrix used by the hsluv.org reference code when computing gamut bounds.
const HSLUV_BOUNDS_MATRIX: [[f64; 3]; 3] = [
    [3.240969941904521, -1.537383177570093, -0.498610760293],
    [-0.96924363628087, 1.87596750150772, 0.041555057407175],
    [0.055630079696993, -0.20397695888897, 1.056971514242878],
];

/// CIELUV lightness constants from the hsluv.org reference code.
const HSLUV_KAPPA: f64 = 903.296_296_2;
/// CIELUV linear-segment cutoff from the hsluv.org reference code.
const HSLUV_EPSILON: f64 = 0.008_856_451_6;

/// Maximum in-gamut chroma for an HSLuv lightness/hue pair.
///
/// This is the `max_chroma_for_lh` routine from the hsluv.org reference
/// implementation (the same one `palette::LuvBounds` ports).
fn hsluv_max_chroma(lightness: f64, hue: f64) -> f64 {
    let sub1 = (lightness + 16.0).powi(3) / 1_560_896.0;
    let sub2 = if sub1 > HSLUV_EPSILON {
        sub1
    } else {
        lightness / HSLUV_KAPPA
    };
    let hue_radians = hue.to_radians();

    let mut max_chroma = f64::MAX;
    for row in HSLUV_BOUNDS_MATRIX {
        for t in [0.0, 1.0] {
            let top1 = (284_517.0 * row[0] - 94_839.0 * row[2]) * sub2;
            let top2 =
                (838_422.0 * row[2] + 769_860.0 * row[1] + 731_718.0 * row[0]) * lightness * sub2
                    - 769_860.0 * t * lightness;
            let bottom = (632_260.0 * row[2] - 126_452.0 * row[1]) * sub2 + 126_452.0 * t;
            let slope = top1 / bottom;
            let intercept = top2 / bottom;
            let denominator = hue_radians.sin() - slope * hue_radians.cos();
            if denominator.abs() > 1.0e-6 {
                let candidate = intercept / denominator;
                if candidate >= 0.0 && candidate < max_chroma {
                    max_chroma = candidate;
                }
            }
        }
    }
    max_chroma
}

/// Convert HSLuv (hue in degrees, saturation/lightness in `0.0..=100.0`) to RGB.
///
/// Follows the full hsluv.org reference algorithm: HSLuv -> LChuv -> Luv ->
/// XYZ (D65) -> linear sRGB -> gamma-encoded sRGB. Hue wraps; saturation and
/// lightness are clamped, mirroring upstream `Color::from_hsluv`.
fn hsluv_to_rgb(hue: f64, saturation: f64, lightness: f64) -> (u8, u8, u8) {
    let hue = hue.rem_euclid(360.0);
    let saturation = saturation.clamp(0.0, 100.0);
    let lightness = lightness.clamp(0.0, 100.0);

    let chroma = saturation * hsluv_max_chroma(lightness, hue) * 0.01;
    let hue_radians = hue.to_radians();
    let u = chroma * hue_radians.cos();
    let v = chroma * hue_radians.sin();

    let (x, y, z) = if lightness < 1.0e-5 {
        (0.0, 0.0, 0.0)
    } else {
        let [white_x, white_y, white_z] = HSLUV_WHITE_POINT;
        let reference_denominator = 1.0 / (white_x + 15.0 * white_y + 3.0 * white_z);
        let u_reference = 4.0 * white_x * reference_denominator;
        let v_reference = 9.0 * white_y * reference_denominator;

        let y = (if lightness > 8.0 {
            ((lightness + 16.0) / 116.0).powi(3)
        } else {
            lightness / HSLUV_KAPPA
        }) * white_y;
        let u_prime = u / (13.0 * lightness) + u_reference;
        let v_prime = v / (13.0 * lightness) + v_reference;
        let x = y * 2.25 * u_prime / v_prime;
        let z = y * (3.0 - 0.75 * u_prime - 5.0 * v_prime) / v_prime;
        (x, y, z)
    };

    let linear = |row: [f64; 3]| row[0] * x + row[1] * y + row[2] * z;
    let encode = |channel: f64| {
        if channel <= 0.003_130_8 {
            12.92 * channel
        } else {
            1.055 * channel.powf(1.0 / 2.4) - 0.055
        }
    };

    (
        channel_to_u8(encode(linear(HSLUV_XYZ_TO_RGB[0]))),
        channel_to_u8(encode(linear(HSLUV_XYZ_TO_RGB[1]))),
        channel_to_u8(encode(linear(HSLUV_XYZ_TO_RGB[2]))),
    )
}

/// Parse a `#RRGGBB` (or `#RGB`) hex triplet.
fn parse_hex_color(input: &str) -> Option<(u8, u8, u8)> {
    let digits = input.strip_prefix('#')?;
    let component = |text: &str| u8::from_str_radix(text, 16).ok();
    match digits.len() {
        6 => Some((
            component(digits.get(0..2)?)?,
            component(digits.get(2..4)?)?,
            component(digits.get(4..6)?)?,
        )),
        3 => {
            let red = component(digits.get(0..1)?)?;
            let green = component(digits.get(1..2)?)?;
            let blue = component(digits.get(2..3)?)?;
            Some((red * 17, green * 17, blue * 17))
        }
        _ => None,
    }
}

/// Parse the `indexed:<n>` and `rgb:<r>,<g>,<b>` convenience forms.
fn parse_prefixed_color(input: &str) -> Option<RColor> {
    let lowered = input.to_lowercase();
    if let Some(index) = lowered.strip_prefix("indexed:") {
        return index.trim().parse::<u8>().ok().map(RColor::Indexed);
    }
    if let Some(channels) = lowered.strip_prefix("rgb:") {
        let mut components = channels.split(',').map(str::trim);
        let red = components.next()?.parse::<u8>().ok()?;
        let green = components.next()?.parse::<u8>().ok()?;
        let blue = components.next()?.parse::<u8>().ok()?;
        if components.next().is_some() {
            return None;
        }
        return Some(RColor::Rgb(red, green, blue));
    }
    None
}

/// Parse a colour string with the same grammar as upstream `FromStr for Color`.
///
/// Named colours are matched case-insensitively after lower-casing and
/// removing `-`, `_` and spaces, and after folding the `bright`/`grey`/
/// `silver`/`light black`/`light white`/`light gray` aliases upstream folds.
/// A bare decimal number is an indexed colour and `#RRGGBB` is an RGB colour.
///
/// On top of upstream's grammar this also accepts the `#RGB` shorthand and the
/// `indexed:<n>`/`rgb:<r>,<g>,<b>` forms documented on `Color.from_str`.
fn parse_color(input: &str) -> Option<RColor> {
    let normalized = input
        .to_lowercase()
        .replace([' ', '-', '_'], "")
        .replace("bright", "light")
        .replace("grey", "gray")
        .replace("silver", "gray")
        .replace("lightblack", "darkgray")
        .replace("lightwhite", "white")
        .replace("lightgray", "white");

    let named = match normalized.as_str() {
        "reset" => Some(RColor::Reset),
        "black" => Some(RColor::Black),
        "red" => Some(RColor::Red),
        "green" => Some(RColor::Green),
        "yellow" => Some(RColor::Yellow),
        "blue" => Some(RColor::Blue),
        "magenta" => Some(RColor::Magenta),
        "cyan" => Some(RColor::Cyan),
        "gray" => Some(RColor::Gray),
        "darkgray" => Some(RColor::DarkGray),
        "lightred" => Some(RColor::LightRed),
        "lightgreen" => Some(RColor::LightGreen),
        "lightyellow" => Some(RColor::LightYellow),
        "lightblue" => Some(RColor::LightBlue),
        "lightmagenta" => Some(RColor::LightMagenta),
        "lightcyan" => Some(RColor::LightCyan),
        "white" => Some(RColor::White),
        _ => None,
    };
    if let Some(color) = named {
        return Some(color);
    }

    if let Ok(index) = input.parse::<u8>() {
        return Some(RColor::Indexed(index));
    }
    if let Some((red, green, blue)) = parse_hex_color(input) {
        return Some(RColor::Rgb(red, green, blue));
    }

    parse_prefixed_color(input)
}

/// Build a `Color` from a string, mapping parse failures to `ParseColorError`.
fn parse_color_checked(input: &str) -> PyResult<Color> {
    parse_color(input)
        .map(|inner| Color { inner })
        .ok_or_else(|| ParseColorError::new_err("Failed to parse Colors"))
}

// ─── Color ────────────────────────────────────────────────────────────────────

/// A terminal colour value.
///
/// Can be constructed with named constants, an index (0-255), or RGB triplet:
///
/// ```python
/// from pytatui import Color
/// c1 = Color.red()
/// c2 = Color.indexed(196)
/// c3 = Color.rgb(255, 128, 0)
/// c4 = Color.reset()
/// ```
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Debug)]
pub struct Color {
    pub(crate) inner: RColor,
}

#[pymethods]
impl Color {
    /// The terminal default/reset colour.
    #[staticmethod]
    pub fn reset() -> Self {
        Self {
            inner: RColor::Reset,
        }
    }

    #[staticmethod]
    pub fn black() -> Self {
        Self {
            inner: RColor::Black,
        }
    }
    #[staticmethod]
    pub fn red() -> Self {
        Self { inner: RColor::Red }
    }
    #[staticmethod]
    pub fn green() -> Self {
        Self {
            inner: RColor::Green,
        }
    }
    #[staticmethod]
    pub fn yellow() -> Self {
        Self {
            inner: RColor::Yellow,
        }
    }
    #[staticmethod]
    pub fn blue() -> Self {
        Self {
            inner: RColor::Blue,
        }
    }
    #[staticmethod]
    pub fn magenta() -> Self {
        Self {
            inner: RColor::Magenta,
        }
    }
    #[staticmethod]
    pub fn cyan() -> Self {
        Self {
            inner: RColor::Cyan,
        }
    }
    #[staticmethod]
    pub fn gray() -> Self {
        Self {
            inner: RColor::Gray,
        }
    }
    #[staticmethod]
    pub fn dark_gray() -> Self {
        Self {
            inner: RColor::DarkGray,
        }
    }
    #[staticmethod]
    pub fn light_red() -> Self {
        Self {
            inner: RColor::LightRed,
        }
    }
    #[staticmethod]
    pub fn light_green() -> Self {
        Self {
            inner: RColor::LightGreen,
        }
    }
    #[staticmethod]
    pub fn light_yellow() -> Self {
        Self {
            inner: RColor::LightYellow,
        }
    }
    #[staticmethod]
    pub fn light_blue() -> Self {
        Self {
            inner: RColor::LightBlue,
        }
    }
    #[staticmethod]
    pub fn light_magenta() -> Self {
        Self {
            inner: RColor::LightMagenta,
        }
    }
    #[staticmethod]
    pub fn light_cyan() -> Self {
        Self {
            inner: RColor::LightCyan,
        }
    }
    #[staticmethod]
    pub fn white() -> Self {
        Self {
            inner: RColor::White,
        }
    }

    /// 256-colour indexed palette entry.
    #[staticmethod]
    pub fn indexed(index: u8) -> Self {
        Self {
            inner: RColor::Indexed(index),
        }
    }

    /// True-colour RGB value.
    #[staticmethod]
    pub fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self {
            inner: RColor::Rgb(r, g, b),
        }
    }

    /// Build an RGB colour from a packed `0x00RRGGBB` integer.
    ///
    /// Mirrors upstream `Color::from_u32`, which always produces an
    /// `Rgb` colour (the alpha byte is ignored).
    ///
    /// ```python
    /// from pytatui import Color
    /// Color.from_u32(0xFF8000)   # Color(Rgb(255, 128, 0))
    /// ```
    #[staticmethod]
    pub fn from_u32(value: u32) -> Self {
        Self {
            inner: RColor::from_u32(value),
        }
    }

    /// Build an RGB colour from HSL components.
    ///
    /// Replicates the semantics of upstream `Color::from_hsl` (which is gated
    /// behind ratatui's optional `palette` feature and therefore unavailable
    /// in this build): `hue` is in degrees and wraps around 360,
    /// `saturation`/`lightness` are clamped to `0.0..=1.0`, and the resulting
    /// channels are rounded half-to-even to 8 bits like `palette` does.
    ///
    /// ```python
    /// from pytatui import Color
    /// Color.from_hsl(0.0, 1.0, 0.5)     # Color(Rgb(255, 0, 0))
    /// Color.from_hsl(240.0, 1.0, 0.5)   # Color(Rgb(0, 0, 255))
    /// ```
    #[staticmethod]
    pub fn from_hsl(hue: f64, saturation: f64, lightness: f64) -> Self {
        let (red, green, blue) = hsl_to_rgb(hue, saturation, lightness);
        Self {
            inner: RColor::Rgb(red, green, blue),
        }
    }

    /// Build an RGB colour from HSLuv components.
    ///
    /// Replicates the semantics of upstream `Color::from_hsluv` (gated behind
    /// ratatui's optional `palette` feature): `hue` is in degrees and wraps
    /// around 360, `saturation`/`lightness` are percentages in `0.0..=100.0`
    /// and are clamped. This is the full hsluv.org reference algorithm
    /// (HSLuv -> LChuv -> Luv -> XYZ -> sRGB), so e.g. pure red is
    /// `from_hsluv(12.18, 100.0, 53.2)` and pure blue is
    /// `from_hsluv(-94.13, 100.0, 32.3)`.
    ///
    /// ```python
    /// from pytatui import Color
    /// Color.from_hsluv(12.18, 100.0, 53.2)   # Color(Rgb(255, 0, 0))
    /// Color.from_hsluv(0.0, 0.0, 50.0)       # Color(Rgb(119, 119, 119))
    /// ```
    #[staticmethod]
    pub fn from_hsluv(hue: f64, saturation: f64, lightness: f64) -> Self {
        let (red, green, blue) = hsluv_to_rgb(hue, saturation, lightness);
        Self {
            inner: RColor::Rgb(red, green, blue),
        }
    }

    /// Parse a colour from a string, with upstream `FromStr for Color` grammar.
    ///
    /// Named colours are case-insensitive and accept `-`, `_` and spaces as
    /// separators, plus the upstream aliases (`silver`/`grey`, `bright` for
    /// `light`, `light black` for `dark gray`, `light white`/`light gray` for
    /// `white`) and `reset`. A bare decimal (`"196"`) is read as an indexed
    /// colour and `"#RRGGBB"` as an RGB colour. The `#RGB` shorthand and the
    /// `indexed:<n>` / `rgb:<r>,<g>,<b>` forms are also accepted as documented
    /// PyTatui conveniences.
    ///
    /// Raises `ParseColorError` (`"Failed to parse Colors"`, mirroring
    /// upstream's message) when the string is not a colour.
    ///
    /// ```python
    /// from pytatui import Color
    /// Color.from_str("light red")   # Color(LightRed)
    /// Color.from_str("#FF8000")     # Color(Rgb(255, 128, 0))
    /// Color.from_str("196")         # Color(Indexed(196))
    /// ```
    #[staticmethod]
    #[pyo3(name = "from_str")]
    pub fn from_str_py(text: &str) -> PyResult<Self> {
        parse_color_checked(text)
    }

    /// Alias for [`Color.from_str`](#method.from_str).
    #[staticmethod]
    #[pyo3(name = "parse")]
    pub fn parse_py(text: &str) -> PyResult<Self> {
        parse_color_checked(text)
    }

    /// Variant name: a named colour, `"indexed"`, or `"rgb"`.
    #[getter]
    pub fn variant(&self) -> &'static str {
        match self.inner {
            RColor::Reset => "reset",
            RColor::Black => "black",
            RColor::Red => "red",
            RColor::Green => "green",
            RColor::Yellow => "yellow",
            RColor::Blue => "blue",
            RColor::Magenta => "magenta",
            RColor::Cyan => "cyan",
            RColor::Gray => "gray",
            RColor::DarkGray => "dark_gray",
            RColor::LightRed => "light_red",
            RColor::LightGreen => "light_green",
            RColor::LightYellow => "light_yellow",
            RColor::LightBlue => "light_blue",
            RColor::LightMagenta => "light_magenta",
            RColor::LightCyan => "light_cyan",
            RColor::White => "white",
            RColor::Rgb(_, _, _) => "rgb",
            RColor::Indexed(_) => "indexed",
        }
    }

    /// RGB components, or `None` for other variants.
    #[getter]
    pub fn rgb_components(&self) -> Option<(u8, u8, u8)> {
        match self.inner {
            RColor::Rgb(r, g, b) => Some((r, g, b)),
            _ => None,
        }
    }

    /// Palette index, or `None` for other variants.
    #[getter]
    pub fn index(&self) -> Option<u8> {
        match self.inner {
            RColor::Indexed(index) => Some(index),
            _ => None,
        }
    }

    fn __repr__(&self) -> String {
        format!("Color({:?})", self.inner)
    }

    fn __eq__(&self, other: &Color) -> bool {
        self.inner == other.inner
    }
}

// ─── Modifier ─────────────────────────────────────────────────────────────────

/// Bitfield of text modifiers (bold, italic, underlined, …).
///
/// ```python
/// from pytatui import Modifier
/// m = Modifier.bold() | Modifier.italic()
/// ```
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Debug)]
pub struct Modifier {
    pub(crate) inner: RModifier,
}

#[pymethods]
impl Modifier {
    #[new]
    pub fn new() -> Self {
        Self {
            inner: RModifier::empty(),
        }
    }

    /// Build a modifier set from known bits, or return `None` for unknown bits.
    #[staticmethod]
    pub fn from_bits(bits: u16) -> Option<Self> {
        RModifier::from_bits(bits).map(|inner| Self { inner })
    }

    /// An empty modifier set.
    #[staticmethod]
    pub fn empty() -> Self {
        Self::new()
    }

    /// All known modifier flags.
    #[staticmethod]
    pub fn all() -> Self {
        Self {
            inner: RModifier::all(),
        }
    }

    #[staticmethod]
    pub fn bold() -> Self {
        Self {
            inner: RModifier::BOLD,
        }
    }
    #[staticmethod]
    pub fn dim() -> Self {
        Self {
            inner: RModifier::DIM,
        }
    }
    #[staticmethod]
    pub fn italic() -> Self {
        Self {
            inner: RModifier::ITALIC,
        }
    }
    #[staticmethod]
    pub fn underlined() -> Self {
        Self {
            inner: RModifier::UNDERLINED,
        }
    }
    #[staticmethod]
    pub fn slow_blink() -> Self {
        Self {
            inner: RModifier::SLOW_BLINK,
        }
    }
    #[staticmethod]
    pub fn rapid_blink() -> Self {
        Self {
            inner: RModifier::RAPID_BLINK,
        }
    }
    #[staticmethod]
    pub fn reversed() -> Self {
        Self {
            inner: RModifier::REVERSED,
        }
    }
    #[staticmethod]
    pub fn hidden() -> Self {
        Self {
            inner: RModifier::HIDDEN,
        }
    }
    #[staticmethod]
    pub fn crossed_out() -> Self {
        Self {
            inner: RModifier::CROSSED_OUT,
        }
    }

    /// `True` when all flags in `other` are present.
    pub fn contains(&self, other: &Modifier) -> bool {
        self.inner.contains(other.inner)
    }

    /// `True` when at least one flag in `other` is present.
    pub fn intersects(&self, other: &Modifier) -> bool {
        self.inner.intersects(other.inner)
    }

    pub fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }

    pub fn is_all(&self) -> bool {
        self.inner.is_all()
    }

    /// Raw bit representation.
    pub fn bits(&self) -> u16 {
        self.inner.bits()
    }

    /// Bitwise OR — combine modifiers.
    pub fn __or__(&self, other: &Modifier) -> Modifier {
        Modifier {
            inner: self.inner | other.inner,
        }
    }

    /// Bitwise AND — intersect modifiers.
    pub fn __and__(&self, other: &Modifier) -> Modifier {
        Modifier {
            inner: self.inner & other.inner,
        }
    }

    /// Symmetric difference of modifier sets.
    pub fn __xor__(&self, other: &Modifier) -> Modifier {
        Modifier {
            inner: self.inner ^ other.inner,
        }
    }

    /// Remove flags present in the other set.
    pub fn __sub__(&self, other: &Modifier) -> Modifier {
        Modifier {
            inner: self.inner.difference(other.inner),
        }
    }

    /// Complement within the known flags.
    pub fn __invert__(&self) -> Modifier {
        Modifier { inner: !self.inner }
    }

    fn __eq__(&self, other: &Modifier) -> bool {
        self.inner == other.inner
    }

    fn __hash__(&self) -> u64 {
        u64::from(self.inner.bits())
    }

    fn __repr__(&self) -> String {
        format!("Modifier({:?})", self.inner)
    }
}

// ─── Style ────────────────────────────────────────────────────────────────────

/// A complete style descriptor: foreground colour, background colour, modifiers.
///
/// Builder methods return new styles for fluent chaining:
///
/// ```python
/// from pytatui import Style, Color, Modifier
///
/// style = (Style()
///     .fg(Color.red())
///     .bg(Color.black())
///     .add_modifier(Modifier.bold()))
/// ```
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Debug)]
pub struct Style {
    pub(crate) inner: RStyle,
}

#[pymethods]
impl Style {
    /// Create a new empty `Style`.
    #[new]
    pub fn new() -> Self {
        Self {
            inner: RStyle::default(),
        }
    }

    /// Return a `Style` that resets every property.
    ///
    /// Mirrors upstream `Style::reset`: foreground/background/underline colour
    /// are set to `Color.reset()` and all modifiers are removed.
    ///
    /// ```python
    /// from pytatui import Style
    /// Style.reset()
    /// ```
    #[staticmethod]
    pub fn reset() -> Self {
        Self {
            inner: RStyle::reset(),
        }
    }

    /// Set the foreground colour.
    pub fn fg(&self, color: &Color) -> Style {
        Style {
            inner: self.inner.fg(color.inner),
        }
    }

    /// Set the background colour.
    pub fn bg(&self, color: &Color) -> Style {
        Style {
            inner: self.inner.bg(color.inner),
        }
    }

    /// Get the underline colour, or build a new `Style` with one.
    ///
    /// Called with a `Color` argument this returns a new `Style` with that
    /// underline colour, mirroring upstream `Style::underline_color`. Called
    /// with no argument it returns the current underline colour (a `Color`, or
    /// `None` when unset) — the getter counterpart is kept on this method
    /// rather than a property so the upstream builder name stays callable.
    ///
    /// Requires ratatui's `underline-color` feature (enabled by this crate).
    ///
    /// ```python
    /// from pytatui import Color, Modifier, Style
    /// style = Style().add_modifier(Modifier.underlined()).underline_color(Color.red())
    /// style.underline_color()   # Color(Rgb(255, 0, 0))
    /// ```
    #[pyo3(signature = (color=None))]
    pub fn underline_color(&self, py: Python<'_>, color: Option<&Color>) -> PyResult<Py<PyAny>> {
        if let Some(color) = color {
            return Ok(Py::new(
                py,
                Self {
                    inner: self.inner.underline_color(color.inner),
                },
            )?
            .into_any());
        }
        Ok(match self.inner.underline_color {
            Some(color) => Py::new(py, Color { inner: color })?.into_any(),
            None => py.None(),
        })
    }

    /// Add a modifier (bold, italic, …).
    pub fn add_modifier(&self, modifier: &Modifier) -> Style {
        Style {
            inner: self.inner.add_modifier(modifier.inner),
        }
    }

    /// Remove a modifier.
    pub fn remove_modifier(&self, modifier: &Modifier) -> Style {
        Style {
            inner: self.inner.remove_modifier(modifier.inner),
        }
    }

    /// Return `True` if `modifier` is applied to this style.
    ///
    /// Mirrors upstream `Style::has_modifier`: a modifier counts as present
    /// only if it was added and not subsequently removed.
    ///
    /// ```python
    /// from pytatui import Modifier, Style
    /// Style().bold().has_modifier(Modifier.bold())   # True
    /// ```
    pub fn has_modifier(&self, modifier: &Modifier) -> bool {
        self.inner.has_modifier(modifier.inner)
    }

    /// Patch this style with another, overriding only set fields.
    pub fn patch(&self, other: &Style) -> Style {
        Style {
            inner: self.inner.patch(other.inner),
        }
    }

    // Convenience shortcuts matching ratatui's Stylize trait.
    pub fn bold(&self) -> Style {
        self.add_modifier(&Modifier::bold())
    }
    pub fn italic(&self) -> Style {
        self.add_modifier(&Modifier::italic())
    }
    pub fn underlined(&self) -> Style {
        self.add_modifier(&Modifier::underlined())
    }
    pub fn dim(&self) -> Style {
        self.add_modifier(&Modifier::dim())
    }
    pub fn reversed(&self) -> Style {
        self.add_modifier(&Modifier::reversed())
    }
    pub fn hidden(&self) -> Style {
        self.add_modifier(&Modifier::hidden())
    }
    pub fn crossed_out(&self) -> Style {
        self.add_modifier(&Modifier::crossed_out())
    }
    pub fn slow_blink(&self) -> Style {
        self.add_modifier(&Modifier::slow_blink())
    }
    pub fn rapid_blink(&self) -> Style {
        self.add_modifier(&Modifier::rapid_blink())
    }

    pub fn not_bold(&self) -> Style {
        self.remove_modifier(&Modifier::bold())
    }
    pub fn not_dim(&self) -> Style {
        self.remove_modifier(&Modifier::dim())
    }
    pub fn not_italic(&self) -> Style {
        self.remove_modifier(&Modifier::italic())
    }
    pub fn not_underlined(&self) -> Style {
        self.remove_modifier(&Modifier::underlined())
    }
    pub fn not_slow_blink(&self) -> Style {
        self.remove_modifier(&Modifier::slow_blink())
    }
    pub fn not_rapid_blink(&self) -> Style {
        self.remove_modifier(&Modifier::rapid_blink())
    }
    pub fn not_reversed(&self) -> Style {
        self.remove_modifier(&Modifier::reversed())
    }
    pub fn not_hidden(&self) -> Style {
        self.remove_modifier(&Modifier::hidden())
    }
    pub fn not_crossed_out(&self) -> Style {
        self.remove_modifier(&Modifier::crossed_out())
    }

    pub fn black(&self) -> Style {
        self.fg(&Color::black())
    }
    pub fn red(&self) -> Style {
        self.fg(&Color::red())
    }
    pub fn green(&self) -> Style {
        self.fg(&Color::green())
    }
    pub fn yellow(&self) -> Style {
        self.fg(&Color::yellow())
    }
    pub fn blue(&self) -> Style {
        self.fg(&Color::blue())
    }
    pub fn magenta(&self) -> Style {
        self.fg(&Color::magenta())
    }
    pub fn cyan(&self) -> Style {
        self.fg(&Color::cyan())
    }
    pub fn gray(&self) -> Style {
        self.fg(&Color::gray())
    }
    pub fn dark_gray(&self) -> Style {
        self.fg(&Color::dark_gray())
    }
    pub fn light_red(&self) -> Style {
        self.fg(&Color::light_red())
    }
    pub fn light_green(&self) -> Style {
        self.fg(&Color::light_green())
    }
    pub fn light_yellow(&self) -> Style {
        self.fg(&Color::light_yellow())
    }
    pub fn light_blue(&self) -> Style {
        self.fg(&Color::light_blue())
    }
    pub fn light_magenta(&self) -> Style {
        self.fg(&Color::light_magenta())
    }
    pub fn light_cyan(&self) -> Style {
        self.fg(&Color::light_cyan())
    }
    pub fn white(&self) -> Style {
        self.fg(&Color::white())
    }

    pub fn on_black(&self) -> Style {
        self.bg(&Color::black())
    }
    pub fn on_red(&self) -> Style {
        self.bg(&Color::red())
    }
    pub fn on_green(&self) -> Style {
        self.bg(&Color::green())
    }
    pub fn on_yellow(&self) -> Style {
        self.bg(&Color::yellow())
    }
    pub fn on_blue(&self) -> Style {
        self.bg(&Color::blue())
    }
    pub fn on_magenta(&self) -> Style {
        self.bg(&Color::magenta())
    }
    pub fn on_cyan(&self) -> Style {
        self.bg(&Color::cyan())
    }
    pub fn on_gray(&self) -> Style {
        self.bg(&Color::gray())
    }
    pub fn on_dark_gray(&self) -> Style {
        self.bg(&Color::dark_gray())
    }
    pub fn on_light_red(&self) -> Style {
        self.bg(&Color::light_red())
    }
    pub fn on_light_green(&self) -> Style {
        self.bg(&Color::light_green())
    }
    pub fn on_light_yellow(&self) -> Style {
        self.bg(&Color::light_yellow())
    }
    pub fn on_light_blue(&self) -> Style {
        self.bg(&Color::light_blue())
    }
    pub fn on_light_magenta(&self) -> Style {
        self.bg(&Color::light_magenta())
    }
    pub fn on_light_cyan(&self) -> Style {
        self.bg(&Color::light_cyan())
    }
    pub fn on_white(&self) -> Style {
        self.bg(&Color::white())
    }

    /// Return the foreground colour, or `None` if unset.
    #[getter]
    pub fn foreground(&self) -> Option<Color> {
        self.inner.fg.map(|c| Color { inner: c })
    }

    /// Return the background colour, or `None` if unset.
    #[getter]
    pub fn background(&self) -> Option<Color> {
        self.inner.bg.map(|c| Color { inner: c })
    }

    /// Modifier flags this style adds.
    #[getter]
    pub fn added_modifiers(&self) -> Modifier {
        Modifier {
            inner: self.inner.add_modifier,
        }
    }

    /// Modifier flags this style removes.
    #[getter]
    pub fn removed_modifiers(&self) -> Modifier {
        Modifier {
            inner: self.inner.sub_modifier,
        }
    }

    fn __repr__(&self) -> String {
        format!(
            "Style(fg={:?}, bg={:?}, mods={:?})",
            self.inner.fg, self.inner.bg, self.inner.add_modifier
        )
    }

    fn __eq__(&self, other: &Style) -> bool {
        self.inner == other.inner
    }
}

// ─── Module registration ───────────────────────────────────────────────────────

pub fn register_style(_py: Python<'_>, m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<Color>()?;
    m.add_class::<Modifier>()?;
    m.add_class::<Style>()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rgb(red: u8, green: u8, blue: u8) -> RColor {
        RColor::Rgb(red, green, blue)
    }

    #[test]
    fn hsl_matches_upstream_reference_values() {
        // Expected values from ratatui-core's `palette`-feature tests.
        assert_eq!(Color::from_hsl(0.0, 0.0, 0.0).inner, rgb(0, 0, 0));
        assert_eq!(Color::from_hsl(0.0, 0.0, 1.0).inner, rgb(255, 255, 255));
        assert_eq!(Color::from_hsl(120.0, 0.5, 0.75).inner, rgb(159, 223, 159));
        assert_eq!(Color::from_hsl(-180.0, 0.5, 0.75).inner, rgb(159, 223, 223));
        assert_eq!(Color::from_hsl(180.0, 0.5, 0.75).inner, rgb(159, 223, 223));
        assert_eq!(Color::from_hsl(0.0, 0.0, 0.5).inner, rgb(128, 128, 128));
        assert_eq!(Color::from_hsl(0.0, 1.0, 0.5).inner, rgb(255, 0, 0));
        assert_eq!(Color::from_hsl(120.0, 1.0, 0.5).inner, rgb(0, 255, 0));
        assert_eq!(Color::from_hsl(240.0, 1.0, 0.5).inner, rgb(0, 0, 255));
        assert_eq!(Color::from_hsl(0.0, 0.5, 0.0).inner, rgb(0, 0, 0));
        assert_eq!(Color::from_hsl(0.0, 0.5, 1.0).inner, rgb(255, 255, 255));
        // Hue wraps around 360 and saturation/lightness clamp.
        assert_eq!(Color::from_hsl(-240.0, 0.5, 0.75).inner, rgb(159, 223, 159));
        assert_eq!(Color::from_hsl(480.0, 0.5, 0.75).inner, rgb(159, 223, 159));
        assert_eq!(Color::from_hsl(0.0, -0.5, 0.75).inner, rgb(191, 191, 191));
        assert_eq!(Color::from_hsl(0.0, 1.2, 0.75).inner, rgb(255, 128, 128));
        assert_eq!(Color::from_hsl(0.0, 0.5, -0.2).inner, rgb(0, 0, 0));
        assert_eq!(Color::from_hsl(0.0, 0.5, 1.5).inner, rgb(255, 255, 255));
    }

    #[test]
    fn hsluv_matches_upstream_reference_values() {
        // Expected values from ratatui-core's `palette`-feature tests.
        assert_eq!(Color::from_hsluv(0.0, 0.0, 0.0).inner, rgb(0, 0, 0));
        assert_eq!(Color::from_hsluv(0.0, 0.0, 100.0).inner, rgb(255, 255, 255));
        assert_eq!(
            Color::from_hsluv(120.0, 50.0, 75.0).inner,
            rgb(147, 198, 129)
        );
        assert_eq!(
            Color::from_hsluv(-180.0, 50.0, 75.0).inner,
            rgb(135, 196, 188)
        );
        assert_eq!(Color::from_hsluv(0.0, 0.0, 75.0).inner, rgb(185, 185, 185));
        assert_eq!(
            Color::from_hsluv(0.0, 100.0, 75.0).inner,
            rgb(255, 156, 177)
        );
        assert_eq!(Color::from_hsluv(0.0, 100.0, 0.0).inner, rgb(0, 0, 0));
        assert_eq!(
            Color::from_hsluv(0.0, 100.0, 100.0).inner,
            rgb(255, 255, 255)
        );
        // Hue wraps around 360; saturation clamps to 0..=100.
        assert_eq!(
            Color::from_hsluv(480.0, 50.0, 75.0).inner,
            rgb(147, 198, 129)
        );
        assert_eq!(
            Color::from_hsluv(0.0, 150.0, 75.0).inner,
            rgb(255, 156, 177)
        );
        // Greys: S = 0 follows the CIELUV lightness curve.
        assert_eq!(Color::from_hsluv(0.0, 0.0, 50.0).inner, rgb(119, 119, 119));
    }

    #[test]
    fn hsluv_primary_hues_match_the_reference_algorithm() {
        // Upstream doc examples: pure red/blue live at these HSLuv hues.
        assert_eq!(Color::from_hsluv(12.18, 100.0, 53.2).inner, rgb(255, 0, 0));
        assert_eq!(Color::from_hsluv(-94.13, 100.0, 32.3).inner, rgb(0, 0, 255));
        // Hue 0 at L=50 is *not* pure red in HSLuv (red is at ~12.18°).
        assert_eq!(Color::from_hsluv(0.0, 100.0, 50.0).inner, rgb(234, 0, 100));
        // Likewise hue 120 at L=50 is a dark green, not #00FF00: HSLuv
        // separates lightness from saturation.
        assert_eq!(Color::from_hsluv(120.0, 100.0, 50.0).inner, rgb(63, 135, 0));
    }

    #[test]
    fn parse_color_matches_upstream_grammar() {
        assert_eq!(parse_color("reset"), Some(RColor::Reset));
        assert_eq!(parse_color("Black"), Some(RColor::Black));
        assert_eq!(parse_color("light red"), Some(RColor::LightRed));
        assert_eq!(parse_color("bright-black"), Some(RColor::DarkGray));
        assert_eq!(parse_color("light_white"), Some(RColor::White));
        assert_eq!(parse_color("silver"), Some(RColor::Gray));
        assert_eq!(parse_color("grey"), Some(RColor::Gray));
        assert_eq!(parse_color("lightgray"), Some(RColor::White));
        assert_eq!(parse_color("196"), Some(RColor::Indexed(196)));
        assert_eq!(parse_color("#FF8000"), Some(rgb(255, 128, 0)));
        assert_eq!(parse_color("#ff8000"), Some(rgb(255, 128, 0)));
        // Documented PyTatui extensions: #RGB and prefixed forms.
        assert_eq!(parse_color("#f80"), Some(rgb(255, 136, 0)));
        assert_eq!(parse_color("indexed:196"), Some(RColor::Indexed(196)));
        assert_eq!(parse_color("rgb:255,128,0"), Some(rgb(255, 128, 0)));
    }

    #[test]
    fn parse_color_rejects_invalid_strings() {
        for invalid in [
            "invalid_color",
            "abcdef0",
            " bcdefa",
            "#abcdef00",
            "#1🦀2",
            "resets",
            "lightblackk",
            "",
            "rgb:1,2",
            "indexed:",
            "#gggggg",
        ] {
            assert_eq!(parse_color(invalid), None, "accepted {invalid:?}");
        }
    }

    #[test]
    fn color_from_str_builds_colors() {
        assert_eq!(
            Color::from_str_py("blue").expect("blue").inner,
            RColor::Blue
        );
        assert_eq!(
            Color::from_str_py("#00FF00").expect("hex").inner,
            rgb(0, 255, 0)
        );
        assert_eq!(
            Color::parse_py("42").expect("indexed").inner,
            RColor::Indexed(42)
        );
    }
}
