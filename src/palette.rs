//! ratatui `style::palette` bindings (tailwind / material palettes).
//!
//! ratatui-core gates its palette constants behind the `palette` cargo feature,
//! which this crate deliberately does **not** enable (the feature pulls in the
//! `palette` colour-science crate). The exact `0xRRGGBB` values from
//! `ratatui-core 0.1.2` (`src/style/palette/tailwind.rs` and
//! `src/style/palette/material.rs`) are therefore hardcoded here; they are
//! converted with `Color::from_u32`, exactly like upstream.
//!
//! Mapping (upstream name → Python constant):
//!
//! - `tailwind::Palette` → [`Palette`]; `tailwind::<COLOR>` → `TAILWIND_<COLOR>`
//!   (22 palettes).
//! - `material::AccentedPalette` → [`AccentedPalette`];
//!   `material::<COLOR>` → `MATERIAL_<COLOR>` (16 palettes: red, pink, purple,
//!   deep_purple, indigo, blue, light_blue, cyan, teal, green, light_green,
//!   lime, yellow, amber, orange, deep_orange).
//! - `material::NonAccentedPalette` → [`NonAccentedPalette`];
//!   `material::<COLOR>` → `MATERIAL_<COLOR>` (3 palettes: brown, gray,
//!   blue_gray).
//! - `tailwind::BLACK` / `tailwind::WHITE` and `material::BLACK` /
//!   `material::WHITE` are plain `Color` values → `TAILWIND_BLACK`,
//!   `TAILWIND_WHITE`, `MATERIAL_BLACK`, `MATERIAL_WHITE`.
//!
//! That is 22 + 16 + 3 + 4 = 45 documented constants.

use pyo3::prelude::*;
use ratatui::style::Color as RColor;

use crate::style::Color;

/// Convert a `0xRRGGBB` literal into a Python-facing [`Color`].
fn color_from_hex(hex: u32) -> Color {
    Color {
        inner: RColor::from_u32(hex),
    }
}

// ─── Tailwind Palette ────────────────────────────────────────────────────────

/// A Tailwind CSS colour palette (`style::palette::tailwind::Palette`).
///
/// Eleven shades per colour, from `c50` (lightest) to `c950` (darkest).
/// Predefined palettes are exposed as `TAILWIND_<COLOR>` constants:
///
/// ```python
/// from pytatui import TAILWIND_BLUE, Color
///
/// Color.rgb(59, 130, 246) == TAILWIND_BLUE.c500   # True
/// ```
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Palette {
    c50: RColor,
    c100: RColor,
    c200: RColor,
    c300: RColor,
    c400: RColor,
    c500: RColor,
    c600: RColor,
    c700: RColor,
    c800: RColor,
    c900: RColor,
    c950: RColor,
}

impl Palette {
    /// Build a palette from eleven `0xRRGGBB` values ordered `c50` … `c950`.
    fn from_hex(hex: [u32; 11]) -> Self {
        Self {
            c50: RColor::from_u32(hex[0]),
            c100: RColor::from_u32(hex[1]),
            c200: RColor::from_u32(hex[2]),
            c300: RColor::from_u32(hex[3]),
            c400: RColor::from_u32(hex[4]),
            c500: RColor::from_u32(hex[5]),
            c600: RColor::from_u32(hex[6]),
            c700: RColor::from_u32(hex[7]),
            c800: RColor::from_u32(hex[8]),
            c900: RColor::from_u32(hex[9]),
            c950: RColor::from_u32(hex[10]),
        }
    }
}

