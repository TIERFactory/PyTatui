//! Crossterm command bindings: cursor, terminal, ANSI style, clipboard and TTY.
//!
//! Every command class mirrors a crossterm [`Command`] and exposes
//! `.execute()` (write to stdout, then flush) and `.queue()` (write to stdout
//! without explicitly flushing). Stdout may also flush on its own. Use the
//! module-level `queue` / `execute` helpers for Python writers, or
//! `command_ansi` to get the ANSI representation.
//!
//! # Naming
//!
//! * crossterm's `style::Color` is exposed as `AnsiColor`, `style::Attribute`
//!   as `TextAttribute`, `style::Colors` as `AnsiColors` and
//!   `style::ContentStyle` as `AnsiContentStyle`, because ratatui's `Color`,
//!   `Modifier` and `Style` keep their existing names.
//! * `crossterm::terminal::Clear` is exposed as `ClearTerminal`, because
//!   `pytatui.Clear` is already the ratatui `Clear` widget.
//! * `crossterm::terminal::ClearType` is exposed as `ClearType`, with the
//!   alias `TerminalClearType` also registered: ratatui's `backend::ClearType`
//!   is a different enum with different variants.
//!
//! # Clipboard
//!
//! crossterm's `osc52` feature is not enabled for this crate, so the clipboard
//! classes emit the OSC 52 sequence themselves. The bytes written are identical
//! to `crossterm::clipboard::CopyToClipboard` (standard Base64, `ESC ] 52 ;
//! <Pc> ; <payload> ESC \`), so this is a drop-in replacement for it and needs
//! no extra dependency.

// PyO3's `from_py_object` opt-in generates a `clone()` for `#[pyclass]` wrappers;
// clippy 1.99+ flags that generated clone for wrappers that also derive `Copy`.
#![allow(clippy::clone_on_copy)]
#![allow(non_snake_case)]

use std::fmt;
use std::io::{self, Write};

use pyo3::exceptions::{PyTypeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyBytes, PyTuple};

use crossterm::{Command, cursor as ccursor, style as cstyle, terminal as cterminal};

use crate::errors::io_err_to_py;

// ─── Command helpers ─────────────────────────────────────────────────────────

/// Write `command` to stdout and flush it.
fn execute_cmd(command: impl Command) -> PyResult<()> {
    crossterm::execute!(io::stdout(), command).map_err(io_err_to_py)?;
    Ok(())
}

/// Write `command` to stdout without flushing.
fn queue_cmd(command: impl Command) -> PyResult<()> {
    crossterm::queue!(io::stdout(), command).map_err(io_err_to_py)?;
    Ok(())
}

/// Encode `data` as standard Base64 with `=` padding.
fn base64_encode(data: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let b0 = u32::from(chunk[0]);
        let b1 = chunk.get(1).copied().map_or(0, u32::from);
        let b2 = chunk.get(2).copied().map_or(0, u32::from);
        let bits = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((bits >> 18) & 0x3f) as usize] as char);
        out.push(TABLE[((bits >> 12) & 0x3f) as usize] as char);
        out.push(if chunk.len() > 1 {
            TABLE[((bits >> 6) & 0x3f) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            TABLE[(bits & 0x3f) as usize] as char
        } else {
            '='
        });
    }
    out
}

// ─── Command boilerplate macros ──────────────────────────────────────────────

/// Define a command class that carries no argument.
macro_rules! unit_command {
    ($name:ident, $doc:literal, $command:path) => {
        #[doc = $doc]
        #[pyclass(module = "pytatui", from_py_object)]
        #[derive(Clone, Debug)]
        pub struct $name;

        impl $name {
            fn command(&self) -> impl Command {
                $command
            }
        }

        #[allow(clippy::new_without_default)]
        #[pymethods]
        impl $name {
            /// Create the command.
            #[new]
            pub fn new() -> Self {
                Self
            }

            /// Execute the command on stdout and flush.
            pub fn execute(&self) -> PyResult<()> {
                execute_cmd(self.command())
            }

            /// Queue the command on stdout without flushing.
            pub fn queue(&self) -> PyResult<()> {
                queue_cmd(self.command())
            }

            fn __repr__(&self) -> String {
                concat!(stringify!($name), "()").to_string()
            }
        }
    };
}

/// Define a command class that carries a single `u16` count/cell argument.
macro_rules! count_command {
    ($name:ident, $doc:literal, $command:path) => {
        #[doc = $doc]
        #[pyclass(module = "pytatui", from_py_object)]
        #[derive(Clone, Debug)]
        pub struct $name {
            #[pyo3(get)]
            count: u16,
        }

        impl $name {
            fn command(&self) -> impl Command {
                $command(self.count)
            }
        }

        #[pymethods]
        impl $name {
            /// Create the command with the given count (crossterm counts are 1-based).
            #[new]
            pub fn new(count: u16) -> Self {
                Self { count }
            }

            /// Execute the command on stdout and flush.
            pub fn execute(&self) -> PyResult<()> {
                execute_cmd(self.command())
            }

            /// Queue the command on stdout without flushing.
            pub fn queue(&self) -> PyResult<()> {
                queue_cmd(self.command())
            }

            fn __repr__(&self) -> String {
                format!("{}(count={})", stringify!($name), self.count)
            }
        }
    };
}

// ─── Cursor commands ─────────────────────────────────────────────────────────

/// Move the cursor to `(x, y)`; `(0, 0)` is the top-left cell.
///
/// ```python
/// from pytatui import MoveTo
/// MoveTo(5, 2).execute()
/// ```
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Debug)]
pub struct MoveTo {
    #[pyo3(get)]
    x: u16,
    #[pyo3(get)]
    y: u16,
}

impl MoveTo {
    fn command(&self) -> impl Command {
        ccursor::MoveTo(self.x, self.y)
    }
}

#[pymethods]
impl MoveTo {
    /// Create a `MoveTo(x, y)` command.
    #[new]
    pub fn new(x: u16, y: u16) -> Self {
        Self { x, y }
    }

    /// Execute the command on stdout and flush.
    pub fn execute(&self) -> PyResult<()> {
        execute_cmd(self.command())
    }

    /// Queue the command on stdout without flushing.
    pub fn queue(&self) -> PyResult<()> {
        queue_cmd(self.command())
    }

    fn __repr__(&self) -> String {
        format!("MoveTo(x={}, y={})", self.x, self.y)
    }
}

/// Move the cursor to the given column on the current row (0-based).
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Debug)]
pub struct MoveToColumn {
    #[pyo3(get)]
    column: u16,
}

impl MoveToColumn {
    fn command(&self) -> impl Command {
        ccursor::MoveToColumn(self.column)
    }
}

#[pymethods]
impl MoveToColumn {
    /// Create a `MoveToColumn` command.
    #[new]
    pub fn new(column: u16) -> Self {
        Self { column }
    }

    /// Execute the command on stdout and flush.
    pub fn execute(&self) -> PyResult<()> {
        execute_cmd(self.command())
    }

    /// Queue the command on stdout without flushing.
    pub fn queue(&self) -> PyResult<()> {
        queue_cmd(self.command())
    }

    fn __repr__(&self) -> String {
        format!("MoveToColumn(column={})", self.column)
    }
}

/// Move the cursor to the given row on the current column (0-based).
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Debug)]
pub struct MoveToRow {
    #[pyo3(get)]
    row: u16,
}

impl MoveToRow {
    fn command(&self) -> impl Command {
        ccursor::MoveToRow(self.row)
    }
}

#[pymethods]
impl MoveToRow {
    /// Create a `MoveToRow` command.
    #[new]
    pub fn new(row: u16) -> Self {
        Self { row }
    }

    /// Execute the command on stdout and flush.
    pub fn execute(&self) -> PyResult<()> {
        execute_cmd(self.command())
    }

    /// Queue the command on stdout without flushing.
    pub fn queue(&self) -> PyResult<()> {
        queue_cmd(self.command())
    }

    fn __repr__(&self) -> String {
        format!("MoveToRow(row={})", self.row)
    }
}

count_command!(
    MoveUp,
    "Move the cursor up by `count` cells (1-based).",
    ccursor::MoveUp
);
count_command!(
    MoveDown,
    "Move the cursor down by `count` cells (1-based).",
    ccursor::MoveDown
);
count_command!(
    MoveLeft,
    "Move the cursor left by `count` cells (1-based).",
    ccursor::MoveLeft
);
count_command!(
    MoveRight,
    "Move the cursor right by `count` cells (1-based).",
    ccursor::MoveRight
);
count_command!(
    MoveToNextLine,
    "Move the cursor `count` lines down and to the first column (1-based).",
    ccursor::MoveToNextLine
);
count_command!(
    MoveToPreviousLine,
    "Move the cursor `count` lines up and to the first column (1-based).",
    ccursor::MoveToPreviousLine
);

unit_command!(
    SavePosition,
    "Save the current cursor position.",
    ccursor::SavePosition
);
unit_command!(
    RestorePosition,
    "Restore the cursor position saved with `SavePosition`.",
    ccursor::RestorePosition
);
unit_command!(Hide, "Hide the cursor.", ccursor::Hide);
unit_command!(Show, "Show the cursor.", ccursor::Show);
unit_command!(
    EnableBlinking,
    "Enable cursor blinking.",
    ccursor::EnableBlinking
);
unit_command!(
    DisableBlinking,
    "Disable cursor blinking.",
    ccursor::DisableBlinking
);

