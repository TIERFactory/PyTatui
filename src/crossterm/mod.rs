//! Crossterm bindings: the event model plus terminal/cursor/style commands.
//!
//! PyTatui standardizes on crossterm as its only backend (Windows, Linux, macOS).

use pyo3::prelude::*;

pub mod commands;
pub mod event;

pub fn register_crossterm(py: Python<'_>, m: &Bound<'_, PyModule>) -> PyResult<()> {
    event::register_events(py, m)?;
    commands::register_commands(py, m)?;
    Ok(())
}