#[pymethods]
impl Palette {
    /// Create a custom palette. Omitted shades default to `Color.reset()`.
    #[new]
    #[pyo3(signature = (c50=None, c100=None, c200=None, c300=None, c400=None, c500=None, c600=None, c700=None, c800=None, c900=None, c950=None))]
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        c50: Option<&Color>,
        c100: Option<&Color>,
        c200: Option<&Color>,
        c300: Option<&Color>,
        c400: Option<&Color>,
        c500: Option<&Color>,
        c600: Option<&Color>,
        c700: Option<&Color>,
        c800: Option<&Color>,
        c900: Option<&Color>,
        c950: Option<&Color>,
    ) -> Self {
        Self {
            c50: c50.map_or(RColor::Reset, |c| c.inner),
            c100: c100.map_or(RColor::Reset, |c| c.inner),
            c200: c200.map_or(RColor::Reset, |c| c.inner),
            c300: c300.map_or(RColor::Reset, |c| c.inner),
            c400: c400.map_or(RColor::Reset, |c| c.inner),
            c500: c500.map_or(RColor::Reset, |c| c.inner),
            c600: c600.map_or(RColor::Reset, |c| c.inner),
            c700: c700.map_or(RColor::Reset, |c| c.inner),
            c800: c800.map_or(RColor::Reset, |c| c.inner),
            c900: c900.map_or(RColor::Reset, |c| c.inner),
            c950: c950.map_or(RColor::Reset, |c| c.inner),
        }
    }

    /// Create a palette from eleven packed RGB values in shade order.
    #[staticmethod]
    pub fn from_variants(variants: [u32; 11]) -> Self {
        Self::from_hex(variants)
    }

    /// Shade 50 (lightest).
    #[getter]
    pub fn c50(&self) -> Color {
        Color { inner: self.c50 }
    }
    /// Shade 100.
    #[getter]
    pub fn c100(&self) -> Color {
        Color { inner: self.c100 }
    }
    /// Shade 200.
    #[getter]
    pub fn c200(&self) -> Color {
        Color { inner: self.c200 }
    }
    /// Shade 300.
    #[getter]
    pub fn c300(&self) -> Color {
        Color { inner: self.c300 }
    }
    /// Shade 400.
    #[getter]
    pub fn c400(&self) -> Color {
        Color { inner: self.c400 }
    }
    /// Shade 500 (the base colour).
    #[getter]
    pub fn c500(&self) -> Color {
        Color { inner: self.c500 }
    }
    /// Shade 600.
    #[getter]
    pub fn c600(&self) -> Color {
        Color { inner: self.c600 }
    }
    /// Shade 700.
    #[getter]
    pub fn c700(&self) -> Color {
        Color { inner: self.c700 }
    }
    /// Shade 800.
    #[getter]
    pub fn c800(&self) -> Color {
        Color { inner: self.c800 }
    }
    /// Shade 900.
    #[getter]
    pub fn c900(&self) -> Color {
        Color { inner: self.c900 }
    }
    /// Shade 950 (darkest).
    #[getter]
    pub fn c950(&self) -> Color {
        Color { inner: self.c950 }
    }

    fn __repr__(&self) -> String {
        format!("Palette(c500={:?})", self.c500)
    }

    fn __eq__(&self, other: &Palette) -> bool {
        self == other
    }
}

// ─── Material AccentedPalette ────────────────────────────────────────────────

/// A Material Design palette with accent colours
/// (`style::palette::material::AccentedPalette`).
///
/// Ten shades (`c50` … `c900`) plus four accent shades (`a100`, `a200`, `a400`,
/// `a700`). Predefined palettes are exposed as `MATERIAL_<COLOR>` constants.
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccentedPalette {
    c50: RColor,
    c100: RColor,
    c200: RColor,
    c300: RColor,
    c400: RColor,
    c500: RColor,
    c600: RColor,
    c700: RColor,
    c800: RColor,
    c900: RColor,
    a100: RColor,
    a200: RColor,
    a400: RColor,
    a700: RColor,
}

impl AccentedPalette {
    /// Build a palette from fourteen `0xRRGGBB` values: ten shades then four
    /// accent shades.
    fn from_hex(hex: [u32; 14]) -> Self {
        Self {
            c50: RColor::from_u32(hex[0]),
            c100: RColor::from_u32(hex[1]),
            c200: RColor::from_u32(hex[2]),
            c300: RColor::from_u32(hex[3]),
            c400: RColor::from_u32(hex[4]),
            c500: RColor::from_u32(hex[5]),
            c600: RColor::from_u32(hex[6]),
            c700: RColor::from_u32(hex[7]),
            c800: RColor::from_u32(hex[8]),
            c900: RColor::from_u32(hex[9]),
            a100: RColor::from_u32(hex[10]),
            a200: RColor::from_u32(hex[11]),
            a400: RColor::from_u32(hex[12]),
            a700: RColor::from_u32(hex[13]),
        }
    }
}

