//! pytatui — Python bindings for Ratatui (crossterm backend).
//!
//! The module layout mirrors the public API: style, text, layout, buffer,
//! widgets, calendar, canvas, chart, symbols, palette, crossterm events and
//! commands, backend types, prompts, and the terminal driver.

use pyo3::prelude::*;

mod backend;
mod buffer;
mod calendar;
mod canvas;
mod chart;
mod crossterm;
mod errors;
mod layout;
mod palette;
mod prompts;
mod style;
mod symbols;
mod terminal;
mod text;
mod widgets;

#[pymodule]
fn _pytatui(py: Python<'_>, m: &Bound<'_, PyModule>) -> PyResult<()> {
    errors::register_errors(py, m)?;
    style::register_style(py, m)?;
    text::register_text(py, m)?;
    layout::register_layout(py, m)?;
    buffer::register_buffer(py, m)?;
    widgets::register_widgets(py, m)?;
    calendar::register_calendar(py, m)?;
    canvas::register_canvas(py, m)?;
    chart::register_chart(py, m)?;
    symbols::register_symbols(py, m)?;
    palette::register_palette(py, m)?;
    crossterm::register_crossterm(py, m)?;
    backend::register_backend(py, m)?;
    prompts::register_prompts(py, m)?;
    terminal::register_terminal(py, m)?;

    m.add("__version__", env!("CARGO_PKG_VERSION"))?;
    m.add("__ratatui_version__", "0.30.2")?;

    Ok(())
}