/// The shape of the terminal cursor (crossterm `SetCursorStyle`).
///
/// ```python
/// from pytatui import SetCursorStyle
/// SetCursorStyle.BlinkingBar.execute()
/// ```
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Copy, Debug)]
pub struct SetCursorStyle {
    inner: ccursor::SetCursorStyle,
}

impl SetCursorStyle {
    fn command(&self) -> impl Command {
        self.inner
    }
}

#[allow(clippy::new_without_default)]
#[pymethods]
impl SetCursorStyle {
    /// Create the default (user configured) cursor shape command.
    #[new]
    pub fn new() -> Self {
        Self {
            inner: ccursor::SetCursorStyle::DefaultUserShape,
        }
    }

    /// The cursor shape configured by the user.
    #[classattr]
    pub fn DefaultUserShape() -> Self {
        Self {
            inner: ccursor::SetCursorStyle::DefaultUserShape,
        }
    }

    /// A blinking block cursor shape.
    #[classattr]
    pub fn BlinkingBlock() -> Self {
        Self {
            inner: ccursor::SetCursorStyle::BlinkingBlock,
        }
    }

    /// A steady block cursor shape.
    #[classattr]
    pub fn SteadyBlock() -> Self {
        Self {
            inner: ccursor::SetCursorStyle::SteadyBlock,
        }
    }

    /// A blinking underscore cursor shape.
    #[classattr]
    pub fn BlinkingUnderScore() -> Self {
        Self {
            inner: ccursor::SetCursorStyle::BlinkingUnderScore,
        }
    }

    /// A steady underscore cursor shape.
    #[classattr]
    pub fn SteadyUnderScore() -> Self {
        Self {
            inner: ccursor::SetCursorStyle::SteadyUnderScore,
        }
    }

    /// A blinking bar cursor shape.
    #[classattr]
    pub fn BlinkingBar() -> Self {
        Self {
            inner: ccursor::SetCursorStyle::BlinkingBar,
        }
    }

    /// A steady bar cursor shape.
    #[classattr]
    pub fn SteadyBar() -> Self {
        Self {
            inner: ccursor::SetCursorStyle::SteadyBar,
        }
    }

    /// Execute the command on stdout and flush.
    pub fn execute(&self) -> PyResult<()> {
        execute_cmd(self.command())
    }

    /// Queue the command on stdout without flushing.
    pub fn queue(&self) -> PyResult<()> {
        queue_cmd(self.command())
    }

    fn __repr__(&self) -> String {
        format!("SetCursorStyle({:?})", self.inner)
    }
}

/// Query the cursor position as a `(column, row)` tuple.
#[pyfunction]
pub fn cursor_position() -> PyResult<(u16, u16)> {
    ccursor::position().map_err(io_err_to_py)
}

// ─── Terminal commands ───────────────────────────────────────────────────────

/// The part of the terminal buffer that `ClearTerminal` erases.
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Copy, Debug)]
pub struct ClearType {
    inner: cterminal::ClearType,
}

#[pymethods]
impl ClearType {
    /// All cells.
    #[classattr]
    pub fn All() -> Self {
        Self {
            inner: cterminal::ClearType::All,
        }
    }

    /// All cells plus the scrollback history.
    #[classattr]
    pub fn Purge() -> Self {
        Self {
            inner: cterminal::ClearType::Purge,
        }
    }

    /// All cells from the cursor position downwards.
    #[classattr]
    pub fn FromCursorDown() -> Self {
        Self {
            inner: cterminal::ClearType::FromCursorDown,
        }
    }

    /// All cells from the cursor position upwards.
    #[classattr]
    pub fn FromCursorUp() -> Self {
        Self {
            inner: cterminal::ClearType::FromCursorUp,
        }
    }

    /// All cells on the cursor row.
    #[classattr]
    pub fn CurrentLine() -> Self {
        Self {
            inner: cterminal::ClearType::CurrentLine,
        }
    }

    /// All cells from the cursor position to the end of the line.
    #[classattr]
    pub fn UntilNewLine() -> Self {
        Self {
            inner: cterminal::ClearType::UntilNewLine,
        }
    }

    fn __repr__(&self) -> String {
        format!("ClearType({:?})", self.inner)
    }
}

/// Clear part of the terminal.
///
/// Named `ClearTerminal` because `pytatui.Clear` is the ratatui clear widget.
///
/// ```python
/// from pytatui import ClearTerminal, ClearType
/// ClearTerminal(ClearType.All).execute()
/// ```
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Copy, Debug)]
pub struct ClearTerminal {
    inner: cterminal::ClearType,
}

impl ClearTerminal {
    fn command(&self) -> impl Command {
        cterminal::Clear(self.inner)
    }
}

#[pymethods]
impl ClearTerminal {
    /// Create a clear command for the given `ClearType`.
    #[new]
    pub fn new(clear_type: &ClearType) -> Self {
        Self {
            inner: clear_type.inner,
        }
    }

    /// The part of the terminal this command clears.
    #[getter]
    pub fn clear_type(&self) -> ClearType {
        ClearType { inner: self.inner }
    }

    /// Execute the command on stdout and flush.
    pub fn execute(&self) -> PyResult<()> {
        execute_cmd(self.command())
    }

    /// Queue the command on stdout without flushing.
    pub fn queue(&self) -> PyResult<()> {
        queue_cmd(self.command())
    }

    fn __repr__(&self) -> String {
        format!("ClearTerminal({:?})", self.inner)
    }
}

count_command!(
    ScrollUp,
    "Scroll the terminal up by `count` lines.",
    cterminal::ScrollUp
);
count_command!(
    ScrollDown,
    "Scroll the terminal down by `count` lines.",
    cterminal::ScrollDown
);

/// Set the terminal window title.
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Debug)]
pub struct SetTitle {
    title: String,
}

impl SetTitle {
    fn command(&self) -> impl Command {
        cterminal::SetTitle(self.title.clone())
    }
}

#[pymethods]
impl SetTitle {
    /// Create a `SetTitle` command.
    #[new]
    pub fn new(title: &str) -> Self {
        Self {
            title: title.to_string(),
        }
    }

    /// The title this command sets.
    #[getter]
    pub fn title(&self) -> String {
        self.title.clone()
    }

    /// Execute the command on stdout and flush.
    pub fn execute(&self) -> PyResult<()> {
        execute_cmd(self.command())
    }

    /// Queue the command on stdout without flushing.
    pub fn queue(&self) -> PyResult<()> {
        queue_cmd(self.command())
    }

    fn __repr__(&self) -> String {
        format!("SetTitle({:?})", self.title)
    }
}

/// Resize the terminal buffer to `columns` x `rows`.
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Debug)]
pub struct SetSize {
    columns: u16,
    rows: u16,
}

impl SetSize {
    fn command(&self) -> impl Command {
        cterminal::SetSize(self.columns, self.rows)
    }
}

#[pymethods]
impl SetSize {
    /// Create a `SetSize` command from a column count and a row count.
    #[new]
    pub fn new(columns: u16, rows: u16) -> Self {
        Self { columns, rows }
    }

    /// The requested column count.
    #[getter]
    pub fn columns(&self) -> u16 {
        self.columns
    }

    /// The requested row count.
    #[getter]
    pub fn rows(&self) -> u16 {
        self.rows
    }

    /// Execute the command on stdout and flush.
    pub fn execute(&self) -> PyResult<()> {
        execute_cmd(self.command())
    }

    /// Queue the command on stdout without flushing.
    pub fn queue(&self) -> PyResult<()> {
        queue_cmd(self.command())
    }

    fn __repr__(&self) -> String {
        format!("SetSize(columns={}, rows={})", self.columns, self.rows)
    }
}

unit_command!(
    EnterAlternateScreen,
    "Switch to the alternate screen buffer.",
    cterminal::EnterAlternateScreen
);
unit_command!(
    LeaveAlternateScreen,
    "Switch back to the main screen buffer.",
    cterminal::LeaveAlternateScreen
);
unit_command!(
    EnableLineWrap,
    "Enable terminal line wrapping.",
    cterminal::EnableLineWrap
);
unit_command!(
    DisableLineWrap,
    "Disable terminal line wrapping.",
    cterminal::DisableLineWrap
);
unit_command!(
    BeginSynchronizedUpdate,
    "Begin a synchronized terminal update (no tearing).",
    cterminal::BeginSynchronizedUpdate
);
unit_command!(
    EndSynchronizedUpdate,
    "End a synchronized terminal update.",
    cterminal::EndSynchronizedUpdate
);

/// Return the terminal size as a `(columns, rows)` tuple.
#[pyfunction]
pub fn terminal_size() -> PyResult<(u16, u16)> {
    cterminal::size().map_err(io_err_to_py)
}