#[pymethods]
impl AccentedPalette {
    /// Create a custom accented palette. Omitted shades default to `Color.reset()`.
    #[new]
    #[pyo3(signature = (c50=None, c100=None, c200=None, c300=None, c400=None, c500=None, c600=None, c700=None, c800=None, c900=None, a100=None, a200=None, a400=None, a700=None))]
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        c50: Option<&Color>,
        c100: Option<&Color>,
        c200: Option<&Color>,
        c300: Option<&Color>,
        c400: Option<&Color>,
        c500: Option<&Color>,
        c600: Option<&Color>,
        c700: Option<&Color>,
        c800: Option<&Color>,
        c900: Option<&Color>,
        a100: Option<&Color>,
        a200: Option<&Color>,
        a400: Option<&Color>,
        a700: Option<&Color>,
    ) -> Self {
        Self {
            c50: c50.map_or(RColor::Reset, |c| c.inner),
            c100: c100.map_or(RColor::Reset, |c| c.inner),
            c200: c200.map_or(RColor::Reset, |c| c.inner),
            c300: c300.map_or(RColor::Reset, |c| c.inner),
            c400: c400.map_or(RColor::Reset, |c| c.inner),
            c500: c500.map_or(RColor::Reset, |c| c.inner),
            c600: c600.map_or(RColor::Reset, |c| c.inner),
            c700: c700.map_or(RColor::Reset, |c| c.inner),
            c800: c800.map_or(RColor::Reset, |c| c.inner),
            c900: c900.map_or(RColor::Reset, |c| c.inner),
            a100: a100.map_or(RColor::Reset, |c| c.inner),
            a200: a200.map_or(RColor::Reset, |c| c.inner),
            a400: a400.map_or(RColor::Reset, |c| c.inner),
            a700: a700.map_or(RColor::Reset, |c| c.inner),
        }
    }

    /// Create a palette from ten packed RGB shades followed by four accents.
    #[staticmethod]
    pub fn from_variants(variants: [u32; 14]) -> Self {
        Self::from_hex(variants)
    }

    /// Shade 50 (lightest).
    #[getter]
    pub fn c50(&self) -> Color {
        Color { inner: self.c50 }
    }
    /// Shade 100.
    #[getter]
    pub fn c100(&self) -> Color {
        Color { inner: self.c100 }
    }
    /// Shade 200.
    #[getter]
    pub fn c200(&self) -> Color {
        Color { inner: self.c200 }
    }
    /// Shade 300.
    #[getter]
    pub fn c300(&self) -> Color {
        Color { inner: self.c300 }
    }
    /// Shade 400.
    #[getter]
    pub fn c400(&self) -> Color {
        Color { inner: self.c400 }
    }
    /// Shade 500 (the base colour).
    #[getter]
    pub fn c500(&self) -> Color {
        Color { inner: self.c500 }
    }
    /// Shade 600.
    #[getter]
    pub fn c600(&self) -> Color {
        Color { inner: self.c600 }
    }
    /// Shade 700.
    #[getter]
    pub fn c700(&self) -> Color {
        Color { inner: self.c700 }
    }
    /// Shade 800.
    #[getter]
    pub fn c800(&self) -> Color {
        Color { inner: self.c800 }
    }
    /// Shade 900 (darkest base shade).
    #[getter]
    pub fn c900(&self) -> Color {
        Color { inner: self.c900 }
    }
    /// Accent shade 100.
    #[getter]
    pub fn a100(&self) -> Color {
        Color { inner: self.a100 }
    }
    /// Accent shade 200.
    #[getter]
    pub fn a200(&self) -> Color {
        Color { inner: self.a200 }
    }
    /// Accent shade 400.
    #[getter]
    pub fn a400(&self) -> Color {
        Color { inner: self.a400 }
    }
    /// Accent shade 700.
    #[getter]
    pub fn a700(&self) -> Color {
        Color { inner: self.a700 }
    }

    fn __repr__(&self) -> String {
        format!("AccentedPalette(c500={:?})", self.c500)
    }

    fn __eq__(&self, other: &AccentedPalette) -> bool {
        self == other
    }
}

// ─── Material NonAccentedPalette ─────────────────────────────────────────────

/// A Material Design palette without accent colours
/// (`style::palette::material::NonAccentedPalette`).
///
/// Ten shades (`c50` … `c900`). Predefined palettes are exposed as
/// `MATERIAL_BROWN`, `MATERIAL_GRAY` and `MATERIAL_BLUE_GRAY`.
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NonAccentedPalette {
    c50: RColor,
    c100: RColor,
    c200: RColor,
    c300: RColor,
    c400: RColor,
    c500: RColor,
    c600: RColor,
    c700: RColor,
    c800: RColor,
    c900: RColor,
}

