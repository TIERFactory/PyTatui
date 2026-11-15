// src/widgets/gauge.rs
//! Python bindings for `Gauge` and `LineGauge`.

use pyo3::exceptions::{PyTypeError, PyValueError};
use pyo3::prelude::*;
use ratatui::Frame as RFrame;
use ratatui::layout::Rect as RRect;
use ratatui::style::Color as RColor;
use ratatui::symbols::line;
use ratatui::text::{Line as RLine, Span as RSpan};
use ratatui::widgets::{Gauge as RGauge, LineGauge as RLineGauge};

use crate::style::Style;
use crate::symbols::LineSet;
use crate::widgets::block::Block;

/// A filled progress bar spanning the full area.
///
/// ```python
/// from pytatui import Gauge, Style, Color, Block
///
/// gauge = (Gauge()
///     .block(Block().bordered().title("Progress"))
///     .percent(42)
///     .style(Style().fg(Color.green()))
///     .label("42%"))
/// ```
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Debug)]
pub struct Gauge {
    block: Option<Block>,
    percent: u16,
    style: Option<Style>,
    gauge_style: Option<Style>,
    label: Option<RSpan<'static>>,
    ratio: Option<f64>,
    use_unicode: bool,
}

impl Gauge {
    pub(crate) fn to_ratatui(&self) -> RGauge<'_> {
        let ratio = self.ratio.unwrap_or_else(|| self.percent as f64 / 100.0);
        let mut g = RGauge::default().ratio(ratio.clamp(0.0, 1.0));

        if let Some(ref b) = self.block {
            g = g.block(b.to_ratatui());
        }
        if let Some(ref s) = self.style {
            g = g.style(s.inner);
        }
        if let Some(ref s) = self.gauge_style {
            g = g.gauge_style(s.inner);
        }
        if let Some(ref l) = self.label {
            g = g.label(l.clone());
        }
        if self.use_unicode {
            g = g.use_unicode(true);
        }
        g
    }
}

impl Gauge {
    pub(crate) fn render_raw(&self, frame: &mut RFrame<'_>, area: RRect) -> PyResult<()> {
        frame.render_widget(self.to_ratatui(), area);
        Ok(())
    }
}

#[pymethods]
impl Gauge {
    #[new]
    pub fn new() -> Self {
        Self {
            block: None,
            percent: 0,
            style: None,
            gauge_style: None,
            label: None,
            ratio: None,
            use_unicode: false,
        }
    }

    pub fn block(&self, block: &Block) -> Gauge {
        let mut g = self.clone();
        g.block = Some(block.clone());
        g
    }
    pub fn percent(&self, pct: u16) -> Gauge {
        let mut g = self.clone();
        g.percent = pct.min(100);
        g.ratio = None;
        g
    }
    pub fn ratio(&self, ratio: f64) -> PyResult<Gauge> {
        if ratio.is_nan() {
            return Err(PyValueError::new_err("ratio must not be NaN"));
        }
        let mut g = self.clone();
        g.ratio = Some(ratio.clamp(0.0, 1.0));
        Ok(g)
    }
    pub fn style(&self, style: &Style) -> Gauge {
        let mut g = self.clone();
        g.style = Some(style.clone());
        g
    }
    pub fn gauge_style(&self, style: &Style) -> Gauge {
        let mut g = self.clone();
        g.gauge_style = Some(style.clone());
        g
    }
    pub fn label(&self, label: &Bound<'_, PyAny>) -> PyResult<Gauge> {
        let mut g = self.clone();
        g.label = Some(super::span_from_py(label)?);
        Ok(g)
    }
    pub fn use_unicode(&self, v: bool) -> Gauge {
        let mut g = self.clone();
        g.use_unicode = v;
        g
    }

    fn __repr__(&self) -> String {
        format!("Gauge(percent={})", self.percent)
    }
}

/// A thin single-line progress indicator.
///
/// ```python
/// from pytatui import LineGauge, Style, Color
///
/// lg = (LineGauge()
///     .ratio(0.65)
///     .style(Style().fg(Color.blue())))
/// ```
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Debug)]
pub struct LineGauge {
    block: Option<Block>,
    ratio: f64,
    style: Option<Style>,
    filled_style: Option<Style>,
    unfilled_style: Option<Style>,
    filled_symbol: Option<String>,
    unfilled_symbol: Option<String>,
    label: Option<RLine<'static>>,
}

impl LineGauge {
    pub(crate) fn to_ratatui(&self) -> RLineGauge<'_> {
        let mut g = RLineGauge::default().ratio(self.ratio);