/// Return the window size as `(columns, rows, width_px, height_px)`.
///
/// The pixel dimensions are reported as `0` when the platform does not expose
/// them (on Windows crossterm reports "not implemented" for pixel sizes; the
/// character dimensions are still returned).
#[pyfunction]
pub fn window_size() -> PyResult<(u16, u16, u16, u16)> {
    match cterminal::window_size() {
        Ok(size) => Ok((size.columns, size.rows, size.width, size.height)),
        // The Windows console API cannot report pixel dimensions.
        Err(err) if err.kind() == io::ErrorKind::Unsupported => {
            let (columns, rows) = cterminal::size().map_err(io_err_to_py)?;
            Ok((columns, rows, 0, 0))
        }
        Err(err) => Err(io_err_to_py(err)),
    }
}

/// Enable raw mode on the terminal.
#[pyfunction]
pub fn enable_raw_mode() -> PyResult<()> {
    cterminal::enable_raw_mode().map_err(io_err_to_py)
}

/// Disable raw mode on the terminal.
#[pyfunction]
pub fn disable_raw_mode() -> PyResult<()> {
    cterminal::disable_raw_mode().map_err(io_err_to_py)
}

/// Whether the terminal is currently in raw mode.
#[pyfunction]
pub fn is_raw_mode_enabled() -> PyResult<bool> {
    cterminal::is_raw_mode_enabled().map_err(io_err_to_py)
}

/// Whether the terminal supports the keyboard enhancement (kitty) protocol.
#[pyfunction]
pub fn supports_keyboard_enhancement() -> PyResult<bool> {
    cterminal::supports_keyboard_enhancement().map_err(io_err_to_py)
}

/// Flush commands previously queued with `.queue()`.
#[pyfunction]
pub fn flush() -> PyResult<()> {
    io::stdout().flush().map_err(io_err_to_py)
}

// ─── ANSI support ────────────────────────────────────────────────────────────

/// Whether the current terminal supports ANSI escape sequences.
#[cfg(windows)]
#[pyfunction]
pub fn supports_ansi() -> bool {
    crossterm::ansi_support::supports_ansi()
}

/// Whether the current terminal supports ANSI escape sequences.
///
/// Every supported non-Windows terminal supports ANSI, so this is always true.
#[cfg(not(windows))]
#[pyfunction]
pub fn supports_ansi() -> bool {
    true
}

// ─── ANSI style: colours ─────────────────────────────────────────────────────

/// A crossterm ANSI colour.
///
/// Accepts a colour name, a 0-255 palette index, an `(r, g, b)` tuple, another
/// `AnsiColor`, or `None` (the terminal default):
///
/// ```python
/// from pytatui import AnsiColor
/// AnsiColor("red")
/// AnsiColor(196)
/// AnsiColor((255, 128, 0))
/// AnsiColor.red()
/// ```
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Copy, Debug)]
pub struct AnsiColor {
    inner: cstyle::Color,
}

impl AnsiColor {
    fn from_inner(inner: cstyle::Color) -> Self {
        Self { inner }
    }
}

#[pymethods]
impl AnsiColor {
    /// Create a colour from a name, an index, an RGB tuple, or another `AnsiColor`.
    #[new]
    pub fn new(value: &Bound<'_, PyAny>) -> PyResult<Self> {
        if let Ok(existing) = value.extract::<PyRef<AnsiColor>>() {
            return Ok(Self {
                inner: existing.inner,
            });
        }
        if value.is_none() {
            return Ok(Self::from_inner(cstyle::Color::Reset));
        }
        if let Ok(index) = value.extract::<u8>() {
            return Ok(Self::from_inner(cstyle::Color::AnsiValue(index)));
        }
        if let Ok((r, g, b)) = value.extract::<(u8, u8, u8)>() {
            return Ok(Self::from_inner(cstyle::Color::Rgb { r, g, b }));
        }
        if let Ok(name) = value.extract::<String>() {
            return Self::from_name(&name);
        }
        Err(PyValueError::new_err(
            "AnsiColor expects a colour name, a 0-255 index, an (r, g, b) tuple, another AnsiColor, or None",
        ))
    }

    /// Create a colour from its name (case-insensitive, e.g. `"dark_red"`).
    #[staticmethod]
    pub fn from_name(name: &str) -> PyResult<Self> {
        color_from_name(name)
            .map(Self::from_inner)
            .ok_or_else(|| PyValueError::new_err(format!("unknown ANSI colour name: {name}")))
    }

    /// Parse a Crossterm ANSI colour payload such as `5;26` or `2;1;2;3`.
    #[staticmethod]
    pub fn parse_ansi(text: &str) -> Option<Self> {
        cstyle::Color::parse_ansi(text).map(Self::from_inner)
    }

    /// The terminal default colour.
    #[staticmethod]
    pub fn reset() -> Self {
        Self::from_inner(cstyle::Color::Reset)
    }

    /// Black.
    #[staticmethod]
    pub fn black() -> Self {
        Self::from_inner(cstyle::Color::Black)
    }

    /// Dark grey.
    #[staticmethod]
    pub fn dark_grey() -> Self {
        Self::from_inner(cstyle::Color::DarkGrey)
    }

    /// Light red.
    #[staticmethod]
    pub fn red() -> Self {
        Self::from_inner(cstyle::Color::Red)
    }

    /// Dark red.
    #[staticmethod]
    pub fn dark_red() -> Self {
        Self::from_inner(cstyle::Color::DarkRed)
    }

    /// Light green.
    #[staticmethod]
    pub fn green() -> Self {
        Self::from_inner(cstyle::Color::Green)
    }

    /// Dark green.
    #[staticmethod]
    pub fn dark_green() -> Self {
        Self::from_inner(cstyle::Color::DarkGreen)
    }

    /// Light yellow.
    #[staticmethod]
    pub fn yellow() -> Self {
        Self::from_inner(cstyle::Color::Yellow)
    }

    /// Dark yellow.
    #[staticmethod]
    pub fn dark_yellow() -> Self {
        Self::from_inner(cstyle::Color::DarkYellow)
    }

    /// Light blue.
    #[staticmethod]
    pub fn blue() -> Self {
        Self::from_inner(cstyle::Color::Blue)
    }

    /// Dark blue.
    #[staticmethod]
    pub fn dark_blue() -> Self {
        Self::from_inner(cstyle::Color::DarkBlue)
    }

    /// Light magenta.
    #[staticmethod]
    pub fn magenta() -> Self {
        Self::from_inner(cstyle::Color::Magenta)
    }

    /// Dark magenta.
    #[staticmethod]
    pub fn dark_magenta() -> Self {
        Self::from_inner(cstyle::Color::DarkMagenta)
    }

    /// Light cyan.
    #[staticmethod]
    pub fn cyan() -> Self {
        Self::from_inner(cstyle::Color::Cyan)
    }

    /// Dark cyan.
    #[staticmethod]
    pub fn dark_cyan() -> Self {
        Self::from_inner(cstyle::Color::DarkCyan)
    }

    /// White.
    #[staticmethod]
    pub fn white() -> Self {
        Self::from_inner(cstyle::Color::White)
    }

    /// Grey.
    #[staticmethod]
    pub fn grey() -> Self {
        Self::from_inner(cstyle::Color::Grey)
    }

    /// A true-colour RGB value.
    #[staticmethod]
    pub fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self::from_inner(cstyle::Color::Rgb { r, g, b })
    }

    /// A 256-colour palette entry.
    #[staticmethod]
    pub fn ansi_value(index: u8) -> Self {
        Self::from_inner(cstyle::Color::AnsiValue(index))
    }

    /// A 256-colour palette entry (alias of `ansi_value`).
    #[staticmethod]
    pub fn indexed(index: u8) -> Self {
        Self::from_inner(cstyle::Color::AnsiValue(index))
    }

    fn __repr__(&self) -> String {
        format!("AnsiColor({:?})", self.inner)
    }

    fn __eq__(&self, other: &AnsiColor) -> bool {
        self.inner == other.inner
    }
}

/// An ANSI foreground, background, or underline colour.
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Colored {
    inner: cstyle::Colored,
}

#[pymethods]
impl Colored {
    #[staticmethod]
    pub fn foreground(color: &AnsiColor) -> Self {
        Self {
            inner: cstyle::Colored::ForegroundColor(color.inner),
        }
    }

    #[staticmethod]
    pub fn background(color: &AnsiColor) -> Self {
        Self {
            inner: cstyle::Colored::BackgroundColor(color.inner),
        }
    }

    #[staticmethod]
    pub fn underline(color: &AnsiColor) -> Self {
        Self {
            inner: cstyle::Colored::UnderlineColor(color.inner),
        }
    }

    #[staticmethod]
    pub fn parse_ansi(text: &str) -> Option<Self> {
        cstyle::Colored::parse_ansi(text).map(|inner| Self { inner })
    }

    #[staticmethod]
    pub fn ansi_color_disabled() -> bool {
        cstyle::Colored::ansi_color_disabled()
    }

    #[staticmethod]
    pub fn ansi_color_disabled_memoized() -> bool {
        cstyle::Colored::ansi_color_disabled_memoized()
    }

    #[staticmethod]
    pub fn set_ansi_color_disabled(disabled: bool) {
        cstyle::Colored::set_ansi_color_disabled(disabled);
    }