impl NonAccentedPalette {
    /// Build a palette from ten `0xRRGGBB` values ordered `c50` … `c900`.
    fn from_hex(hex: [u32; 10]) -> Self {
        Self {
            c50: RColor::from_u32(hex[0]),
            c100: RColor::from_u32(hex[1]),
            c200: RColor::from_u32(hex[2]),
            c300: RColor::from_u32(hex[3]),
            c400: RColor::from_u32(hex[4]),
            c500: RColor::from_u32(hex[5]),
            c600: RColor::from_u32(hex[6]),
            c700: RColor::from_u32(hex[7]),
            c800: RColor::from_u32(hex[8]),
            c900: RColor::from_u32(hex[9]),
        }
    }
}

#[pymethods]
impl NonAccentedPalette {
    /// Create a custom non-accented palette. Omitted shades default to
    /// `Color.reset()`.
    #[new]
    #[pyo3(signature = (c50=None, c100=None, c200=None, c300=None, c400=None, c500=None, c600=None, c700=None, c800=None, c900=None))]
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        c50: Option<&Color>,
        c100: Option<&Color>,
        c200: Option<&Color>,
        c300: Option<&Color>,
        c400: Option<&Color>,
        c500: Option<&Color>,
        c600: Option<&Color>,
        c700: Option<&Color>,
        c800: Option<&Color>,
        c900: Option<&Color>,
    ) -> Self {
        Self {
            c50: c50.map_or(RColor::Reset, |c| c.inner),
            c100: c100.map_or(RColor::Reset, |c| c.inner),
            c200: c200.map_or(RColor::Reset, |c| c.inner),
            c300: c300.map_or(RColor::Reset, |c| c.inner),
            c400: c400.map_or(RColor::Reset, |c| c.inner),
            c500: c500.map_or(RColor::Reset, |c| c.inner),
            c600: c600.map_or(RColor::Reset, |c| c.inner),
            c700: c700.map_or(RColor::Reset, |c| c.inner),
            c800: c800.map_or(RColor::Reset, |c| c.inner),
            c900: c900.map_or(RColor::Reset, |c| c.inner),
        }
    }

    /// Create a palette from ten packed RGB values in shade order.
    #[staticmethod]
    pub fn from_variants(variants: [u32; 10]) -> Self {
        Self::from_hex(variants)
    }

    /// Shade 50 (lightest).
    #[getter]
    pub fn c50(&self) -> Color {
        Color { inner: self.c50 }
    }
    /// Shade 100.
    #[getter]
    pub fn c100(&self) -> Color {
        Color { inner: self.c100 }
    }
    /// Shade 200.
    #[getter]
    pub fn c200(&self) -> Color {
        Color { inner: self.c200 }
    }
    /// Shade 300.
    #[getter]
    pub fn c300(&self) -> Color {
        Color { inner: self.c300 }
    }
    /// Shade 400.
    #[getter]
    pub fn c400(&self) -> Color {
        Color { inner: self.c400 }
    }
    /// Shade 500 (the base colour).
    #[getter]
    pub fn c500(&self) -> Color {
        Color { inner: self.c500 }
    }
    /// Shade 600.
    #[getter]
    pub fn c600(&self) -> Color {
        Color { inner: self.c600 }
    }
    /// Shade 700.
    #[getter]
    pub fn c700(&self) -> Color {
        Color { inner: self.c700 }
    }
    /// Shade 800.
    #[getter]
    pub fn c800(&self) -> Color {
        Color { inner: self.c800 }
    }
    /// Shade 900 (darkest).
    #[getter]
    pub fn c900(&self) -> Color {
        Color { inner: self.c900 }
    }

    fn __repr__(&self) -> String {
        format!("NonAccentedPalette(c500={:?})", self.c500)
    }

    fn __eq__(&self, other: &NonAccentedPalette) -> bool {
        self == other
    }
}

// ─── Constant tables ─────────────────────────────────────────────────────────

