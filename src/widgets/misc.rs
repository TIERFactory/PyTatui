//! Misc widgets and widget option types.
//!
//! This module binds the small ratatui-widgets surface that does not belong to
//! one of the "large" widget modules:
//!
//! - [`Fill`] — paints every cell of its area with one symbol + style.
//! - [`RatatuiLogo`] + [`RatatuiLogoSize`] — the Ratatui logo widget and its
//!   size enum (`Tiny` / `Small`).
//! - [`Wrap`] — paragraph wrapping configuration (`trim`), used by
//!   [`Paragraph.wrapping`](crate::Paragraph).
//! - [`RenderDirection`] — sparkline render direction
//!   (`LeftToRight` / `RightToLeft`).
//! - [`ScrollDirection`] — scrollbar scroll direction (`Forward` / `Backward`).
//! - [`SparklineBar`] — a single sparkline bar: optional value + optional style.
//!
//! # Integration note
//!
//! `Fill` and `RatatuiLogo` are renderable ratatui widgets but they are not yet
//! listed in `Frame.render_widget`'s dispatch table in `src/terminal.rs` (that
//! file is owned by the terminal agent). Until that list is extended, the
//! `render_raw` helpers below are intentionally unused — they are the hooks the
//! frame dispatch calls once the type is added there.

// PyO3's `from_py_object` opt-in generates a `clone()` for `#[pyclass]` wrappers;
// clippy 1.99+ flags that generated clone for wrappers that also derive `Copy`.
#![allow(clippy::clone_on_copy)]

use pyo3::prelude::*;
use ratatui::Frame as RFrame;
use ratatui::layout::Rect as RRect;
use ratatui::widgets::{
    Fill as RFill, RatatuiLogo as RRatatuiLogo, RatatuiLogoSize as RRatatuiLogoSize,
    RenderDirection as RRenderDirection, ScrollDirection as RScrollDirection,
    SparklineBar as RSparklineBar,
};

use crate::style::Style;

// ─── Fill ────────────────────────────────────────────────────────────────────

/// A widget that fills its whole area with a single repeated symbol and style.
///
/// ```python
/// from pytatui import Fill, Style, Color
///
/// fill = Fill("█").style(Style().fg(Color.blue()))
/// # frame.render_widget(fill, area)
/// ```
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Debug)]
pub struct Fill {
    symbol: String,
    style: Option<Style>,
}

// Only reachable from `Frame.render_widget` once terminal.rs lists `Fill`.
#[allow(dead_code)]
impl Fill {
    pub(crate) fn to_ratatui(&self) -> RFill<'static> {
        let mut fill = RFill::new(self.symbol.clone());
        if let Some(ref style) = self.style {
            fill = fill.style(style.inner);
        }
        fill
    }

    pub(crate) fn render_raw(&self, frame: &mut RFrame<'_>, area: RRect) -> PyResult<()> {
        frame.render_widget(self.to_ratatui(), area);
        Ok(())
    }
}

#[pymethods]
impl Fill {
    /// Create a fill widget that paints `symbol` into every cell.
    #[new]
    #[pyo3(signature = (symbol=" "))]
    pub fn new(symbol: &str) -> Self {
        Self {
            symbol: symbol.to_string(),
            style: None,
        }
    }

    /// Set the style painted into every cell.
    pub fn style(&self, style: &Style) -> Fill {
        let mut fill = self.clone();
        fill.style = Some(style.clone());
        fill
    }

    /// Set the symbol painted into every cell.
    pub fn symbol(&self, symbol: &str) -> Fill {
        let mut fill = self.clone();
        fill.symbol = symbol.to_string();
        fill
    }

    fn __repr__(&self) -> String {
        format!("Fill(symbol={:?})", self.symbol)
    }
}

// ─── RatatuiLogoSize / RatatuiLogo ───────────────────────────────────────────

/// Size of the [`RatatuiLogo`] widget.
#[pyclass(module = "pytatui", eq, eq_int, from_py_object)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RatatuiLogoSize {
    /// Tiny logo (2x15 characters, the default).
    Tiny,
    /// Small logo (2x27 characters).
    Small,
}

impl RatatuiLogoSize {
    pub(crate) fn to_ratatui(self) -> RRatatuiLogoSize {
        match self {
            RatatuiLogoSize::Tiny => RRatatuiLogoSize::Tiny,
            RatatuiLogoSize::Small => RRatatuiLogoSize::Small,
        }
    }
}