    #[getter]
    pub fn kind(&self) -> &'static str {
        match self.inner {
            cstyle::Colored::ForegroundColor(_) => "foreground",
            cstyle::Colored::BackgroundColor(_) => "background",
            cstyle::Colored::UnderlineColor(_) => "underline",
        }
    }

    #[getter]
    pub fn color(&self) -> AnsiColor {
        let color = match self.inner {
            cstyle::Colored::ForegroundColor(color)
            | cstyle::Colored::BackgroundColor(color)
            | cstyle::Colored::UnderlineColor(color) => color,
        };
        AnsiColor::from_inner(color)
    }

    fn __str__(&self) -> String {
        self.inner.to_string()
    }

    fn __repr__(&self) -> String {
        format!("Colored({:?})", self.inner)
    }

    fn __eq__(&self, other: &Colored) -> bool {
        self.inner == other.inner
    }
}

/// Resolve a human readable colour name to a crossterm colour.
fn color_from_name(name: &str) -> Option<cstyle::Color> {
    let key = name.trim().to_ascii_lowercase().replace([' ', '-'], "_");
    let color = match key.as_str() {
        "reset" | "default" => cstyle::Color::Reset,
        "black" => cstyle::Color::Black,
        "dark_grey" | "dark_gray" => cstyle::Color::DarkGrey,
        "grey" | "gray" => cstyle::Color::Grey,
        "white" | "light_white" => cstyle::Color::White,
        "red" | "light_red" => cstyle::Color::Red,
        "dark_red" => cstyle::Color::DarkRed,
        "green" | "light_green" => cstyle::Color::Green,
        "dark_green" => cstyle::Color::DarkGreen,
        "yellow" | "light_yellow" => cstyle::Color::Yellow,
        "dark_yellow" => cstyle::Color::DarkYellow,
        "blue" | "light_blue" => cstyle::Color::Blue,
        "dark_blue" => cstyle::Color::DarkBlue,
        "magenta" | "light_magenta" => cstyle::Color::Magenta,
        "dark_magenta" => cstyle::Color::DarkMagenta,
        "cyan" | "light_cyan" => cstyle::Color::Cyan,
        "dark_cyan" => cstyle::Color::DarkCyan,
        _ => return None,
    };
    Some(color)
}

/// Format an optional colour for `__repr__` output.
fn describe_color(color: Option<cstyle::Color>) -> String {
    color.map_or_else(|| "None".to_string(), |color| format!("{color:?}"))
}

/// List the attributes present in `attributes` for `__repr__` output.
fn describe_attributes(attributes: cstyle::Attributes) -> String {
    let names: Vec<String> = cstyle::Attribute::iterator()
        .filter(|attribute| attributes.has(*attribute))
        .map(|attribute| format!("{attribute:?}"))
        .collect();
    if names.is_empty() {
        "[]".to_string()
    } else {
        format!("[{}]", names.join(", "))
    }
}

/// Format a crossterm `ContentStyle` for `__repr__` output.
fn describe_content_style(style: &cstyle::ContentStyle) -> String {
    format!(
        "fg={}, bg={}, underline={}, attributes={}",
        describe_color(style.foreground_color),
        describe_color(style.background_color),
        describe_color(style.underline_color),
        describe_attributes(style.attributes)
    )
}

// ─── ANSI style: attributes ──────────────────────────────────────────────────

/// A crossterm text attribute.
///
/// All crossterm 0.29 `Attribute` variants are exposed as class attributes:
///
/// ```python
/// from pytatui import TextAttribute, SetAttribute
/// SetAttribute(TextAttribute.Bold).execute()
/// ```
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Copy, Debug)]
pub struct TextAttribute {
    inner: cstyle::Attribute,
}

#[pymethods]
impl TextAttribute {
    /// Reset all attributes.
    #[classattr]
    pub fn Reset() -> Self {
        Self {
            inner: cstyle::Attribute::Reset,
        }
    }
    /// Bold / increased intensity.
    #[classattr]
    pub fn Bold() -> Self {
        Self {
            inner: cstyle::Attribute::Bold,
        }
    }
    /// Dim / decreased intensity.
    #[classattr]
    pub fn Dim() -> Self {
        Self {
            inner: cstyle::Attribute::Dim,
        }
    }
    /// Italic.
    #[classattr]
    pub fn Italic() -> Self {
        Self {
            inner: cstyle::Attribute::Italic,
        }
    }
    /// Underlined.
    #[classattr]
    pub fn Underlined() -> Self {
        Self {
            inner: cstyle::Attribute::Underlined,
        }
    }
    /// Double underlined.
    #[classattr]
    pub fn DoubleUnderlined() -> Self {
        Self {
            inner: cstyle::Attribute::DoubleUnderlined,
        }
    }
    /// Undercurled.
    #[classattr]
    pub fn Undercurled() -> Self {
        Self {
            inner: cstyle::Attribute::Undercurled,
        }
    }
    /// Underdotted.
    #[classattr]
    pub fn Underdotted() -> Self {
        Self {
            inner: cstyle::Attribute::Underdotted,
        }
    }
    /// Underdashed.
    #[classattr]
    pub fn Underdashed() -> Self {
        Self {
            inner: cstyle::Attribute::Underdashed,
        }
    }
    /// Slow blink.
    #[classattr]
    pub fn SlowBlink() -> Self {
        Self {
            inner: cstyle::Attribute::SlowBlink,
        }
    }
    /// Rapid blink.
    #[classattr]
    pub fn RapidBlink() -> Self {
        Self {
            inner: cstyle::Attribute::RapidBlink,
        }
    }
    /// Swap foreground and background.
    #[classattr]
    pub fn Reverse() -> Self {
        Self {
            inner: cstyle::Attribute::Reverse,
        }
    }
    /// Hidden / concealed.
    #[classattr]
    pub fn Hidden() -> Self {
        Self {
            inner: cstyle::Attribute::Hidden,
        }
    }
    /// Crossed out.
    #[classattr]
    pub fn CrossedOut() -> Self {
        Self {
            inner: cstyle::Attribute::CrossedOut,
        }
    }
    /// Fraktur typeface.
    #[classattr]
    pub fn Fraktur() -> Self {
        Self {
            inner: cstyle::Attribute::Fraktur,
        }
    }
    /// Turn off bold.
    #[classattr]
    pub fn NoBold() -> Self {
        Self {
            inner: cstyle::Attribute::NoBold,
        }
    }
    /// Normal intensity (no bold, no dim).
    #[classattr]
    pub fn NormalIntensity() -> Self {
        Self {
            inner: cstyle::Attribute::NormalIntensity,
        }
    }
    /// Turn off italic.
    #[classattr]
    pub fn NoItalic() -> Self {
        Self {
            inner: cstyle::Attribute::NoItalic,
        }
    }
    /// Turn off underline.
    #[classattr]
    pub fn NoUnderline() -> Self {
        Self {
            inner: cstyle::Attribute::NoUnderline,
        }
    }
    /// Turn off blinking.
    #[classattr]
    pub fn NoBlink() -> Self {
        Self {
            inner: cstyle::Attribute::NoBlink,
        }
    }
    /// Turn off reverse.
    #[classattr]
    pub fn NoReverse() -> Self {
        Self {
            inner: cstyle::Attribute::NoReverse,
        }
    }
    /// Turn off hidden.
    #[classattr]
    pub fn NoHidden() -> Self {
        Self {
            inner: cstyle::Attribute::NoHidden,
        }
    }
    /// Turn off crossed out.
    #[classattr]
    pub fn NotCrossedOut() -> Self {
        Self {
            inner: cstyle::Attribute::NotCrossedOut,
        }
    }
    /// Framed.
    #[classattr]
    pub fn Framed() -> Self {
        Self {
            inner: cstyle::Attribute::Framed,
        }
    }
    /// Encircled.
    #[classattr]
    pub fn Encircled() -> Self {
        Self {
            inner: cstyle::Attribute::Encircled,
        }
    }
    /// Overlined.
    #[classattr]
    pub fn OverLined() -> Self {
        Self {
            inner: cstyle::Attribute::OverLined,
        }
    }
    /// Turn off framed and encircled.
    #[classattr]
    pub fn NotFramedOrEncircled() -> Self {
        Self {
            inner: cstyle::Attribute::NotFramedOrEncircled,
        }
    }
    /// Turn off overlined.
    #[classattr]
    pub fn NotOverLined() -> Self {
        Self {
            inner: cstyle::Attribute::NotOverLined,
        }
    }

    /// The SGR parameter string for this attribute (e.g. `"1"` for bold).
    pub fn sgr(&self) -> String {
        self.inner.sgr()
    }

    /// The bit used for this attribute in an `Attributes` set.
    pub fn bytes(&self) -> u32 {
        self.inner.bytes()
    }

    /// All supported attributes, in Crossterm's variant order.
    #[staticmethod]
    pub fn iterator() -> Vec<TextAttribute> {
        cstyle::Attribute::iterator()
            .map(|inner| TextAttribute { inner })
            .collect()
    }

    fn __repr__(&self) -> String {
        format!("TextAttribute({:?})", self.inner)
    }

    fn __eq__(&self, other: &TextAttribute) -> bool {
        self.inner == other.inner
    }
}