/// Tailwind CSS palettes: Python name and the `0xRRGGBB` values for
/// `c50`, `c100`, `c200`, `c300`, `c400`, `c500`, `c600`, `c700`, `c800`,
/// `c900`, `c950` (same order as `style::palette::tailwind`).
const TAILWIND_PALETTES: &[(&str, [u32; 11])] = &[
    (
        "TAILWIND_SLATE",
        [
            0xf8fafc, 0xf1f5f9, 0xe2e8f0, 0xcbd5e1, 0x94a3b8, 0x64748b, 0x475569, 0x334155,
            0x1e293b, 0x0f172a, 0x020617,
        ],
    ),
    (
        "TAILWIND_GRAY",
        [
            0xf9fafb, 0xf3f4f6, 0xe5e7eb, 0xd1d5db, 0x9ca3af, 0x6b7280, 0x4b5563, 0x374151,
            0x1f2937, 0x111827, 0x030712,
        ],
    ),
    (
        "TAILWIND_ZINC",
        [
            0xfafafa, 0xf4f4f5, 0xe4e4e7, 0xd4d4d8, 0xa1a1aa, 0x71717a, 0x52525b, 0x3f3f46,
            0x27272a, 0x18181b, 0x09090b,
        ],
    ),
    (
        "TAILWIND_NEUTRAL",
        [
            0xfafafa, 0xf5f5f5, 0xe5e5e5, 0xd4d4d4, 0xa3a3a3, 0x737373, 0x525252, 0x404040,
            0x262626, 0x171717, 0x0a0a0a,
        ],
    ),
    (
        "TAILWIND_STONE",
        [
            0xfafaf9, 0xf5f5f4, 0xe7e5e4, 0xd6d3d1, 0xa8a29e, 0x78716c, 0x57534e, 0x44403c,
            0x292524, 0x1c1917, 0x0c0a09,
        ],
    ),
    (
        "TAILWIND_RED",
        [
            0xfef2f2, 0xfee2e2, 0xfecaca, 0xfca5a5, 0xf87171, 0xef4444, 0xdc2626, 0xb91c1c,
            0x991b1b, 0x7f1d1d, 0x450a0a,
        ],
    ),
    (
        "TAILWIND_ORANGE",
        [
            0xfff7ed, 0xffedd5, 0xfed7aa, 0xfdba74, 0xfb923c, 0xf97316, 0xea580c, 0xc2410c,
            0x9a3412, 0x7c2d12, 0x431407,
        ],
    ),
    (
        "TAILWIND_AMBER",
        [
            0xfffbeb, 0xfef3c7, 0xfde68a, 0xfcd34d, 0xfbbf24, 0xf59e0b, 0xd97706, 0xb45309,
            0x92400e, 0x78350f, 0x451a03,
        ],
    ),
    (
        "TAILWIND_YELLOW",
        [
            0xfefce8, 0xfef9c3, 0xfef08a, 0xfde047, 0xfacc15, 0xeab308, 0xca8a04, 0xa16207,
            0x854d0e, 0x713f12, 0x422006,
        ],
    ),
    (
        "TAILWIND_LIME",
        [
            0xf7fee7, 0xecfccb, 0xd9f99d, 0xbef264, 0xa3e635, 0x84cc16, 0x65a30d, 0x4d7c0f,
            0x3f6212, 0x365314, 0x1a2e05,
        ],
    ),
    (
        "TAILWIND_GREEN",
        [
            0xf0fdf4, 0xdcfce7, 0xbbf7d0, 0x86efac, 0x4ade80, 0x22c55e, 0x16a34a, 0x15803d,
            0x166534, 0x14532d, 0x052e16,
        ],
    ),
    (
        "TAILWIND_EMERALD",
        [
            0xecfdf5, 0xd1fae5, 0xa7f3d0, 0x6ee7b7, 0x34d399, 0x10b981, 0x059669, 0x047857,
            0x065f46, 0x064e3b, 0x022c22,
        ],
    ),
    (
        "TAILWIND_TEAL",
        [
            0xf0fdfa, 0xccfbf1, 0x99f6e4, 0x5eead4, 0x2dd4bf, 0x14b8a6, 0x0d9488, 0x0f766e,
            0x115e59, 0x134e4a, 0x042f2e,
        ],
    ),
    (
        "TAILWIND_CYAN",
        [
            0xecfeff, 0xcffafe, 0xa5f3fc, 0x67e8f9, 0x22d3ee, 0x06b6d4, 0x0891b2, 0x0e7490,
            0x155e75, 0x164e63, 0x083344,
        ],
    ),
    (
        "TAILWIND_SKY",
        [
            0xf0f9ff, 0xe0f2fe, 0xbae6fd, 0x7dd3fc, 0x38bdf8, 0x0ea5e9, 0x0284c7, 0x0369a1,
            0x075985, 0x0c4a6e, 0x082f49,
        ],
    ),
    (
        "TAILWIND_BLUE",
        [
            0xeff6ff, 0xdbeafe, 0xbfdbfe, 0x93c5fd, 0x60a5fa, 0x3b82f6, 0x2563eb, 0x1d4ed8,
            0x1e40af, 0x1e3a8a, 0x172554,
        ],
    ),
    (
        "TAILWIND_INDIGO",
        [
            0xeef2ff, 0xe0e7ff, 0xc7d2fe, 0xa5b4fc, 0x818cf8, 0x6366f1, 0x4f46e5, 0x4338ca,
            0x3730a3, 0x312e81, 0x1e1b4b,
        ],
    ),
    (
        "TAILWIND_VIOLET",
        [
            0xf5f3ff, 0xede9fe, 0xddd6fe, 0xc4b5fd, 0xa78bfa, 0x8b5cf6, 0x7c3aed, 0x6d28d9,
            0x5b21b6, 0x4c1d95, 0x2e1065,
        ],
    ),
    (
        "TAILWIND_PURPLE",
        [
            0xfaf5ff, 0xf3e8ff, 0xe9d5ff, 0xd8b4fe, 0xc084fc, 0xa855f7, 0x9333ea, 0x7e22ce,
            0x6b21a8, 0x581c87, 0x3b0764,
        ],
    ),
    (
        "TAILWIND_FUCHSIA",
        [
            0xfdf4ff, 0xfae8ff, 0xf5d0fe, 0xf0abfc, 0xe879f9, 0xd946ef, 0xc026d3, 0xa21caf,
            0x86198f, 0x701a75, 0x4a044e,
        ],
    ),
    (
        "TAILWIND_PINK",
        [
            0xfdf2f8, 0xfce7f3, 0xfbcfe8, 0xf9a8d4, 0xf472b6, 0xec4899, 0xdb2777, 0xbe185d,
            0x9d174d, 0x831843, 0x500724,
        ],
    ),
    (
        "TAILWIND_ROSE",
        [
            0xfff1f2, 0xffe4e6, 0xfecdd3, 0xfda4af, 0xfb7185, 0xf43f5e, 0xe11d48, 0xbe123c,
            0x9f1239, 0x881337, 0x4c0519,
        ],
    ),
];