#[pymethods]
impl RatatuiLogoSize {
    fn __repr__(&self) -> &'static str {
        match self {
            RatatuiLogoSize::Tiny => "RatatuiLogoSize.Tiny",
            RatatuiLogoSize::Small => "RatatuiLogoSize.Small",
        }
    }

    fn __str__(&self) -> &'static str {
        match self {
            RatatuiLogoSize::Tiny => "Tiny",
            RatatuiLogoSize::Small => "Small",
        }
    }
}

/// A widget that renders the Ratatui logo.
///
/// The logo is two lines tall and comes in two sizes.
///
/// ```python
/// from pytatui import RatatuiLogo
///
/// logo = RatatuiLogo.tiny()
/// # frame.render_widget(logo, area)
/// ```
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Copy, Debug)]
pub struct RatatuiLogo {
    size: RatatuiLogoSize,
}

// Only reachable from `Frame.render_widget` once terminal.rs lists `RatatuiLogo`.
#[allow(dead_code)]
impl RatatuiLogo {
    pub(crate) fn to_ratatui(self) -> RRatatuiLogo {
        RRatatuiLogo::new(self.size.to_ratatui())
    }

    pub(crate) fn render_raw(&self, frame: &mut RFrame<'_>, area: RRect) -> PyResult<()> {
        frame.render_widget(self.to_ratatui(), area);
        Ok(())
    }
}

#[pymethods]
impl RatatuiLogo {
    /// Create a logo; `size` defaults to `RatatuiLogoSize.Tiny`.
    #[new]
    #[pyo3(signature = (size=None))]
    pub fn new(size: Option<&RatatuiLogoSize>) -> Self {
        Self {
            size: size.copied().unwrap_or(RatatuiLogoSize::Tiny),
        }
    }

    /// Create the tiny (default) logo.
    #[staticmethod]
    pub fn tiny() -> Self {
        Self {
            size: RatatuiLogoSize::Tiny,
        }
    }

    /// Create the small logo.
    #[staticmethod]
    pub fn small() -> Self {
        Self {
            size: RatatuiLogoSize::Small,
        }
    }

    /// Set the logo size.
    pub fn size(&self, size: &RatatuiLogoSize) -> RatatuiLogo {
        let mut logo = *self;
        logo.size = *size;
        logo
    }

    fn __repr__(&self) -> String {
        match self.size {
            RatatuiLogoSize::Tiny => "RatatuiLogo(size=Tiny)".to_string(),
            RatatuiLogoSize::Small => "RatatuiLogo(size=Small)".to_string(),
        }
    }
}

// ─── Wrap ────────────────────────────────────────────────────────────────────

/// How a [`Paragraph`](crate::Paragraph) wraps text across lines.
///
/// Mirrors `ratatui::widgets::Wrap`:
///
/// - `Wrap(trim=True)` — leading whitespace of wrapped lines is trimmed.
/// - `Wrap(trim=False)` — indentation is preserved (the upstream default).
///
/// ```python
/// from pytatui import Paragraph, Wrap
///
/// para = Paragraph.from_string("long text ...").wrapping(Wrap(trim=True))
/// ```
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Copy, Debug, Default)]
pub struct Wrap {
    pub(crate) trim: bool,
}

#[pymethods]
impl Wrap {
    /// Create a wrapping configuration. `trim` defaults to `False` (upstream default).
    #[new]
    #[pyo3(signature = (trim=false))]
    pub fn new(trim: bool) -> Self {
        Self { trim }
    }

    /// Whether leading whitespace is trimmed from wrapped lines.
    #[getter]
    pub fn trim(&self) -> bool {
        self.trim
    }

    fn __repr__(&self) -> String {
        format!("Wrap(trim={})", self.trim)
    }

    fn __eq__(&self, other: &Wrap) -> bool {
        self.trim == other.trim
    }
}

// ─── RenderDirection ─────────────────────────────────────────────────────────

/// Direction in which a [`Sparkline`](crate::Sparkline) is rendered.
#[pyclass(module = "pytatui", eq, eq_int, from_py_object)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RenderDirection {
    /// The first value is on the left, going to the right (default).
    LeftToRight,
    /// The first value is on the right, going to the left.
    RightToLeft,
}

impl RenderDirection {
    pub(crate) fn to_ratatui(self) -> RRenderDirection {
        match self {
            RenderDirection::LeftToRight => RRenderDirection::LeftToRight,
            RenderDirection::RightToLeft => RRenderDirection::RightToLeft,
        }
    }
}

