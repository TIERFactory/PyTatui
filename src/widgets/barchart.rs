// src/widgets/barchart.rs
//! Python bindings for `BarChart`, `Bar`, and `BarGroup`.
//!
//! ratatui 0.30 breaking changes:
//! - `Bar::label()` and `BarGroup::label()` now accept `Into<Line<'a>>` instead
//!   of `Into<Cow<'a, str>>`.  Callers that passed `"foo".into()` now just pass `"foo"`.
//!   Our code creates `Line::from(string)` explicitly — that still compiles.
//! - `Bar::text_value()` now accepts `Into<Cow<'static, str>>` — unchanged for us.
//! - `Bar` now implements `Styled`.
//! - New constructors: `Bar::new(label, value)`, `BarGroup::new(label, bars)`,
//!   `BarChart::grouped(groups)`, `BarChart::vertical(groups)`, etc.

use pyo3::prelude::*;
use ratatui::Frame as RFrame;
use ratatui::layout::Direction as RDirection;
use ratatui::layout::Rect as RRect;
use ratatui::text::Line as RLine;
use ratatui::widgets::{Bar as RBar, BarChart as RBarChart, BarGroup as RBarGroup};

use crate::layout::Direction;
use crate::style::Style;
use crate::symbols::BarSet;
use crate::widgets::block::Block;

// ─── Bar ─────────────────────────────────────────────────────────────────────

/// A single bar in a bar chart.
///
/// ```python
/// from pytatui import Bar
///
/// bar = Bar(10, "January")
/// ```
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Debug)]
pub struct Bar {
    label: Option<String>,
    value: u64,
    style: Option<Style>,
    value_style: Option<Style>,
    text_value: Option<String>,
}

impl Bar {
    pub(crate) fn to_ratatui(&self) -> RBar<'static> {
        let mut b = RBar::default().value(self.value);
        if let Some(ref l) = self.label {
            // ratatui 0.30: label() accepts Into<Line<'a>>.
            // RLine implements Into<Line> so this is fine.
            b = b.label(RLine::from(l.clone()));
        }
        if let Some(ref s) = self.style {
            b = b.style(s.inner);
        }
        if let Some(ref s) = self.value_style {
            b = b.value_style(s.inner);
        }
        if let Some(ref tv) = self.text_value {
            // text_value() still accepts Into<Cow<'static, str>>.
            b = b.text_value(tv.clone());
        }
        b
    }
}

#[pymethods]
impl Bar {
    #[new]
    #[pyo3(signature = (value, label=None))]
    pub fn new(value: u64, label: Option<String>) -> Self {
        Self {
            label,
            value,
            style: None,
            value_style: None,
            text_value: None,
        }
    }

    /// Create a bar with a label (upstream `Bar::with_label`).
    #[staticmethod]
    pub fn with_label(label: &str, value: u64) -> Self {
        Self {
            label: Some(label.to_string()),
            value,
            style: None,
            value_style: None,
            text_value: None,
        }
    }

    /// Set the value displayed inside the bar.
    pub fn value(&self, value: u64) -> Bar {
        let mut b = self.clone();
        b.value = value;
        b
    }
    /// Set the label drawn under (or inside) the bar.
    pub fn label(&self, label: &str) -> Bar {
        let mut b = self.clone();
        b.label = Some(label.to_string());
        b
    }
    pub fn style(&self, style: &Style) -> Bar {
        let mut b = self.clone();
        b.style = Some(style.clone());
        b
    }
    pub fn value_style(&self, style: &Style) -> Bar {
        let mut b = self.clone();
        b.value_style = Some(style.clone());
        b
    }
    pub fn text_value(&self, tv: &str) -> Bar {
        let mut b = self.clone();
        b.text_value = Some(tv.to_string());
        b
    }
    fn __repr__(&self) -> String {
        format!("Bar(value={})", self.value)
    }
}

// ─── BarGroup ─────────────────────────────────────────────────────────────────

