// src/widgets/tabs.rs
use crate::style::Style;
use crate::widgets::block::Block;
use pyo3::prelude::*;
use ratatui::Frame as RFrame;
use ratatui::layout::Rect as RRect;
use ratatui::text::{Line as RLine, Span as RSpan};
use ratatui::widgets::Tabs as RTabs;

/// A tab bar widget.
///
/// ```python
/// from pytatui import Tabs, Style, Color
///
/// tabs = (Tabs(["Overview", "Logs", "Metrics"])
///     .select(1)
///     .highlight_style(Style().fg(Color.yellow()).bold())
///     .divider(" | "))
/// ```
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Debug)]
pub struct Tabs {
    titles: Vec<RLine<'static>>,
    selected: Option<usize>,
    block: Option<Block>,
    style: Option<Style>,
    highlight_style: Option<Style>,
    divider: RSpan<'static>,
    padding_left: RLine<'static>,
    padding_right: RLine<'static>,
}

impl Tabs {
    pub(crate) fn to_ratatui(&self) -> RTabs<'_> {
        let mut tabs = RTabs::new(self.titles.clone())
            .select(self.selected)
            .divider(self.divider.clone())
            .padding(self.padding_left.clone(), self.padding_right.clone());
        if let Some(ref b) = self.block {
            tabs = tabs.block(b.to_ratatui());
        }
        if let Some(ref s) = self.style {
            tabs = tabs.style(s.inner);
        }
        if let Some(ref s) = self.highlight_style {
            tabs = tabs.highlight_style(s.inner);
        }
        tabs
    }
}

impl Tabs {
    pub(crate) fn render_raw(&self, frame: &mut RFrame<'_>, area: RRect) -> PyResult<()> {
        frame.render_widget(self.to_ratatui(), area);
        Ok(())
    }
}

#[pymethods]
impl Tabs {
    #[new]
    pub fn new(titles: &Bound<'_, PyAny>) -> PyResult<Self> {
        let titles = super::lines_from_py(titles)?;
        Ok(Self {
            selected: if titles.is_empty() { None } else { Some(0) },
            titles,
            block: None,
            style: None,
            highlight_style: None,
            divider: RSpan::raw("│"),
            padding_left: " ".into(),
            padding_right: " ".into(),
        })
    }
    #[pyo3(signature = (index))]
    pub fn select(&self, index: Option<usize>) -> Tabs {
        let mut t = self.clone();
        t.selected = index;
        t
    }
    /// Replace the tab titles.
    pub fn titles(&self, titles: &Bound<'_, PyAny>) -> PyResult<Tabs> {
        let mut t = self.clone();
        t.titles = super::lines_from_py(titles)?;
        t.selected = if t.titles.is_empty() {
            None
        } else {
            Some(t.selected.unwrap_or(0).min(t.titles.len() - 1))
        };
        Ok(t)
    }
    pub fn block(&self, block: &Block) -> Tabs {
        let mut t = self.clone();
        t.block = Some(block.clone());
        t
    }
    pub fn style(&self, style: &Style) -> Tabs {
        let mut t = self.clone();
        t.style = Some(style.clone());
        t
    }
    pub fn highlight_style(&self, style: &Style) -> Tabs {
        let mut t = self.clone();
        t.highlight_style = Some(style.clone());
        t
    }
    pub fn divider(&self, d: &Bound<'_, PyAny>) -> PyResult<Tabs> {
        let mut t = self.clone();
        t.divider = super::span_from_py(d)?;
        Ok(t)
    }
    pub fn padding(&self, left: &Bound<'_, PyAny>, right: &Bound<'_, PyAny>) -> PyResult<Tabs> {
        let mut t = self.clone();
        t.padding_left = super::line_from_py(left)?;
        t.padding_right = super::line_from_py(right)?;
        Ok(t)
    }
    /// Set the padding drawn on the left of each tab.
    pub fn padding_left(&self, left: &Bound<'_, PyAny>) -> PyResult<Tabs> {
        let mut t = self.clone();
        t.padding_left = super::line_from_py(left)?;
        Ok(t)
    }
    /// Set the padding drawn on the right of each tab.
    pub fn padding_right(&self, right: &Bound<'_, PyAny>) -> PyResult<Tabs> {
        let mut t = self.clone();
        t.padding_right = super::line_from_py(right)?;
        Ok(t)
    }
    fn __repr__(&self) -> String {
        format!(
            "Tabs(tabs={}, selected={})",
            self.titles.len(),
            self.selected
                .map_or_else(|| "None".to_owned(), |index| index.to_string())
        )
    }
}

pub fn register_tabs(_py: Python<'_>, m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<Tabs>()?;
    Ok(())
}