#[pymethods]
impl RenderDirection {
    fn __repr__(&self) -> &'static str {
        match self {
            RenderDirection::LeftToRight => "RenderDirection.LeftToRight",
            RenderDirection::RightToLeft => "RenderDirection.RightToLeft",
        }
    }

    fn __str__(&self) -> &'static str {
        match self {
            RenderDirection::LeftToRight => "LeftToRight",
            RenderDirection::RightToLeft => "RightToLeft",
        }
    }
}

// ─── ScrollDirection ─────────────────────────────────────────────────────────

/// Direction of a scroll, used by `ScrollbarState.scroll` and scroll helpers.
#[pyclass(module = "pytatui", eq, eq_int, from_py_object)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ScrollDirection {
    /// Forward (downwards / rightwards) scroll direction.
    Forward,
    /// Backward (upwards / leftwards) scroll direction.
    Backward,
}

impl ScrollDirection {
    pub(crate) fn to_ratatui(self) -> RScrollDirection {
        match self {
            ScrollDirection::Forward => RScrollDirection::Forward,
            ScrollDirection::Backward => RScrollDirection::Backward,
        }
    }
}

#[pymethods]
impl ScrollDirection {
    fn __repr__(&self) -> &'static str {
        match self {
            ScrollDirection::Forward => "ScrollDirection.Forward",
            ScrollDirection::Backward => "ScrollDirection.Backward",
        }
    }

    fn __str__(&self) -> &'static str {
        match self {
            ScrollDirection::Forward => "Forward",
            ScrollDirection::Backward => "Backward",
        }
    }
}

// ─── SparklineBar ────────────────────────────────────────────────────────────

/// One bar of a [`Sparkline`](crate::Sparkline).
///
/// A bar has an optional value (`None` means "absent", rendered with the
/// sparkline's absent-value symbol/style) and an optional style that is patched
/// on top of the sparkline style.
///
/// ```python
/// from pytatui import Sparkline, SparklineBar, Style, Color
///
/// spark = Sparkline().data([
///     SparklineBar(3),
///     SparklineBar(5).style(Style().fg(Color.red())),
///     SparklineBar(None),          # absent value
/// ])
/// ```
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Debug)]
pub struct SparklineBar {
    pub(crate) value: Option<u64>,
    pub(crate) style: Option<Style>,
}

impl SparklineBar {
    /// A present bar with the given value and no bar-specific style.
    pub(crate) fn from_value(value: u64) -> Self {
        Self {
            value: Some(value),
            style: None,
        }
    }

    /// An absent bar (upstream `SparklineBar::from(None)`).
    pub(crate) fn empty() -> Self {
        Self {
            value: None,
            style: None,
        }
    }

    pub(crate) fn to_ratatui(&self) -> RSparklineBar {
        RSparklineBar::from(self.value).style(self.style.as_ref().map(|s| s.inner))
    }
}

#[pymethods]
impl SparklineBar {
    /// Create a bar. `value=None` marks the bar as absent.
    #[new]
    #[pyo3(signature = (value=None, style=None))]
    pub fn new(value: Option<u64>, style: Option<&Style>) -> Self {
        Self {
            value,
            style: style.cloned(),
        }
    }

    /// An absent bar (equivalent to `SparklineBar(None)`).
    #[staticmethod]
    pub fn absent() -> Self {
        Self::empty()
    }

    /// Set the style of this bar (patched on top of the sparkline style).
    pub fn style(&self, style: &Style) -> SparklineBar {
        let mut bar = self.clone();
        bar.style = Some(style.clone());
        bar
    }

    /// The value of the bar, or `None` when the bar is absent.
    #[getter]
    pub fn value(&self) -> Option<u64> {
        self.value
    }

    fn __repr__(&self) -> String {
        match self.value {
            Some(value) => format!("SparklineBar(value={value})"),
            None => "SparklineBar(None)".to_string(),
        }
    }
}

// ─── Registration ────────────────────────────────────────────────────────────

/// Register the misc widgets and option types.
pub fn register_misc(_py: Python<'_>, m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<Fill>()?;
    m.add_class::<RatatuiLogo>()?;
    m.add_class::<RatatuiLogoSize>()?;
    m.add_class::<Wrap>()?;
    m.add_class::<RenderDirection>()?;
    m.add_class::<ScrollDirection>()?;
    m.add_class::<SparklineBar>()?;
    Ok(())
}