/// A set of crossterm text attributes.
///
/// ```python
/// from pytatui import Attributes, TextAttribute
/// attrs = Attributes().with_attribute(TextAttribute.Bold).with_attribute(TextAttribute.Underlined)
/// ```
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Copy, Debug, Default)]
pub struct Attributes {
    inner: cstyle::Attributes,
}

#[pymethods]
impl Attributes {
    /// Create an empty attribute set.
    #[new]
    pub fn new() -> Self {
        Self::default()
    }

    /// Create an empty attribute set.
    #[staticmethod]
    pub fn none() -> Self {
        Self::default()
    }

    /// Return a copy of this set with `attribute` added.
    pub fn with_attribute(&self, attribute: &TextAttribute) -> Self {
        Self {
            inner: self.inner.with(attribute.inner),
        }
    }

    /// Return a copy of this set with `attribute` removed.
    pub fn without_attribute(&self, attribute: &TextAttribute) -> Self {
        Self {
            inner: self.inner.without(attribute.inner),
        }
    }

    /// Add `attribute` to this set in place.
    pub fn set(&mut self, attribute: &TextAttribute) {
        self.inner.set(attribute.inner);
    }

    /// Remove `attribute` from this set in place.
    pub fn unset(&mut self, attribute: &TextAttribute) {
        self.inner.unset(attribute.inner);
    }

    /// Toggle `attribute` in this set in place.
    pub fn toggle(&mut self, attribute: &TextAttribute) {
        self.inner.toggle(attribute.inner);
    }

    /// Whether `attribute` is in this set.
    pub fn has(&self, attribute: &TextAttribute) -> bool {
        self.inner.has(attribute.inner)
    }

    /// Add all attributes from `other` to this set in place.
    pub fn extend(&mut self, other: &Attributes) {
        self.inner.extend(other.inner);
    }

    /// Whether this set contains no attributes.
    pub fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }

    fn __or__(&self, other: &Attributes) -> Attributes {
        Attributes {
            inner: self.inner | other.inner,
        }
    }

    fn __and__(&self, other: &Attributes) -> Attributes {
        Attributes {
            inner: self.inner & other.inner,
        }
    }

    fn __xor__(&self, other: &Attributes) -> Attributes {
        Attributes {
            inner: self.inner ^ other.inner,
        }
    }

    fn __repr__(&self) -> String {
        format!("Attributes({})", describe_attributes(self.inner))
    }

    fn __eq__(&self, other: &Attributes) -> bool {
        self.inner == other.inner
    }
}

// ─── ANSI style: combined styles ─────────────────────────────────────────────

/// Optional foreground/background colours (crossterm `Colors`).
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Copy, Debug)]
pub struct AnsiColors {
    inner: cstyle::Colors,
}

#[pymethods]
impl AnsiColors {
    /// Create a colour pair; either colour may be omitted.
    #[new]
    #[pyo3(signature = (foreground=None, background=None))]
    pub fn new(foreground: Option<AnsiColor>, background: Option<AnsiColor>) -> Self {
        Self {
            inner: cstyle::Colors {
                foreground: foreground.map(|c| c.inner),
                background: background.map(|c| c.inner),
            },
        }
    }

    /// Create a colour pair with neither colour set.
    #[staticmethod]
    pub fn empty() -> Self {
        Self {
            inner: cstyle::Colors {
                foreground: None,
                background: None,
            },
        }
    }

    /// The foreground colour, or `None`.
    #[getter]
    pub fn foreground(&self) -> Option<AnsiColor> {
        self.inner.foreground.map(AnsiColor::from_inner)
    }

    /// The background colour, or `None`.
    #[getter]
    pub fn background(&self) -> Option<AnsiColor> {
        self.inner.background.map(AnsiColor::from_inner)
    }

    /// Apply this pair and then `other`, with `other` taking precedence.
    pub fn then(&self, other: &AnsiColors) -> AnsiColors {
        AnsiColors {
            inner: self.inner.then(&other.inner),
        }
    }

    fn __repr__(&self) -> String {
        format!(
            "AnsiColors(foreground={}, background={})",
            describe_color(self.inner.foreground),
            describe_color(self.inner.background)
        )
    }

    fn __eq__(&self, other: &AnsiColors) -> bool {
        self.inner == other.inner
    }
}

/// Colours and attributes applied to content (crossterm `ContentStyle`).
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Copy, Debug, Default)]
pub struct AnsiContentStyle {
    inner: cstyle::ContentStyle,
}

#[pymethods]
impl AnsiContentStyle {
    /// Create an empty style.
    #[new]
    pub fn new() -> Self {
        Self::default()
    }

    /// Return a copy with the foreground colour set.
    pub fn fg(&self, color: &AnsiColor) -> Self {
        let mut inner = self.inner;
        inner.foreground_color = Some(color.inner);
        Self { inner }
    }

    /// Return a copy with the background colour set.
    pub fn bg(&self, color: &AnsiColor) -> Self {
        let mut inner = self.inner;
        inner.background_color = Some(color.inner);
        Self { inner }
    }

    /// Return a copy with the underline colour set.
    pub fn underline(&self, color: &AnsiColor) -> Self {
        let mut inner = self.inner;
        inner.underline_color = Some(color.inner);
        Self { inner }
    }

    /// Return a copy with one more attribute set.
    pub fn set_attribute(&self, attribute: &TextAttribute) -> Self {
        let mut inner = self.inner;
        inner.attributes = inner.attributes.with(attribute.inner);
        Self { inner }
    }

    /// Return a copy with the whole attribute set replaced.
    pub fn set_attributes(&self, attributes: &Attributes) -> Self {
        let mut inner = self.inner;
        inner.attributes = attributes.inner;
        Self { inner }
    }

    /// The foreground colour, or `None`.
    #[getter]
    pub fn foreground_color(&self) -> Option<AnsiColor> {
        self.inner.foreground_color.map(AnsiColor::from_inner)
    }

    /// The background colour, or `None`.
    #[getter]
    pub fn background_color(&self) -> Option<AnsiColor> {
        self.inner.background_color.map(AnsiColor::from_inner)
    }

    /// The underline colour, or `None`.
    #[getter]
    pub fn underline_color(&self) -> Option<AnsiColor> {
        self.inner.underline_color.map(AnsiColor::from_inner)
    }

    /// The attribute set.
    #[getter]
    pub fn attributes(&self) -> Attributes {
        Attributes {
            inner: self.inner.attributes,
        }
    }

    /// Apply this style to `content`, producing a `StyledContent`.
    pub fn apply(&self, content: &str) -> StyledContent {
        StyledContent {
            content: content.to_string(),
            style: *self,
        }
    }

    fn __repr__(&self) -> String {
        format!("AnsiContentStyle({})", describe_content_style(&self.inner))
    }

    fn __eq__(&self, other: &AnsiContentStyle) -> bool {
        self.inner == other.inner
    }
}

/// Content paired with a style, ready to print with `PrintStyledContent`.
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Debug, Default)]
pub struct StyledContent {
    content: String,
    style: AnsiContentStyle,
}

#[pymethods]
impl StyledContent {
    /// Create styled content; the style defaults to an empty style.
    #[new]
    #[pyo3(signature = (content, style=None))]
    pub fn new(content: &str, style: Option<AnsiContentStyle>) -> Self {
        Self {
            content: content.to_string(),
            style: style.unwrap_or_default(),
        }
    }

    /// The wrapped text.
    #[getter]
    pub fn content(&self) -> String {
        self.content.clone()
    }

    /// The style applied to the text.
    #[getter]
    pub fn style(&self) -> AnsiContentStyle {
        self.style
    }

    /// Return this text with the foreground colour replaced.
    pub fn with_color(&self, color: &AnsiColor) -> Self {
        Self {
            content: self.content.clone(),
            style: self.style.fg(color),
        }
    }

    /// Return this text with the background colour replaced.
    pub fn on(&self, color: &AnsiColor) -> Self {
        Self {
            content: self.content.clone(),
            style: self.style.bg(color),
        }
    }

    /// Return this text with the underline colour replaced.
    pub fn underline(&self, color: &AnsiColor) -> Self {
        Self {
            content: self.content.clone(),
            style: self.style.underline(color),
        }
    }

    /// Return this text with the given attribute added.
    pub fn attribute(&self, attribute: &TextAttribute) -> Self {
        Self {
            content: self.content.clone(),
            style: self.style.set_attribute(attribute),
        }
    }

    fn __str__(&self) -> String {
        self.style.inner.apply(self.content.as_str()).to_string()
    }

    fn __repr__(&self) -> String {
        format!(
            "StyledContent(content={:?}, style={})",
            self.content,
            describe_content_style(&self.style.inner)
        )
    }
}

// ─── ANSI style commands ─────────────────────────────────────────────────────

/// Print plain text.
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Debug)]
pub struct Print {
    text: String,
}

impl Print {
    fn command(&self) -> impl Command {
        cstyle::Print(self.text.clone())
    }
}

#[pymethods]
impl Print {
    /// Create a `Print` command.
    #[new]
    pub fn new(text: &str) -> Self {
        Self {
            text: text.to_string(),
        }
    }

    /// The text this command prints.
    #[getter]
    pub fn text(&self) -> String {
        self.text.clone()
    }