/// Material Design accented palettes: Python name and `0xRRGGBB` values for
/// `c50`, `c100`, `c200`, `c300`, `c400`, `c500`, `c600`, `c700`, `c800`,
/// `c900`, `a100`, `a200`, `a400`, `a700`.
const MATERIAL_ACCENTED_PALETTES: &[(&str, [u32; 14])] = &[
    (
        "MATERIAL_RED",
        [
            0xFFEBEE, 0xFFCDD2, 0xEF9A9A, 0xE57373, 0xEF5350, 0xF44336, 0xE53935, 0xD32F2F,
            0xC62828, 0xB71C1C, 0xFF8A80, 0xFF5252, 0xFF1744, 0xD50000,
        ],
    ),
    (
        "MATERIAL_PINK",
        [
            0xFCE4EC, 0xF8BBD0, 0xF48FB1, 0xF06292, 0xEC407A, 0xE91E63, 0xD81B60, 0xC2185B,
            0xAD1457, 0x880E4F, 0xFF80AB, 0xFF4081, 0xF50057, 0xC51162,
        ],
    ),
    (
        "MATERIAL_PURPLE",
        [
            0xF3E5F5, 0xE1BEE7, 0xCE93D8, 0xBA68C8, 0xAB47BC, 0x9C27B0, 0x8E24AA, 0x7B1FA2,
            0x6A1B9A, 0x4A148C, 0xEA80FC, 0xE040FB, 0xD500F9, 0xAA00FF,
        ],
    ),
    (
        "MATERIAL_DEEP_PURPLE",
        [
            0xEDE7F6, 0xD1C4E9, 0xB39DDB, 0x9575CD, 0x7E57C2, 0x673AB7, 0x5E35B1, 0x512DA8,
            0x4527A0, 0x311B92, 0xB388FF, 0x7C4DFF, 0x651FFF, 0x6200EA,
        ],
    ),
    (
        "MATERIAL_INDIGO",
        [
            0xE8EAF6, 0xC5CAE9, 0x9FA8DA, 0x7986CB, 0x5C6BC0, 0x3F51B5, 0x3949AB, 0x303F9F,
            0x283593, 0x1A237E, 0x8C9EFF, 0x536DFE, 0x3D5AFE, 0x304FFE,
        ],
    ),
    (
        "MATERIAL_BLUE",
        [
            0xE3F2FD, 0xBBDEFB, 0x90CAF9, 0x64B5F6, 0x42A5F5, 0x2196F3, 0x1E88E5, 0x1976D2,
            0x1565C0, 0x0D47A1, 0x82B1FF, 0x448AFF, 0x2979FF, 0x2962FF,
        ],
    ),
    (
        "MATERIAL_LIGHT_BLUE",
        [
            0xE1F5FE, 0xB3E5FC, 0x81D4FA, 0x4FC3F7, 0x29B6F6, 0x03A9F4, 0x039BE5, 0x0288D1,
            0x0277BD, 0x01579B, 0x80D8FF, 0x40C4FF, 0x00B0FF, 0x0091EA,
        ],
    ),
    (
        "MATERIAL_CYAN",
        [
            0xE0F7FA, 0xB2EBF2, 0x80DEEA, 0x4DD0E1, 0x26C6DA, 0x00BCD4, 0x00ACC1, 0x0097A7,
            0x00838F, 0x006064, 0x84FFFF, 0x18FFFF, 0x00E5FF, 0x00B8D4,
        ],
    ),
    (
        "MATERIAL_TEAL",
        [
            0xE0F2F1, 0xB2DFDB, 0x80CBC4, 0x4DB6AC, 0x26A69A, 0x009688, 0x00897B, 0x00796B,
            0x00695C, 0x004D40, 0xA7FFEB, 0x64FFDA, 0x1DE9B6, 0x00BFA5,
        ],
    ),
    (
        "MATERIAL_GREEN",
        [
            0xE8F5E9, 0xC8E6C9, 0xA5D6A7, 0x81C784, 0x66BB6A, 0x4CAF50, 0x43A047, 0x388E3C,
            0x2E7D32, 0x1B5E20, 0xB9F6CA, 0x69F0AE, 0x00E676, 0x00C853,
        ],
    ),
    (
        "MATERIAL_LIGHT_GREEN",
        [
            0xF1F8E9, 0xDCEDC8, 0xC5E1A5, 0xAED581, 0x9CCC65, 0x8BC34A, 0x7CB342, 0x689F38,
            0x558B2F, 0x33691E, 0xCCFF90, 0xB2FF59, 0x76FF03, 0x64DD17,
        ],
    ),
    (
        "MATERIAL_LIME",
        [
            0xF9FBE7, 0xF0F4C3, 0xE6EE9C, 0xDCE775, 0xD4E157, 0xCDDC39, 0xC0CA33, 0xAFB42B,
            0x9E9D24, 0x827717, 0xF4FF81, 0xEEFF41, 0xC6FF00, 0xAEEA00,
        ],
    ),
    (
        "MATERIAL_YELLOW",
        [
            0xFFFDE7, 0xFFF9C4, 0xFFF59D, 0xFFF176, 0xFFEE58, 0xFFEB3B, 0xFDD835, 0xFBC02D,
            0xF9A825, 0xF57F17, 0xFFFF8D, 0xFFFF00, 0xFFEA00, 0xFFD600,
        ],
    ),
    (
        "MATERIAL_AMBER",
        [
            0xFFF8E1, 0xFFECB3, 0xFFE082, 0xFFD54F, 0xFFCA28, 0xFFC107, 0xFFB300, 0xFFA000,
            0xFF8F00, 0xFF6F00, 0xFFE57F, 0xFFD740, 0xFFC400, 0xFFAB00,
        ],
    ),
    (
        "MATERIAL_ORANGE",
        [
            0xFFF3E0, 0xFFE0B2, 0xFFCC80, 0xFFB74D, 0xFFA726, 0xFF9800, 0xFB8C00, 0xF57C00,
            0xEF6C00, 0xE65100, 0xFFD180, 0xFFAB40, 0xFF9100, 0xFF6D00,
        ],
    ),
    (
        "MATERIAL_DEEP_ORANGE",
        [
            0xFBE9E7, 0xFFCCBC, 0xFFAB91, 0xFF8A65, 0xFF7043, 0xFF5722, 0xF4511E, 0xE64A19,
            0xD84315, 0xBF360C, 0xFF9E80, 0xFF6E40, 0xFF3D00, 0xDD2C00,
        ],
    ),
];

