//! Python binding for the `Sparkline` widget.
//!
//! ratatui 0.30 changed `Sparkline::data()` to accept
//! `IntoIterator<Item = SparklineBar>` (instead of `&[u64]`). The binding accepts
//! a Python sequence mixing plain integers, `None` (absent values) and
//! [`SparklineBar`] objects, so the historical `Sparkline().data([1, 2, 3])`
//! call keeps working while per-bar styles become available.

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use ratatui::Frame as RFrame;
use ratatui::layout::Rect as RRect;
use ratatui::widgets::Sparkline as RSparkline;

use crate::style::Style;
use crate::symbols::BarSet;
use crate::widgets::block::Block;
use crate::widgets::misc::{RenderDirection, SparklineBar};

/// A compact single-row sparkline chart.
///
/// ```python
/// from pytatui import Sparkline, Style, Color
///
/// spark = (Sparkline()
///     .data([10, 20, 15, 35, 25, 40, 30])
///     .style(Style().fg(Color.green())))
/// ```
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Debug)]
pub struct Sparkline {
    data: Vec<SparklineBar>,
    block: Option<Block>,
    max: Option<u64>,
    style: Option<Style>,
    absent_value_style: Option<Style>,
    absent_value_symbol: Option<String>,
    bar_set: Option<BarSet>,
    direction: RenderDirection,
}

impl Sparkline {
    pub(crate) fn to_ratatui(&self) -> RSparkline<'_> {
        // ratatui 0.30: SparklineBar has From<u64>/From<Option<u64>>; our wrapper
        // stores the value (and optional style) explicitly.
        let bars: Vec<ratatui::widgets::SparklineBar> =
            self.data.iter().map(SparklineBar::to_ratatui).collect();
        let mut s = RSparkline::default().data(bars);
        if let Some(ref b) = self.block {
            s = s.block(b.to_ratatui());
        }
        if let Some(m) = self.max {
            s = s.max(m);
        }
        if let Some(ref st) = self.style {
            s = s.style(st.inner);
        }
        if let Some(ref st) = self.absent_value_style {
            s = s.absent_value_style(st.inner);
        }
        if let Some(ref symbol) = self.absent_value_symbol {
            s = s.absent_value_symbol(symbol.clone());
        }
        if let Some(ref set) = self.bar_set {
            s = s.bar_set(set.to_ratatui());
        }
        s = s.direction(self.direction.to_ratatui());
        s
    }
}

impl Sparkline {
    pub(crate) fn render_raw(&self, frame: &mut RFrame<'_>, area: RRect) -> PyResult<()> {
        frame.render_widget(self.to_ratatui(), area);
        Ok(())
    }
}

/// Parse the flexible data sequence accepted by [`Sparkline.data`].
///
/// Each item may be:
/// - `int` — a bar with that value;
/// - `None` — an absent bar;
/// - [`SparklineBar`] — value + optional per-bar style.
fn parse_data(data: &Bound<'_, PyAny>) -> PyResult<Vec<SparklineBar>> {
    let mut bars = Vec::new();
    for item in data.try_iter()? {
        let item = item?;
        if let Ok(bar) = item.extract::<PyRef<SparklineBar>>() {
            bars.push((*bar).clone());
            continue;
        }
        if item.is_none() {
            bars.push(SparklineBar::empty());
            continue;
        }
        match item.extract::<u64>() {
            Ok(value) => bars.push(SparklineBar::from_value(value)),
            Err(_) => {
                return Err(PyValueError::new_err(
                    "Sparkline.data() items must be int, None or SparklineBar",
                ));
            }
        }
    }
    Ok(bars)
}

#[pymethods]
impl Sparkline {
    #[new]
    pub fn new() -> Self {
        Self {
            data: vec![],
            block: None,
            max: None,
            style: None,
            absent_value_style: None,
            absent_value_symbol: None,
            bar_set: None,
            direction: RenderDirection::LeftToRight,
        }
    }

    /// Set the data: a sequence of `int`, `None` (absent) or `SparklineBar`.
    pub fn data(&self, data: &Bound<'_, PyAny>) -> PyResult<Sparkline> {
        let mut s = self.clone();
        s.data = parse_data(data)?;
        Ok(s)
    }
    pub fn block(&self, block: &Block) -> Sparkline {
        let mut s = self.clone();
        s.block = Some(block.clone());
        s
    }
    pub fn max(&self, m: u64) -> Sparkline {
        let mut s = self.clone();
        s.max = Some(m);
        s
    }
    pub fn style(&self, style: &Style) -> Sparkline {
        let mut s = self.clone();
        s.style = Some(style.clone());
        s
    }
    /// Style used for absent (`None`) values.
    pub fn absent_value_style(&self, style: &Style) -> Sparkline {
        let mut s = self.clone();
        s.absent_value_style = Some(style.clone());
        s
    }
    /// Symbol used for absent (`None`) values (default: `SHADE_EMPTY`).
    pub fn absent_value_symbol(&self, symbol: &str) -> Sparkline {
        let mut s = self.clone();
        s.absent_value_symbol = Some(symbol.to_string());
        s
    }
    /// Set of bar symbols used to draw the sparkline (e.g. `BAR_NINE_LEVELS`).
    pub fn bar_set(&self, bar_set: &BarSet) -> Sparkline {
        let mut s = self.clone();
        s.bar_set = Some(bar_set.clone());
        s
    }
    /// Render direction, either `RenderDirection.LeftToRight` (default) or
    /// `RenderDirection.RightToLeft`.
    pub fn direction(&self, direction: &RenderDirection) -> Sparkline {
        let mut s = self.clone();
        s.direction = *direction;
        s
    }
    fn __repr__(&self) -> String {
        format!("Sparkline(data_len={})", self.data.len())
    }
}

pub fn register_sparkline(_py: Python<'_>, m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<Sparkline>()?;
    Ok(())
}