    /// Execute the command on stdout and flush.
    pub fn execute(&self) -> PyResult<()> {
        execute_cmd(self.command())
    }

    /// Queue the command on stdout without flushing.
    pub fn queue(&self) -> PyResult<()> {
        queue_cmd(self.command())
    }

    fn __repr__(&self) -> String {
        format!("Print({:?})", self.text)
    }
}

/// Print text with an ANSI style applied.
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Debug)]
pub struct PrintStyledContent {
    content: String,
    style: AnsiContentStyle,
}

impl PrintStyledContent {
    fn command(&self) -> cstyle::PrintStyledContent<&str> {
        cstyle::PrintStyledContent(cstyle::StyledContent::new(
            self.style.inner,
            self.content.as_str(),
        ))
    }
}

#[pymethods]
impl PrintStyledContent {
    /// Create a command from a `StyledContent`.
    #[new]
    pub fn new(content: &StyledContent) -> Self {
        Self {
            content: content.content.clone(),
            style: content.style,
        }
    }

    /// The wrapped text.
    #[getter]
    pub fn content(&self) -> String {
        self.content.clone()
    }

    /// The style applied to the text.
    #[getter]
    pub fn style(&self) -> AnsiContentStyle {
        self.style
    }

    /// Execute the command on stdout and flush.
    pub fn execute(&self) -> PyResult<()> {
        execute_cmd(self.command())
    }

    /// Queue the command on stdout without flushing.
    pub fn queue(&self) -> PyResult<()> {
        queue_cmd(self.command())
    }

    fn __repr__(&self) -> String {
        format!(
            "PrintStyledContent(content={:?}, style={})",
            self.content,
            describe_content_style(&self.style.inner)
        )
    }
}

/// Set the foreground colour.
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Copy, Debug)]
pub struct SetForegroundColor {
    color: cstyle::Color,
}

impl SetForegroundColor {
    fn command(&self) -> impl Command {
        cstyle::SetForegroundColor(self.color)
    }
}

#[pymethods]
impl SetForegroundColor {
    /// Create a `SetForegroundColor` command.
    #[new]
    pub fn new(color: &AnsiColor) -> Self {
        Self { color: color.inner }
    }

    /// The colour this command sets.
    #[getter]
    pub fn color(&self) -> AnsiColor {
        AnsiColor::from_inner(self.color)
    }

    /// Execute the command on stdout and flush.
    pub fn execute(&self) -> PyResult<()> {
        execute_cmd(self.command())
    }

    /// Queue the command on stdout without flushing.
    pub fn queue(&self) -> PyResult<()> {
        queue_cmd(self.command())
    }

    fn __repr__(&self) -> String {
        format!("SetForegroundColor({:?})", self.color)
    }
}

/// Set the background colour.
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Copy, Debug)]
pub struct SetBackgroundColor {
    color: cstyle::Color,
}

impl SetBackgroundColor {
    fn command(&self) -> impl Command {
        cstyle::SetBackgroundColor(self.color)
    }
}

#[pymethods]
impl SetBackgroundColor {
    /// Create a `SetBackgroundColor` command.
    #[new]
    pub fn new(color: &AnsiColor) -> Self {
        Self { color: color.inner }
    }

    /// The colour this command sets.
    #[getter]
    pub fn color(&self) -> AnsiColor {
        AnsiColor::from_inner(self.color)
    }

    /// Execute the command on stdout and flush.
    pub fn execute(&self) -> PyResult<()> {
        execute_cmd(self.command())
    }

    /// Queue the command on stdout without flushing.
    pub fn queue(&self) -> PyResult<()> {
        queue_cmd(self.command())
    }

    fn __repr__(&self) -> String {
        format!("SetBackgroundColor({:?})", self.color)
    }
}

/// Set the underline colour.
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Copy, Debug)]
pub struct SetUnderlineColor {
    color: cstyle::Color,
}

impl SetUnderlineColor {
    fn command(&self) -> impl Command {
        cstyle::SetUnderlineColor(self.color)
    }
}

#[pymethods]
impl SetUnderlineColor {
    /// Create a `SetUnderlineColor` command.
    #[new]
    pub fn new(color: &AnsiColor) -> Self {
        Self { color: color.inner }
    }

    /// The colour this command sets.
    #[getter]
    pub fn color(&self) -> AnsiColor {
        AnsiColor::from_inner(self.color)
    }

    /// Execute the command on stdout and flush.
    pub fn execute(&self) -> PyResult<()> {
        execute_cmd(self.command())
    }

    /// Queue the command on stdout without flushing.
    pub fn queue(&self) -> PyResult<()> {
        queue_cmd(self.command())
    }

    fn __repr__(&self) -> String {
        format!("SetUnderlineColor({:?})", self.color)
    }
}

/// Reset foreground and background colours to the terminal defaults.
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Copy, Debug)]
pub struct ResetColor;

impl ResetColor {
    fn command(&self) -> impl Command {
        cstyle::ResetColor
    }
}

#[allow(clippy::new_without_default)]
#[pymethods]
impl ResetColor {
    /// Create the command.
    #[new]
    pub fn new() -> Self {
        Self
    }

    /// Execute the command on stdout and flush.
    pub fn execute(&self) -> PyResult<()> {
        execute_cmd(self.command())
    }

    /// Queue the command on stdout without flushing.
    pub fn queue(&self) -> PyResult<()> {
        queue_cmd(self.command())
    }

    fn __repr__(&self) -> String {
        "ResetColor()".to_string()
    }
}

/// Set a single text attribute.
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Copy, Debug)]
pub struct SetAttribute {
    attribute: cstyle::Attribute,
}

impl SetAttribute {
    fn command(&self) -> impl Command {
        cstyle::SetAttribute(self.attribute)
    }
}

#[pymethods]
impl SetAttribute {
    /// Create a `SetAttribute` command.
    #[new]
    pub fn new(attribute: &TextAttribute) -> Self {
        Self {
            attribute: attribute.inner,
        }
    }

    /// The attribute this command sets.
    #[getter]
    pub fn attribute(&self) -> TextAttribute {
        TextAttribute {
            inner: self.attribute,
        }
    }

    /// Execute the command on stdout and flush.
    pub fn execute(&self) -> PyResult<()> {
        execute_cmd(self.command())
    }

    /// Queue the command on stdout without flushing.
    pub fn queue(&self) -> PyResult<()> {
        queue_cmd(self.command())
    }

    fn __repr__(&self) -> String {
        format!("SetAttribute({:?})", self.attribute)
    }
}

/// Set several text attributes at once.
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Copy, Debug)]
pub struct SetAttributes {
    attributes: cstyle::Attributes,
}

impl SetAttributes {
    fn command(&self) -> impl Command {
        cstyle::SetAttributes(self.attributes)
    }
}

#[pymethods]
impl SetAttributes {
    /// Create a `SetAttributes` command.
    #[new]
    pub fn new(attributes: &Attributes) -> Self {
        Self {
            attributes: attributes.inner,
        }
    }

    /// The attribute set this command applies.
    #[getter]
    pub fn attributes(&self) -> Attributes {
        Attributes {
            inner: self.attributes,
        }
    }

    /// Execute the command on stdout and flush.
    pub fn execute(&self) -> PyResult<()> {
        execute_cmd(self.command())
    }

    /// Queue the command on stdout without flushing.
    pub fn queue(&self) -> PyResult<()> {
        queue_cmd(self.command())
    }

    fn __repr__(&self) -> String {
        format!("SetAttributes({})", describe_attributes(self.attributes))
    }
}

/// Set foreground and/or background colours in one command.
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Copy, Debug)]
pub struct SetColors {
    colors: cstyle::Colors,
}

impl SetColors {
    fn command(&self) -> impl Command {
        cstyle::SetColors(self.colors)
    }
}

#[pymethods]
impl SetColors {
    /// Create a `SetColors` command.
    #[new]
    pub fn new(colors: &AnsiColors) -> Self {
        Self {
            colors: colors.inner,
        }
    }

    /// The colours this command sets.
    #[getter]
    pub fn colors(&self) -> AnsiColors {
        AnsiColors { inner: self.colors }
    }

    /// Execute the command on stdout and flush.
    pub fn execute(&self) -> PyResult<()> {
        execute_cmd(self.command())
    }

    /// Queue the command on stdout without flushing.
    pub fn queue(&self) -> PyResult<()> {
        queue_cmd(self.command())
    }

    fn __repr__(&self) -> String {
        format!(
            "SetColors(foreground={}, background={})",
            describe_color(self.colors.foreground),
            describe_color(self.colors.background)
        )
    }
}

/// Set colours and attributes from an `AnsiContentStyle`.
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Copy, Debug)]
pub struct SetStyle {
    style: cstyle::ContentStyle,
}

impl SetStyle {
    fn command(&self) -> impl Command {
        cstyle::SetStyle(self.style)
    }
}

#[pymethods]
impl SetStyle {
    /// Create a `SetStyle` command.
    #[new]
    pub fn new(style: &AnsiContentStyle) -> Self {
        Self { style: style.inner }
    }

    /// The style this command applies.
    #[getter]
    pub fn style(&self) -> AnsiContentStyle {
        AnsiContentStyle { inner: self.style }
    }