        if let Some(ref b) = self.block {
            g = g.block(b.to_ratatui());
        }
        if let Some(ref s) = self.style {
            g = g.style(s.inner);
        }
        if let Some(ref s) = self.filled_style {
            g = g.filled_style(s.inner);
        }
        if let Some(ref s) = self.unfilled_style {
            g = g.unfilled_style(s.inner);
        }
        if let Some(ref sym) = self.filled_symbol {
            g = g.filled_symbol(sym);
        }
        if let Some(ref sym) = self.unfilled_symbol {
            g = g.unfilled_symbol(sym);
        }
        if let Some(ref l) = self.label {
            g = g.label(l.clone());
        }
        g
    }
}

impl LineGauge {
    pub(crate) fn render_raw(&self, frame: &mut RFrame<'_>, area: RRect) -> PyResult<()> {
        frame.render_widget(self.to_ratatui(), area);
        Ok(())
    }
}

#[pymethods]
impl LineGauge {
    #[new]
    pub fn new() -> Self {
        Self {
            block: None,
            ratio: 0.0,
            style: None,
            filled_style: None,
            unfilled_style: None,
            filled_symbol: None,
            unfilled_symbol: None,
            label: None,
        }
    }
    pub fn block(&self, block: &Block) -> LineGauge {
        let mut g = self.clone();
        g.block = Some(block.clone());
        g
    }
    pub fn ratio(&self, ratio: f64) -> PyResult<LineGauge> {
        if ratio.is_nan() {
            return Err(PyValueError::new_err("ratio must not be NaN"));
        }
        let mut g = self.clone();
        g.ratio = ratio.clamp(0.0, 1.0);
        Ok(g)
    }
    pub fn percent(&self, pct: u16) -> PyResult<LineGauge> {
        self.ratio(pct as f64 / 100.0)
    }
    pub fn style(&self, style: &Style) -> LineGauge {
        let mut g = self.clone();
        g.style = Some(style.clone());
        g
    }
    pub fn gauge_style(&self, style: &Style) -> LineGauge {
        let mut g = self.clone();
        let value = style.inner;
        g.filled_style = Some(Style {
            inner: value
                .fg(value.fg.unwrap_or(RColor::Reset))
                .bg(RColor::Reset),
        });
        g.unfilled_style = Some(Style {
            inner: value
                .fg(value.bg.unwrap_or(RColor::Reset))
                .bg(RColor::Reset),
        });
        g
    }
    pub fn label(&self, label: &Bound<'_, PyAny>) -> PyResult<LineGauge> {
        let mut g = self.clone();
        g.label = Some(super::line_from_py(label)?);
        Ok(g)
    }
    /// Set both line symbols from a LineSet or "normal", "thick", "double".
    pub fn line_set(&self, name: &Bound<'_, PyAny>) -> PyResult<LineGauge> {
        let horizontal = if let Ok(set) = name.extract::<LineSet>() {
            set.horizontal
        } else if let Ok(name) = name.extract::<String>() {
            match name.as_str() {
                "double" => line::DOUBLE.horizontal,
                "thick" => line::THICK.horizontal,
                _ => line::NORMAL.horizontal,
            }
            .to_owned()
        } else {
            return Err(PyTypeError::new_err(
                "line_set expects a LineSet or a string",
            ));
        };
        let mut g = self.clone();
        g.filled_symbol = Some(horizontal.clone());
        g.unfilled_symbol = Some(horizontal);
        Ok(g)
    }
    /// Symbol used for the filled part of the gauge.
    pub fn filled_symbol(&self, symbol: &str) -> LineGauge {
        let mut g = self.clone();
        g.filled_symbol = Some(symbol.to_string());
        g
    }
    /// Symbol used for the unfilled part of the gauge.
    pub fn unfilled_symbol(&self, symbol: &str) -> LineGauge {
        let mut g = self.clone();
        g.unfilled_symbol = Some(symbol.to_string());
        g
    }
    /// Style of the filled part of the gauge.
    pub fn filled_style(&self, style: &Style) -> LineGauge {
        let mut g = self.clone();
        g.filled_style = Some(style.clone());
        g
    }
    /// Style of the unfilled part of the gauge.
    pub fn unfilled_style(&self, style: &Style) -> LineGauge {
        let mut g = self.clone();
        g.unfilled_style = Some(style.clone());
        g
    }

    fn __repr__(&self) -> String {
        format!("LineGauge(ratio={:.2})", self.ratio)
    }
}

pub fn register_gauge(_py: Python<'_>, m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<Gauge>()?;
    m.add_class::<LineGauge>()?;
    Ok(())
}