/// A labelled group of bars.
///
/// ```python
/// from pytatui import BarGroup, Bar
///
/// group = BarGroup([Bar(10, "Jan"), Bar(15, "Feb")], "Q1")
/// ```
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Debug)]
pub struct BarGroup {
    label: Option<String>,
    bars: Vec<Bar>,
}

impl BarGroup {
    pub(crate) fn to_ratatui(&self) -> RBarGroup<'static> {
        let bars: Vec<RBar<'static>> = self.bars.iter().map(|b| b.to_ratatui()).collect();
        let mut g = RBarGroup::default().bars(&bars);
        if let Some(ref l) = self.label {
            g = g.label(RLine::from(l.clone()));
        }
        g
    }
}

#[pymethods]
impl BarGroup {
    #[new]
    #[pyo3(signature = (bars, label=None))]
    pub fn new(bars: Vec<PyRef<Bar>>, label: Option<String>) -> Self {
        Self {
            label,
            bars: bars.iter().map(|b| (**b).clone()).collect(),
        }
    }

    /// Create a labelled group (upstream `BarGroup::with_label`).
    #[staticmethod]
    pub fn with_label(label: &str, bars: Vec<PyRef<Bar>>) -> Self {
        Self {
            label: Some(label.to_string()),
            bars: bars.iter().map(|b| (**b).clone()).collect(),
        }
    }

    /// Set the group label.
    pub fn label(&self, label: &str) -> BarGroup {
        let mut g = self.clone();
        g.label = Some(label.to_string());
        g
    }

    /// Replace the bars of the group.
    pub fn bars(&self, bars: Vec<PyRef<Bar>>) -> BarGroup {
        let mut g = self.clone();
        g.bars = bars.iter().map(|b| (**b).clone()).collect();
        g
    }

    /// Highest bar value in this group (`None` for an empty group).
    pub fn max(&self) -> Option<u64> {
        self.bars.iter().map(|b| b.value).max()
    }

    fn __repr__(&self) -> String {
        format!("BarGroup(bars={})", self.bars.len())
    }
}

// ─── BarChart ─────────────────────────────────────────────────────────────────

/// A vertical or horizontal bar chart.
///
/// ```python
/// from pytatui import BarChart, BarGroup, Bar
///
/// chart = (BarChart()
///     .data(BarGroup([Bar(10, "Jan"), Bar(15, "Feb"), Bar(12, "Mar")]))
///     .bar_width(5)
///     .max(20))
/// ```
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Debug)]
pub struct BarChart {
    data: Vec<BarGroup>,
    block: Option<Block>,
    bar_width: u16,
    bar_gap: u16,
    group_gap: u16,
    bar_set: Option<BarSet>,
    max: Option<u64>,
    style: Option<Style>,
    bar_style: Option<Style>,
    value_style: Option<Style>,
    label_style: Option<Style>,
    direction: Direction,
}

impl BarChart {
    pub(crate) fn to_ratatui(&self) -> RBarChart<'_> {
        let dir = match self.direction {
            Direction::Vertical => RDirection::Vertical,
            _ => RDirection::Horizontal,
        };
        let groups: Vec<RBarGroup<'static>> = self.data.iter().map(|g| g.to_ratatui()).collect();
        let mut chart = RBarChart::default()
            .bar_width(self.bar_width)
            .bar_gap(self.bar_gap)
            .group_gap(self.group_gap)
            .direction(dir);

        for g in groups {
            chart = chart.data(g);
        }

        if let Some(m) = self.max {
            chart = chart.max(m);
        }
        if let Some(ref set) = self.bar_set {
            chart = chart.bar_set(set.to_ratatui());
        }
        if let Some(ref b) = self.block {
            chart = chart.block(b.to_ratatui());
        }
        if let Some(ref s) = self.style {
            chart = chart.style(s.inner);
        }
        if let Some(ref s) = self.bar_style {
            chart = chart.bar_style(s.inner);
        }
        if let Some(ref s) = self.value_style {
            chart = chart.value_style(s.inner);
        }
        if let Some(ref s) = self.label_style {
            chart = chart.label_style(s.inner);
        }
        chart
    }
}