    /// Execute the command on stdout and flush.
    pub fn execute(&self) -> PyResult<()> {
        execute_cmd(self.command())
    }

    /// Queue the command on stdout without flushing.
    pub fn queue(&self) -> PyResult<()> {
        queue_cmd(self.command())
    }

    fn __repr__(&self) -> String {
        format!("SetStyle({})", describe_content_style(&self.style))
    }
}

/// Number of colours the current terminal advertises.
#[pyfunction]
pub fn available_color_count() -> u16 {
    cstyle::available_color_count()
}

/// Force coloured output on (`True`) or off (`False`), overriding `NO_COLOR`.
#[pyfunction]
pub fn force_color_output(enabled: bool) {
    cstyle::force_color_output(enabled);
}

/// Wrap `content` in an empty `StyledContent` (crossterm's `style` helper).
#[pyfunction]
pub fn style(content: &str) -> StyledContent {
    StyledContent {
        content: content.to_string(),
        style: AnsiContentStyle::default(),
    }
}

// ─── Clipboard (OSC 52) ──────────────────────────────────────────────────────

/// The clipboard buffer a copy targets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ClipboardKind {
    Clipboard,
    Primary,
    Other(char),
}

impl ClipboardKind {
    fn from_char(value: char) -> Self {
        match value {
            'c' => Self::Clipboard,
            'p' => Self::Primary,
            other => Self::Other(other),
        }
    }

    fn osc52_char(self) -> char {
        match self {
            Self::Clipboard => 'c',
            Self::Primary => 'p',
            Self::Other(other) => other,
        }
    }
}

/// A clipboard destination for `CopyToClipboard` (OSC 52 "Pc" value).
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClipboardType {
    kind: ClipboardKind,
}

#[pymethods]
impl ClipboardType {
    /// Create a clipboard type from its OSC 52 character (`'c'`, `'p'`, …).
    #[new]
    pub fn new(value: char) -> Self {
        Self {
            kind: ClipboardKind::from_char(value),
        }
    }

    /// The default clipboard (Ctrl+C / Ctrl+V).
    #[classattr]
    pub fn Clipboard() -> Self {
        Self {
            kind: ClipboardKind::Clipboard,
        }
    }

    /// The X11/Wayland primary selection (middle mouse button).
    #[classattr]
    pub fn Primary() -> Self {
        Self {
            kind: ClipboardKind::Primary,
        }
    }

    /// Any other clipboard type, from its OSC 52 character.
    #[staticmethod]
    pub fn other(value: char) -> Self {
        Self {
            kind: ClipboardKind::Other(value),
        }
    }

    /// The OSC 52 character for this clipboard type.
    pub fn osc52_char(&self) -> char {
        self.kind.osc52_char()
    }

    fn __repr__(&self) -> String {
        format!("ClipboardType({:?})", self.kind)
    }

    fn __eq__(&self, other: &ClipboardType) -> bool {
        self.kind == other.kind
    }
}

/// An ordered list of clipboard destinations for a copy.
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Debug)]
pub struct ClipboardSelection {
    types: Vec<ClipboardType>,
}

impl ClipboardSelection {
    fn to_pc(&self) -> String {
        self.types.iter().map(|t| t.kind.osc52_char()).collect()
    }
}

#[pymethods]
impl ClipboardSelection {
    /// Create a selection; defaults to the default clipboard.
    #[new]
    #[pyo3(signature = (types=None))]
    pub fn new(types: Option<Vec<ClipboardType>>) -> Self {
        Self {
            types: types.unwrap_or_else(|| vec![ClipboardType::Clipboard()]),
        }
    }

    /// Parse a selection from its OSC 52 "Pc" string (e.g. `"cp"`).
    #[staticmethod]
    pub fn parse(text: &str) -> Self {
        Self {
            types: text
                .chars()
                .map(|c| ClipboardType {
                    kind: ClipboardKind::from_char(c),
                })
                .collect(),
        }
    }

    /// The ordered clipboard destinations.
    #[getter]
    pub fn types(&self) -> Vec<ClipboardType> {
        self.types.clone()
    }

    fn __str__(&self) -> String {
        self.to_pc()
    }

    fn __repr__(&self) -> String {
        format!("ClipboardSelection(types={:?})", self.types)
    }

    fn __eq__(&self, other: &ClipboardSelection) -> bool {
        self.types == other.types
    }
}

/// Copy content to the terminal host clipboard with OSC 52.
///
/// Requires a terminal emulator (or multiplexer) that understands OSC 52.
/// Success means the request was written, not that the clipboard changed:
/// terminals may ignore or restrict it. This does not read the OS clipboard.
///
/// ```python
/// from pytatui import CopyToClipboard
/// CopyToClipboard.to_clipboard_from("hello").execute()
/// ```
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Debug)]
pub struct CopyToClipboard {
    content: Vec<u8>,
    destination: ClipboardSelection,
}

impl Command for CopyToClipboard {
    fn write_ansi(&self, f: &mut impl fmt::Write) -> fmt::Result {
        write!(
            f,
            "\x1b]52;{};{}\x1b\\",
            self.destination.to_pc(),
            base64_encode(&self.content)
        )
    }

    #[cfg(windows)]
    fn execute_winapi(&self) -> io::Result<()> {
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "OSC 52 clipboard copy is not supported through the Windows console API",
        ))
    }
}

#[pymethods]
impl CopyToClipboard {
    /// Create a copy command for `content` and the given destination selection.
    #[new]
    #[pyo3(signature = (content, destination=None))]
    pub fn new(content: &str, destination: Option<ClipboardSelection>) -> Self {
        Self {
            content: content.as_bytes().to_vec(),
            destination: destination.unwrap_or_else(|| ClipboardSelection::new(None)),
        }
    }

    /// Create a clipboard command from arbitrary bytes.
    #[staticmethod]
    #[pyo3(signature = (content, destination=None))]
    pub fn from_bytes(content: Vec<u8>, destination: Option<ClipboardSelection>) -> Self {
        Self {
            content,
            destination: destination.unwrap_or_else(|| ClipboardSelection::new(None)),
        }
    }

    /// Create a copy command that writes to the default clipboard.
    #[staticmethod]
    pub fn to_clipboard_from(content: &str) -> Self {
        Self {
            content: content.as_bytes().to_vec(),
            destination: ClipboardSelection {
                types: vec![ClipboardType::Clipboard()],
            },
        }
    }

    /// Create a copy command that writes to the primary selection.
    #[staticmethod]
    pub fn to_primary_from(content: &str) -> Self {
        Self {
            content: content.as_bytes().to_vec(),
            destination: ClipboardSelection {
                types: vec![ClipboardType::Primary()],
            },
        }
    }

    /// The copied content as UTF-8 text, when it is valid UTF-8.
    #[getter]
    pub fn content(&self) -> PyResult<String> {
        String::from_utf8(self.content.clone())
            .map_err(|_| PyValueError::new_err("clipboard content is not UTF-8; use content_bytes"))
    }

    /// The original bytes copied by this command.
    #[getter]
    pub fn content_bytes(&self) -> Vec<u8> {
        self.content.clone()
    }

    /// The clipboard destinations.
    #[getter]
    pub fn destination(&self) -> ClipboardSelection {
        self.destination.clone()
    }

    /// Execute the command on stdout and flush.
    pub fn execute(&self) -> PyResult<()> {
        execute_cmd(self)
    }

    /// Queue the command on stdout without flushing.
    pub fn queue(&self) -> PyResult<()> {
        queue_cmd(self)
    }

    fn __repr__(&self) -> String {
        format!(
            "CopyToClipboard(content_len={}, destination={})",
            self.content.len(),
            self.destination.to_pc()
        )
    }
}

/// Return the ANSI text emitted by a Crossterm command.
#[pyfunction]
pub fn command_ansi(command: &Bound<'_, PyAny>) -> PyResult<String> {
    macro_rules! try_commands {
        ($($ty:ty),* $(,)?) => {
            $(
                if let Ok(command) = command.extract::<PyRef<'_, $ty>>() {
                    let mut output = String::new();
                    command.command().write_ansi(&mut output).map_err(|err| {
                        pyo3::exceptions::PyRuntimeError::new_err(format!(
                            "failed to format command: {err}"
                        ))
                    })?;
                    return Ok(output);
                }
            )*
        };
    }
    try_commands!(
        MoveTo,
        MoveToColumn,
        MoveToRow,
        MoveToNextLine,
        MoveToPreviousLine,
        MoveUp,
        MoveDown,
        MoveLeft,
        MoveRight,
        SavePosition,
        RestorePosition,
        Hide,
        Show,
        EnableBlinking,
        DisableBlinking,
        SetCursorStyle,
        ClearTerminal,
        ScrollUp,
        ScrollDown,
        SetTitle,
        SetSize,
        EnterAlternateScreen,
        LeaveAlternateScreen,
        EnableLineWrap,
        DisableLineWrap,
        BeginSynchronizedUpdate,
        EndSynchronizedUpdate,
        Print,
        PrintStyledContent,
        SetForegroundColor,
        SetBackgroundColor,
        SetUnderlineColor,
        ResetColor,
        SetAttribute,
        SetAttributes,
        SetColors,
        SetStyle,
    );
    if let Ok(command) = command.extract::<PyRef<'_, CopyToClipboard>>() {
        let mut output = String::new();
        command.write_ansi(&mut output).map_err(|err| {
            pyo3::exceptions::PyRuntimeError::new_err(format!("failed to format command: {err}"))
        })?;
        return Ok(output);
    }
    if let Some(output) = super::event::event_command_ansi(command)? {
        return Ok(output);
    }
    Err(PyTypeError::new_err("expected a Crossterm command"))
}

