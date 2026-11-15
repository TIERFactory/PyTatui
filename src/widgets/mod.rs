//! Python bindings for ratatui's built-in widgets.

use pyo3::exceptions::{PyTypeError, PyValueError};
use pyo3::prelude::*;
use ratatui::text::{Line as RLine, Span as RSpan, Text as RText};

use crate::text::{Line, Span, Text};

fn line_from_py(value: &Bound<'_, PyAny>) -> PyResult<RLine<'static>> {
    if let Ok(line) = value.extract::<Line>() {
        return Ok(line.to_ratatui());
    }
    if let Ok(span) = value.extract::<Span>() {
        return Ok(RLine::from(span.to_ratatui()));
    }
    if let Ok(text) = value.extract::<Text>() {
        let text = text.to_ratatui();
        let mut lines = text.lines.into_iter();
        let mut line = lines.next().unwrap_or_default();
        if lines.next().is_some() {
            return Err(PyValueError::new_err("expected a single-line Text"));
        }
        line.style = text.style.patch(line.style);
        line.alignment = line.alignment.or(text.alignment);
        return Ok(line);
    }
    if let Ok(text) = value.extract::<String>() {
        return Ok(RLine::from(text));
    }
    Err(PyTypeError::new_err(
        "expected a str, Span, Line, or single-line Text",
    ))
}

fn span_from_py(value: &Bound<'_, PyAny>) -> PyResult<RSpan<'static>> {
    if let Ok(span) = value.extract::<Span>() {
        return Ok(span.to_ratatui());
    }
    if let Ok(text) = value.extract::<String>() {
        return Ok(RSpan::raw(text));
    }
    let line = line_from_py(value)?;
    let mut spans = line.spans.into_iter();
    let mut span = spans.next().unwrap_or_default();
    if spans.next().is_some() {
        return Err(PyValueError::new_err(
            "expected a Line or Text with at most one Span",
        ));
    }
    span.style = line.style.patch(span.style);
    Ok(span)
}

fn text_from_py(value: &Bound<'_, PyAny>) -> PyResult<RText<'static>> {
    if let Ok(text) = value.extract::<Text>() {
        return Ok(text.to_ratatui());
    }
    if let Ok(text) = value.extract::<String>() {
        return Ok(RText::from(text));
    }
    Ok(RText::from(line_from_py(value)?))
}

fn lines_from_py(value: &Bound<'_, PyAny>) -> PyResult<Vec<RLine<'static>>> {
    value.try_iter()?.map(|item| line_from_py(&item?)).collect()
}

mod barchart;
mod block;
mod block_extra;
mod clear;
mod gauge;
mod list;
mod mascot;
mod misc;
mod paragraph;
mod scrollbar;
mod sparkline;
mod table;
mod tabs;

pub use barchart::BarChart;
pub use block::Block;
pub use clear::Clear;
pub use gauge::{Gauge, LineGauge};
pub use list::{List, ListState};
pub use mascot::RatatuiMascot;
pub use misc::{Fill, RatatuiLogo};
pub use paragraph::Paragraph;
pub use scrollbar::{Scrollbar, ScrollbarState};
pub use sparkline::Sparkline;
pub use table::{Table, TableState};
pub use tabs::Tabs;

pub fn register_widgets(py: Python<'_>, m: &Bound<'_, PyModule>) -> PyResult<()> {
    block::register_block(py, m)?;
    paragraph::register_paragraph(py, m)?;
    list::register_list(py, m)?;
    table::register_table(py, m)?;
    gauge::register_gauge(py, m)?;
    barchart::register_barchart(py, m)?;
    sparkline::register_sparkline(py, m)?;
    clear::register_clear(py, m)?;
    scrollbar::register_scrollbar(py, m)?;
    tabs::register_tabs(py, m)?;
    mascot::register_mascot(py, m)?;
    block_extra::register_block_extra(py, m)?;
    misc::register_misc(py, m)?;
    Ok(())
}