impl BarChart {
    /// Build a one-group chart; empty bar lists produce an empty chart.
    pub(crate) fn single_group(bars: Vec<PyRef<Bar>>, direction: Direction) -> Self {
        let mut c = Self::new();
        c.direction = direction;
        if !bars.is_empty() {
            c.data.push(BarGroup {
                label: None,
                bars: bars.iter().map(|b| (**b).clone()).collect(),
            });
        }
        c
    }

    pub(crate) fn render_raw(&self, frame: &mut RFrame<'_>, area: RRect) -> PyResult<()> {
        frame.render_widget(self.to_ratatui(), area);
        Ok(())
    }
}

#[pymethods]
impl BarChart {
    #[new]
    pub fn new() -> Self {
        Self {
            data: vec![],
            block: None,
            bar_width: 3,
            bar_gap: 1,
            group_gap: 3,
            bar_set: None,
            max: None,
            style: None,
            bar_style: None,
            value_style: None,
            label_style: None,
            direction: Direction::Vertical,
        }
    }

    /// One group of bars rendered vertically (upstream `BarChart::vertical`).
    #[staticmethod]
    pub fn vertical(bars: Vec<PyRef<Bar>>) -> Self {
        Self::single_group(bars, Direction::Vertical)
    }

    /// One group of bars rendered horizontally (upstream `BarChart::horizontal`).
    #[staticmethod]
    pub fn horizontal(bars: Vec<PyRef<Bar>>) -> Self {
        Self::single_group(bars, Direction::Horizontal)
    }

    /// A chart made of pre-built `BarGroup`s (upstream `BarChart::grouped`).
    #[staticmethod]
    pub fn grouped(groups: Vec<PyRef<BarGroup>>) -> Self {
        let mut c = Self::new();
        c.data = groups
            .iter()
            .map(|g| (**g).clone())
            .filter(|g| !g.bars.is_empty())
            .collect();
        c
    }

    pub fn data(&self, group: &BarGroup) -> BarChart {
        let mut c = self.clone();
        if !group.bars.is_empty() {
            c.data.push(group.clone());
        }
        c
    }
    pub fn direction(&self, direction: &Direction) -> BarChart {
        let mut c = self.clone();
        c.direction = direction.clone();
        c
    }
    /// Set of bar symbols used to draw the bars (e.g. `BAR_THREE_LEVELS`).
    pub fn bar_set(&self, bar_set: &BarSet) -> BarChart {
        let mut c = self.clone();
        c.bar_set = Some(bar_set.clone());
        c
    }
    pub fn block(&self, block: &Block) -> BarChart {
        let mut c = self.clone();
        c.block = Some(block.clone());
        c
    }
    pub fn bar_width(&self, w: u16) -> BarChart {
        let mut c = self.clone();
        c.bar_width = w;
        c
    }
    pub fn bar_gap(&self, g: u16) -> BarChart {
        let mut c = self.clone();
        c.bar_gap = g;
        c
    }
    pub fn group_gap(&self, g: u16) -> BarChart {
        let mut c = self.clone();
        c.group_gap = g;
        c
    }
    pub fn max(&self, m: u64) -> BarChart {
        let mut c = self.clone();
        c.max = Some(m);
        c
    }
    pub fn style(&self, s: &Style) -> BarChart {
        let mut c = self.clone();
        c.style = Some(s.clone());
        c
    }
    pub fn bar_style(&self, s: &Style) -> BarChart {
        let mut c = self.clone();
        c.bar_style = Some(s.clone());
        c
    }
    pub fn value_style(&self, s: &Style) -> BarChart {
        let mut c = self.clone();
        c.value_style = Some(s.clone());
        c
    }
    pub fn label_style(&self, s: &Style) -> BarChart {
        let mut c = self.clone();
        c.label_style = Some(s.clone());
        c
    }
    fn __repr__(&self) -> String {
        format!("BarChart(groups={})", self.data.len())
    }
}

pub fn register_barchart(_py: Python<'_>, m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<Bar>()?;
    m.add_class::<BarGroup>()?;
    m.add_class::<BarChart>()?;
    Ok(())
}