/// Material Design non-accented palettes: Python name and `0xRRGGBB` values
/// for `c50` … `c900`.
const MATERIAL_NON_ACCENTED_PALETTES: &[(&str, [u32; 10])] = &[
    (
        "MATERIAL_BROWN",
        [
            0xEFEBE9, 0xD7CCC8, 0xBCAAA4, 0xA1887F, 0x8D6E63, 0x795548, 0x6D4C41, 0x5D4037,
            0x4E342E, 0x3E2723,
        ],
    ),
    (
        "MATERIAL_GRAY",
        [
            0xFAFAFA, 0xF5F5F5, 0xEEEEEE, 0xE0E0E0, 0xBDBDBD, 0x9E9E9E, 0x757575, 0x616161,
            0x424242, 0x212121,
        ],
    ),
    (
        "MATERIAL_BLUE_GRAY",
        [
            0xECEFF1, 0xCFD8DC, 0xB0BEC5, 0x90A4AE, 0x78909C, 0x607D8B, 0x546E7A, 0x455A64,
            0x37474F, 0x263238,
        ],
    ),
];

// ─── Registration ────────────────────────────────────────────────────────────

/// Register the palette classes and the 45 palette constants.
pub fn register_palette(py: Python<'_>, m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<Palette>()?;
    m.add_class::<AccentedPalette>()?;
    m.add_class::<NonAccentedPalette>()?;

    for &(name, hex) in TAILWIND_PALETTES {
        m.add(name, Py::new(py, Palette::from_hex(hex))?)?;
    }
    for &(name, hex) in MATERIAL_ACCENTED_PALETTES {
        m.add(name, Py::new(py, AccentedPalette::from_hex(hex))?)?;
    }
    for &(name, hex) in MATERIAL_NON_ACCENTED_PALETTES {
        m.add(name, Py::new(py, NonAccentedPalette::from_hex(hex))?)?;
    }

    // Black and white are plain colours upstream (not palettes).
    m.add("TAILWIND_BLACK", Py::new(py, color_from_hex(0x000000))?)?;
    m.add("TAILWIND_WHITE", Py::new(py, color_from_hex(0xffffff))?)?;
    m.add("MATERIAL_BLACK", Py::new(py, color_from_hex(0x000000))?)?;
    m.add("MATERIAL_WHITE", Py::new(py, color_from_hex(0xFFFFFF))?)?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn palette_constants_are_complete_and_unique() {
        let mut names = std::collections::HashSet::new();
        for &(name, _) in TAILWIND_PALETTES {
            assert!(names.insert(name), "duplicate palette constant {name}");
        }
        for &(name, _) in MATERIAL_ACCENTED_PALETTES {
            assert!(names.insert(name), "duplicate palette constant {name}");
        }
        for &(name, _) in MATERIAL_NON_ACCENTED_PALETTES {
            assert!(names.insert(name), "duplicate palette constant {name}");
        }
        assert!(names.insert("TAILWIND_BLACK"));
        assert!(names.insert("TAILWIND_WHITE"));
        assert!(names.insert("MATERIAL_BLACK"));
        assert!(names.insert("MATERIAL_WHITE"));
        // 22 tailwind + 16 accented + 3 non-accented + 4 black/white = 45.
        assert_eq!(names.len(), 45);
    }

    #[test]
    fn spot_check_hex_values() {
        assert_eq!(
            Palette::from_hex(TAILWIND_PALETTES[15].1).c500,
            RColor::Rgb(59, 130, 246)
        );
        assert_eq!(
            AccentedPalette::from_hex(MATERIAL_ACCENTED_PALETTES[0].1).c500,
            RColor::Rgb(244, 67, 54)
        );
        assert_eq!(
            NonAccentedPalette::from_hex(MATERIAL_NON_ACCENTED_PALETTES[1].1).c50,
            RColor::Rgb(250, 250, 250)
        );
    }
}