fn write_commands(
    writer: &Bound<'_, PyAny>,
    commands: &Bound<'_, PyTuple>,
    binary: bool,
) -> PyResult<()> {
    for command in commands.iter() {
        let output = command_ansi(&command)?;
        if binary {
            let mut remaining = output.as_bytes();
            while !remaining.is_empty() {
                let written: usize = writer
                    .call_method1("write", (PyBytes::new(writer.py(), remaining),))?
                    .extract()?;
                if written == 0 || written > remaining.len() {
                    return Err(pyo3::exceptions::PyOSError::new_err(
                        "writer returned an invalid byte count",
                    ));
                }
                remaining = &remaining[written..];
            }
        } else {
            let mut remaining = output.as_str();
            while !remaining.is_empty() {
                let written: usize = writer.call_method1("write", (remaining,))?.extract()?;
                let count = remaining.chars().count();
                if written == 0 || written > count {
                    return Err(pyo3::exceptions::PyOSError::new_err(
                        "writer returned an invalid character count",
                    ));
                }
                let offset = if written == count {
                    remaining.len()
                } else {
                    remaining
                        .char_indices()
                        .nth(written)
                        .map(|(index, _)| index)
                        .unwrap_or(remaining.len())
                };
                remaining = &remaining[offset..];
            }
        }
    }
    Ok(())
}

/// Write commands to a Python text writer without flushing.
/// Set `binary=True` for a binary writer. ANSI output requires terminal support.
#[pyfunction]
#[pyo3(signature = (writer, *commands, binary=false))]
pub fn queue(
    writer: &Bound<'_, PyAny>,
    commands: &Bound<'_, PyTuple>,
    binary: bool,
) -> PyResult<()> {
    write_commands(writer, commands, binary)
}

/// Write commands to a Python writer and flush it.
#[pyfunction]
#[pyo3(signature = (writer, *commands, binary=false))]
pub fn execute(
    writer: &Bound<'_, PyAny>,
    commands: &Bound<'_, PyTuple>,
    binary: bool,
) -> PyResult<()> {
    write_commands(writer, commands, binary)?;
    writer.call_method0("flush")?;
    Ok(())
}

// ─── TTY ─────────────────────────────────────────────────────────────────────

/// Whether stdout is attached to a terminal.
#[pyfunction]
pub fn is_tty() -> bool {
    use crossterm::tty::IsTty;
    io::stdout().is_tty()
}

// ─── Module registration ─────────────────────────────────────────────────────

/// Register every crossterm command class and helper function.
pub fn register_commands(py: Python<'_>, m: &Bound<'_, PyModule>) -> PyResult<()> {
    // Cursor commands.
    m.add_class::<MoveTo>()?;
    m.add_class::<MoveToColumn>()?;
    m.add_class::<MoveToRow>()?;
    m.add_class::<MoveToNextLine>()?;
    m.add_class::<MoveToPreviousLine>()?;
    m.add_class::<MoveUp>()?;
    m.add_class::<MoveDown>()?;
    m.add_class::<MoveLeft>()?;
    m.add_class::<MoveRight>()?;
    m.add_class::<SavePosition>()?;
    m.add_class::<RestorePosition>()?;
    m.add_class::<Hide>()?;
    m.add_class::<Show>()?;
    m.add_class::<EnableBlinking>()?;
    m.add_class::<DisableBlinking>()?;
    m.add_class::<SetCursorStyle>()?;

    // Terminal commands.
    m.add_class::<ClearType>()?;
    m.add_class::<ClearTerminal>()?;
    m.add_class::<ScrollUp>()?;
    m.add_class::<ScrollDown>()?;
    m.add_class::<SetTitle>()?;
    m.add_class::<SetSize>()?;
    m.add_class::<EnterAlternateScreen>()?;
    m.add_class::<LeaveAlternateScreen>()?;
    m.add_class::<EnableLineWrap>()?;
    m.add_class::<DisableLineWrap>()?;
    m.add_class::<BeginSynchronizedUpdate>()?;
    m.add_class::<EndSynchronizedUpdate>()?;

    // ANSI style classes and commands.
    m.add_class::<AnsiColor>()?;
    m.add_class::<Colored>()?;
    m.add_class::<TextAttribute>()?;
    m.add_class::<Attributes>()?;
    m.add_class::<AnsiColors>()?;
    m.add_class::<AnsiContentStyle>()?;
    m.add_class::<StyledContent>()?;
    m.add_class::<Print>()?;
    m.add_class::<PrintStyledContent>()?;
    m.add_class::<SetForegroundColor>()?;
    m.add_class::<SetBackgroundColor>()?;
    m.add_class::<SetUnderlineColor>()?;
    m.add_class::<ResetColor>()?;
    m.add_class::<SetAttribute>()?;
    m.add_class::<SetAttributes>()?;
    m.add_class::<SetColors>()?;
    m.add_class::<SetStyle>()?;

    // Clipboard.
    m.add_class::<ClipboardType>()?;
    m.add_class::<ClipboardSelection>()?;
    m.add_class::<CopyToClipboard>()?;

    // Functions.
    m.add_function(wrap_pyfunction!(cursor_position, m)?)?;
    m.add_function(wrap_pyfunction!(terminal_size, m)?)?;
    m.add_function(wrap_pyfunction!(window_size, m)?)?;
    m.add_function(wrap_pyfunction!(enable_raw_mode, m)?)?;
    m.add_function(wrap_pyfunction!(disable_raw_mode, m)?)?;
    m.add_function(wrap_pyfunction!(is_raw_mode_enabled, m)?)?;
    m.add_function(wrap_pyfunction!(supports_keyboard_enhancement, m)?)?;
    m.add_function(wrap_pyfunction!(flush, m)?)?;
    m.add_function(wrap_pyfunction!(supports_ansi, m)?)?;
    m.add_function(wrap_pyfunction!(available_color_count, m)?)?;
    m.add_function(wrap_pyfunction!(force_color_output, m)?)?;
    m.add_function(wrap_pyfunction!(command_ansi, m)?)?;
    m.add_function(wrap_pyfunction!(queue, m)?)?;
    m.add_function(wrap_pyfunction!(execute, m)?)?;
    m.add_function(wrap_pyfunction!(style, m)?)?;
    m.add_function(wrap_pyfunction!(is_tty, m)?)?;

    // `backend::ClearType` is a different enum, so expose a non-colliding alias.
    m.add("TerminalClearType", py.get_type::<ClearType>())?;

    Ok(())
}

// ─── Unit tests ──────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::Command;

    #[test]
    fn base64_matches_standard_encoding() {
        assert_eq!(base64_encode(b""), "");
        assert_eq!(base64_encode(b"f"), "Zg==");
        assert_eq!(base64_encode(b"fo"), "Zm8=");
        assert_eq!(base64_encode(b"foo"), "Zm9v");
        assert_eq!(base64_encode(b"foob"), "Zm9vYg==");
        assert_eq!(base64_encode(b"fooba"), "Zm9vYmE=");
        assert_eq!(base64_encode(b"foobar"), "Zm9vYmFy");
    }

    #[test]
    fn copy_to_clipboard_emits_osc52() {
        let clipboard = CopyToClipboard::to_clipboard_from("foo");
        let mut out = String::new();
        clipboard.write_ansi(&mut out).unwrap();
        assert_eq!(out, "\x1b]52;c;Zm9v\x1b\\");

        let primary = CopyToClipboard::to_primary_from("foo");
        let mut out = String::new();
        primary.write_ansi(&mut out).unwrap();
        assert_eq!(out, "\x1b]52;p;Zm9v\x1b\\");

        let both = CopyToClipboard::new("foo", Some(ClipboardSelection::parse("pc")));
        let mut out = String::new();
        both.write_ansi(&mut out).unwrap();
        assert_eq!(out, "\x1b]52;pc;Zm9v\x1b\\");
    }

    #[test]
    fn colour_names_are_case_insensitive() {
        assert_eq!(color_from_name(" Red "), Some(cstyle::Color::Red));
        assert_eq!(color_from_name("dark-grey"), Some(cstyle::Color::DarkGrey));
        assert_eq!(
            color_from_name("DARK_GREEN"),
            Some(cstyle::Color::DarkGreen)
        );
        assert_eq!(color_from_name("nope"), None);
    }

    #[test]
    fn clipboard_chars_round_trip() {
        assert_eq!(ClipboardKind::from_char('c').osc52_char(), 'c');
        assert_eq!(ClipboardKind::from_char('p').osc52_char(), 'p');
        assert_eq!(ClipboardKind::from_char('s').osc52_char(), 's');
    }
}
