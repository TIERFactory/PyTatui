//! Backend bindings: `TestBackend`, `CrosstermBackend`, `WindowSize` and the
//! backend `ClearType` enum.
//!
//! `TestBackend` renders into an in-memory buffer, making headless rendering
//! assertions possible from Python tests without a TTY:
//!
//! ```python
//! from pytatui import Paragraph, TestBackend
//!
//! backend = TestBackend(10, 2)
//! backend.draw(lambda frame: frame.render_widget(Paragraph.from_string("hello"), frame.area))
//! backend.assert_buffer_lines(["hello     ", "          "])
//! print(backend.to_string())
//! ```
//!
//! The upstream `Backend` trait itself cannot be ported 1:1 to Python; the
//! `CrosstermBackend` class below exposes the useful duck-typed subset of it
//! (`size`, `clear`, cursor control, `flush`, …). Cell iterators are accepted
//! as Python `(x, y, BufferCell)` sequences rather than Rust borrow handles.

// PyO3's `from_py_object` opt-in generates a `clone()` for `#[pyclass]` wrappers;
// clippy 1.99+ flags that generated clone for wrappers that also derive `Copy`.
#![allow(clippy::clone_on_copy)]
// Python-facing variants mirror upstream enum names (`BackendClearType.All`,
// …), which are not snake_case.
#![allow(non_snake_case)]

use std::io::{self, Stdout};

use pyo3::exceptions::{PyAssertionError, PyIndexError, PyTypeError, PyValueError};
use pyo3::prelude::*;

use ratatui::backend::{
    Backend, ClearType as RClearType, CrosstermBackend as RCrosstermBackend,
    TestBackend as RTestBackend, WindowSize as RWindowSize,
};
use ratatui::buffer::{Buffer as RBuffer, CellWidth};
use ratatui::layout::{Rect as RRect, Size as RSize};
use ratatui::text::Line as RLine;

use crate::buffer::{Buffer, BufferCell};
use crate::errors::io_err_to_py;
use crate::layout::{Position, Size};
use crate::terminal::call_with_frame;
use crate::text::{Line, Span};

// ─── Conversion helpers ──────────────────────────────────────────────────────

/// Converts a Python `str`, `Line` or list of `Span` into a ratatui line.
fn line_from_py(obj: &Bound<'_, PyAny>) -> PyResult<RLine<'static>> {
    if let Ok(text) = obj.extract::<String>() {
        return Ok(RLine::raw(text));
    }
    if let Ok(line) = obj.extract::<Line>() {
        return Ok(line.to_ratatui());
    }
    if let Ok(spans) = obj.extract::<Vec<Span>>() {
        let spans: Vec<_> = spans.iter().map(Span::to_ratatui).collect();
        return Ok(RLine::from(spans));
    }
    Err(PyTypeError::new_err(
        "line must be a str, a Line, or a list of Span",
    ))
}

/// Converts any Python iterable of `str`/`Line`/`list[Span]` into ratatui lines.
fn lines_from_py(obj: &Bound<'_, PyAny>) -> PyResult<Vec<RLine<'static>>> {
    let mut lines = Vec::new();
    for item in obj.try_iter()? {
        lines.push(line_from_py(&item?)?);
    }
    Ok(lines)
}

/// Render a buffer as plain, escape-free text (one line per row).
fn buffer_text(buffer: &RBuffer) -> String {
    let width = buffer.area.width as usize;
    if width == 0 {
        return String::new();
    }
    let rows: Vec<String> = buffer
        .content
        .chunks(width)
        .map(|cells| {
            let mut row = String::with_capacity(width);
            let mut skip = 0u16;
            for cell in cells {
                if skip > 0 {
                    skip -= 1;
                    continue;
                }
                row.push_str(cell.symbol());
                skip = cell.cell_width().saturating_sub(1);
            }
            row
        })
        .collect();
    rows.join("\n")
}

/// Describe how `actual` differs from `expected`.
///
/// Kept Python-free so the assertion logic can be unit-tested without an
/// initialized interpreter; the public bindings convert the message into a
/// `PyAssertionError`.
fn assert_buffers_equal(actual: &RBuffer, expected: &RBuffer, what: &str) -> Result<(), String> {
    if actual == expected {
        return Ok(());
    }
    let mut message = format!(
        "{what} mismatch: expected area {:?}, actual area {:?}",
        expected.area, actual.area
    );
    // `diff_iter` requires matching x/y/width; skip cell details otherwise.
    if actual.area.x == expected.area.x
        && actual.area.y == expected.area.y
        && actual.area.width == expected.area.width
    {
        let mut mismatches = 0usize;
        for (x, y, actual_cell) in expected.diff_iter(actual) {
            if mismatches < 10 {
                let expected_symbol = expected
                    .cell((x, y))
                    .map(|cell| cell.symbol().to_string())
                    .unwrap_or_else(|| "?".to_string());
                message.push_str(&format!(
                    "\n  ({x}, {y}): expected {expected_symbol:?}, actual {:?}",
                    actual_cell.symbol()
                ));
            }
            mismatches += 1;
        }
        message.push_str(&format!("\n{mismatches} differing cell(s)"));
    }
    Err(message)
}

// ─── TestBackend ─────────────────────────────────────────────────────────────

/// An in-memory backend for headless rendering assertions.
///
/// Renders into a [`Buffer`] instead of a terminal; no TTY is required.
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Debug)]
pub struct TestBackend {
    pub(crate) inner: RTestBackend,
}

#[pymethods]
impl TestBackend {
    /// Create a `TestBackend` with the given size in cells.
    #[new]
    pub fn new(width: u16, height: u16) -> Self {
        Self {
            inner: RTestBackend::new(width, height),
        }
    }

    /// Create a `TestBackend` sized from an iterable of lines.
    ///
    /// Each line may be a `str`, a `Line`, or a list of `Span`.
    #[staticmethod]
    pub fn with_lines(lines: &Bound<'_, PyAny>) -> PyResult<Self> {
        Ok(Self {
            inner: RTestBackend::with_lines(lines_from_py(lines)?),
        })
    }

    /// A copy of the backend's screen buffer.
    #[getter]
    pub fn buffer(&self) -> Buffer {
        Buffer {
            inner: self.inner.buffer().clone(),
        }
    }

    /// A copy of the backend's scrollback buffer.
    #[getter]
    pub fn scrollback(&self) -> Buffer {
        Buffer {
            inner: self.inner.scrollback().clone(),
        }
    }

    /// Whether the cursor is currently visible.
    #[getter]
    pub fn cursor_visible(&self) -> bool {
        self.inner.cursor_visible()
    }

    /// The current cursor position.
    #[getter]
    pub fn cursor_position(&self) -> Position {
        Position {
            inner: self.inner.cursor_position(),
        }
    }

    /// Resize the screen buffer to `width` × `height` cells.
    pub fn resize(&mut self, width: u16, height: u16) {
        self.inner.resize(width, height);
    }

    /// Clear the screen buffer.
    pub fn clear(&mut self) -> PyResult<()> {
        match <RTestBackend as Backend>::clear(&mut self.inner) {
            Ok(()) => Ok(()),
            Err(never) => match never {},
        }
    }

    /// Clear a region relative to the current cursor.
    pub fn clear_region(&mut self, clear_type: &ClearType) -> PyResult<()> {
        if clear_type.inner != RClearType::All
            && !self
                .inner
                .buffer()
                .area
                .contains(self.inner.cursor_position())
        {
            return Err(PyIndexError::new_err(
                "cursor is outside the backend buffer",
            ));
        }
        self.inner
            .clear_region(clear_type.inner)
            .unwrap_or_else(|never| match never {});
        Ok(())
    }

    /// Append line breaks, scrolling into the scrollback when necessary.
    pub fn append_lines(&mut self, count: u16) -> PyResult<()> {
        let area = self.inner.buffer().area;
        if area.width == 0 || area.height == 0 {
            return Err(PyValueError::new_err("backend must have a non-empty size"));
        }
        self.inner
            .append_lines(count)
            .unwrap_or_else(|never| match never {});
        Ok(())
    }

    /// Write a sequence of `(x, y, BufferCell)` updates to the screen.
    pub fn draw_cells(&mut self, cells: Vec<(u16, u16, BufferCell)>) -> PyResult<()> {
        let area = self.inner.buffer().area;
        if cells
            .iter()
            .any(|(x, y, _)| !area.contains(ratatui::layout::Position::new(*x, *y)))
        {
            return Err(PyIndexError::new_err("cell is outside the backend buffer"));
        }
        self.inner
            .draw(cells.iter().map(|(x, y, cell)| (*x, *y, &cell.inner)))
            .unwrap_or_else(|never| match never {});
        Ok(())
    }

    /// The backend size in columns and rows.
    pub fn size(&self) -> Size {
        Size {
            inner: self.inner.buffer().area.as_size(),
        }
    }

    /// The backend window size in cells and simulated pixels.
    pub fn window_size(&mut self) -> WindowSize {
        WindowSize::from_inner(
            self.inner
                .window_size()
                .unwrap_or_else(|never| match never {}),
        )
    }

    /// Hide the cursor.
    pub fn hide_cursor(&mut self) {
        self.inner
            .hide_cursor()
            .unwrap_or_else(|never| match never {});
    }

    /// Show the cursor.
    pub fn show_cursor(&mut self) {
        self.inner
            .show_cursor()
            .unwrap_or_else(|never| match never {});
    }

    /// Query the cursor position.
    pub fn query_cursor_position(&self) -> Position {
        self.cursor_position()
    }

    /// Deprecated tuple-returning alias of `get_cursor_position`.
    pub fn get_cursor(&self) -> (u16, u16) {
        let position = self.inner.cursor_position();
        (position.x, position.y)
    }

    /// Move the cursor without changing its visibility.
    pub fn set_cursor_position(&mut self, position: &Position) {
        self.inner
            .set_cursor_position(position.inner)
            .unwrap_or_else(|never| match never {});
    }

    /// Deprecated `(x, y)` alias of `set_cursor_position`.
    pub fn set_cursor(&mut self, x: u16, y: u16) {
        self.inner
            .set_cursor_position((x, y))
            .unwrap_or_else(|never| match never {});
    }

    /// Flush backend output (a no-op for the in-memory backend).
    pub fn flush(&mut self) {
        self.inner.flush().unwrap_or_else(|never| match never {});
    }

    /// Render one complete frame in memory using the same callback as Terminal.draw.
    pub fn draw(&mut self, draw_fn: &Bound<'_, PyAny>) -> PyResult<()> {
        let mut terminal =
            ratatui::Terminal::new(self.inner.clone()).unwrap_or_else(|never| match never {});
        terminal.clear().unwrap_or_else(|never| match never {});
        let mut error = None;
        terminal
            .draw(|frame| {
                if let Err(err) = call_with_frame(draw_fn, frame) {
                    error = Some(err);
                }
            })
            .unwrap_or_else(|never| match never {});
        self.inner = terminal.backend().clone();
        match error {
            Some(err) => Err(err),
            None => Ok(()),
        }
    }

    /// The screen contents as plain, escape-free text (one line per row).
    #[pyo3(name = "to_string")]
    pub fn text(&self) -> String {
        buffer_text(self.inner.buffer())
    }

    /// Assert that the screen buffer equals `expected`.
    ///
    /// Raises `AssertionError` with a per-cell diff on mismatch.
    pub fn assert_buffer(&self, expected: &Buffer) -> PyResult<()> {
        assert_buffers_equal(self.inner.buffer(), &expected.inner, "buffer")
            .map_err(PyAssertionError::new_err)
    }

    /// Assert that the screen buffer equals the given lines.
    pub fn assert_buffer_lines(&self, lines: &Bound<'_, PyAny>) -> PyResult<()> {
        let expected = RBuffer::with_lines(lines_from_py(lines)?);
        assert_buffers_equal(self.inner.buffer(), &expected, "buffer")
            .map_err(PyAssertionError::new_err)
    }

    /// Assert that the scrollback buffer equals `expected`.
    pub fn assert_scrollback(&self, expected: &Buffer) -> PyResult<()> {
        assert_buffers_equal(self.inner.scrollback(), &expected.inner, "scrollback")
            .map_err(PyAssertionError::new_err)
    }

    /// Assert that the scrollback buffer equals the given lines.
    pub fn assert_scrollback_lines(&self, lines: &Bound<'_, PyAny>) -> PyResult<()> {
        let expected = RBuffer::with_lines(lines_from_py(lines)?);
        assert_buffers_equal(self.inner.scrollback(), &expected, "scrollback")
            .map_err(PyAssertionError::new_err)
    }

    /// Assert that the scrollback buffer is empty.
    pub fn assert_scrollback_empty(&self) -> PyResult<()> {
        let scrollback = self.inner.scrollback();
        let expected = RBuffer {
            area: RRect {
                width: scrollback.area.width,
                ..RRect::ZERO
            },
            content: Vec::new(),
        };
        assert_buffers_equal(scrollback, &expected, "scrollback").map_err(PyAssertionError::new_err)
    }

    /// Assert that the cursor is at `position`.
    pub fn assert_cursor_position(&self, position: &Position) -> PyResult<()> {
        let actual = self.inner.cursor_position();
        if actual == position.inner {
            Ok(())
        } else {
            Err(PyAssertionError::new_err(format!(
                "cursor position mismatch: expected {position:?}, actual {actual:?}"
            )))
        }
    }

    fn __str__(&self) -> String {
        buffer_text(self.inner.buffer())
    }

    fn __repr__(&self) -> String {
        let area = self.inner.buffer().area;
        format!("TestBackend(width={}, height={})", area.width, area.height)
    }
}

// ─── ClearType (ratatui backend) ─────────────────────────────────────────────

/// The region of the terminal display area cleared by a backend.
///
/// This is ratatui's `backend::ClearType`; it is exposed as
/// `BackendClearType` because `pytatui.ClearType` is the (different) crossterm
/// terminal clear type used by `ClearTerminal`.
///
/// ```python
/// from pytatui import BackendClearType, CrosstermBackend
///
/// CrosstermBackend().clear_region(BackendClearType.All)
/// ```
#[pyclass(module = "pytatui", name = "BackendClearType", from_py_object)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClearType {
    pub(crate) inner: RClearType,
}

impl ClearType {
    pub(crate) fn from_inner(inner: RClearType) -> Self {
        Self { inner }
    }
}

#[pymethods]
impl ClearType {
    /// All character cells in the visible display area.
    #[classattr]
    pub fn All() -> Self {
        Self::from_inner(RClearType::All)
    }

    /// All cells from the cursor position to the end of the display area.
    #[classattr]
    pub fn AfterCursor() -> Self {
        Self::from_inner(RClearType::AfterCursor)
    }

    /// All cells from the start of the display area to the cursor position.
    #[classattr]
    pub fn BeforeCursor() -> Self {
        Self::from_inner(RClearType::BeforeCursor)
    }

    /// All cells on the cursor's current line.
    #[classattr]
    pub fn CurrentLine() -> Self {
        Self::from_inner(RClearType::CurrentLine)
    }

    /// All cells from the cursor position to the end of the current line.
    #[classattr]
    pub fn UntilNewLine() -> Self {
        Self::from_inner(RClearType::UntilNewLine)
    }

    /// The variant name (`"All"`, `"AfterCursor"`, …).
    #[getter]
    pub fn name(&self) -> String {
        self.inner.to_string()
    }

    fn __eq__(&self, other: &ClearType) -> bool {
        self.inner == other.inner
    }

    fn __repr__(&self) -> String {
        format!("BackendClearType.{}", self.inner)
    }
}

// ─── WindowSize ──────────────────────────────────────────────────────────────

/// The terminal window size in characters and pixels.
///
/// ```python
/// from pytatui import WindowSize
///
/// size = WindowSize(80, 24)
/// size.width, size.height   # 80, 24
/// ```
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WindowSize {
    pub(crate) inner: RWindowSize,
}

impl WindowSize {
    pub(crate) fn from_inner(inner: RWindowSize) -> Self {
        Self { inner }
    }
}

#[pymethods]
impl WindowSize {
    /// Create a window size from character columns/rows.
    ///
    /// `pixel_width` / `pixel_height` default to 0 (unknown).
    #[new]
    #[pyo3(signature = (width, height, pixel_width=0, pixel_height=0))]
    pub fn new(width: u16, height: u16, pixel_width: u16, pixel_height: u16) -> Self {
        Self {
            inner: RWindowSize {
                columns_rows: RSize::new(width, height),
                pixels: RSize::new(pixel_width, pixel_height),
            },
        }
    }

    /// Width in character columns.
    #[getter]
    pub fn width(&self) -> u16 {
        self.inner.columns_rows.width
    }

    /// Height in character rows.
    #[getter]
    pub fn height(&self) -> u16 {
        self.inner.columns_rows.height
    }

    /// Width in character columns (alias of `width`).
    #[getter]
    pub fn columns(&self) -> u16 {
        self.inner.columns_rows.width
    }

    /// Height in character rows (alias of `height`).
    #[getter]
    pub fn rows(&self) -> u16 {
        self.inner.columns_rows.height
    }

    /// The character-cell size (`Size`).
    #[getter]
    pub fn columns_rows(&self) -> Size {
        Size {
            inner: self.inner.columns_rows,
        }
    }

    /// The pixel size (`Size`); `0×0` when the platform does not report it.
    #[getter]
    pub fn pixels(&self) -> Size {
        Size {
            inner: self.inner.pixels,
        }
    }

    fn __repr__(&self) -> String {
        format!(
            "WindowSize(columns={}, rows={}, pixels={}x{})",
            self.inner.columns_rows.width,
            self.inner.columns_rows.height,
            self.inner.pixels.width,
            self.inner.pixels.height
        )
    }
}

// ─── CrosstermBackend ────────────────────────────────────────────────────────

/// The crossterm backend writing to stdout.
///
/// A thin, duck-typed view of ratatui's `CrosstermBackend<Stdout>`: it exposes
/// the Python-relevant `Backend` operations. `draw_cells` accepts copied cells;
/// Rust's `writer` / `writer_mut` borrow handles are not bound.
#[pyclass(module = "pytatui")]
#[derive(Debug)]
pub struct CrosstermBackend {
    inner: RCrosstermBackend<Stdout>,
}

impl Default for CrosstermBackend {
    fn default() -> Self {
        Self::new()
    }
}

#[pymethods]
impl CrosstermBackend {
    /// Create a backend writing to stdout.
    #[new]
    pub fn new() -> Self {
        Self {
            inner: RCrosstermBackend::new(io::stdout()),
        }
    }

    /// The terminal size in columns/rows.
    pub fn size(&self) -> PyResult<Size> {
        let size = self.inner.size().map_err(io_err_to_py)?;
        Ok(Size { inner: size })
    }

    /// The terminal window size in characters and pixels.
    pub fn window_size(&mut self) -> PyResult<WindowSize> {
        Ok(WindowSize::from_inner(
            self.inner.window_size().map_err(io_err_to_py)?,
        ))
    }

    /// Clear the visible display area.
    pub fn clear(&mut self) -> PyResult<()> {
        self.inner.clear().map_err(io_err_to_py)
    }

    /// Clear the region described by `clear_type`.
    pub fn clear_region(&mut self, clear_type: &ClearType) -> PyResult<()> {
        self.inner
            .clear_region(clear_type.inner)
            .map_err(io_err_to_py)
    }

    /// Append line breaks at the current cursor position.
    pub fn append_lines(&mut self, count: u16) -> PyResult<()> {
        self.inner.append_lines(count).map_err(io_err_to_py)
    }

    /// Write a sequence of `(x, y, BufferCell)` updates.
    pub fn draw_cells(&mut self, cells: Vec<(u16, u16, BufferCell)>) -> PyResult<()> {
        self.inner
            .draw(cells.iter().map(|(x, y, cell)| (*x, *y, &cell.inner)))
            .map_err(io_err_to_py)
    }

    /// Hide the cursor.
    pub fn hide_cursor(&mut self) -> PyResult<()> {
        self.inner.hide_cursor().map_err(io_err_to_py)
    }

    /// Show the cursor.
    pub fn show_cursor(&mut self) -> PyResult<()> {
        self.inner.show_cursor().map_err(io_err_to_py)
    }

    /// Read the cursor position.
    pub fn get_cursor_position(&mut self) -> PyResult<Position> {
        let position = self.inner.get_cursor_position().map_err(io_err_to_py)?;
        Ok(Position { inner: position })
    }

    /// Deprecated tuple-returning alias of `get_cursor_position`.
    pub fn get_cursor(&mut self) -> PyResult<(u16, u16)> {
        let position = self.inner.get_cursor_position().map_err(io_err_to_py)?;
        Ok((position.x, position.y))
    }

    /// Move the cursor to `position`.
    pub fn set_cursor_position(&mut self, position: &Position) -> PyResult<()> {
        self.inner
            .set_cursor_position(position.inner)
            .map_err(io_err_to_py)
    }

    /// Deprecated `(x, y)` alias of `set_cursor_position`.
    pub fn set_cursor(&mut self, x: u16, y: u16) -> PyResult<()> {
        self.inner.set_cursor_position((x, y)).map_err(io_err_to_py)
    }

    /// Flush buffered backend output.
    pub fn flush(&mut self) -> PyResult<()> {
        self.inner.flush().map_err(io_err_to_py)
    }

    fn __repr__(&self) -> String {
        "CrosstermBackend(<stdout>)".to_string()
    }
}

// ─── Module registration ─────────────────────────────────────────────────────

pub fn register_backend(_py: Python<'_>, m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<TestBackend>()?;
    m.add_class::<CrosstermBackend>()?;
    m.add_class::<WindowSize>()?;
    // The pyclass is named `BackendClearType` because `pytatui.ClearType` is
    // already taken by crossterm's terminal clear type (registered by the
    // crossterm command bindings).
    m.add_class::<ClearType>()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_backend_reports_its_buffer() {
        let mut backend = TestBackend::new(4, 2);
        backend.clear().expect("clear");
        assert_eq!(buffer_text(backend.inner.buffer()), "    \n    ");
        assert_eq!(backend.__repr__(), "TestBackend(width=4, height=2)");

        backend.resize(2, 1);
        assert_eq!(backend.inner.buffer().area.width, 2);
        assert_eq!(backend.inner.buffer().area.height, 1);
        assert_eq!(buffer_text(backend.inner.buffer()), "  ");
    }

    #[test]
    fn test_backend_assertions_detect_differences() {
        let backend = TestBackend::new(3, 1);
        assert!(
            assert_buffers_equal(
                backend.inner.buffer(),
                &RBuffer::with_lines(["   "]),
                "buffer"
            )
            .is_ok()
        );
        let err = assert_buffers_equal(
            backend.inner.buffer(),
            &RBuffer::with_lines(["abc"]),
            "buffer",
        )
        .expect_err("mismatch");
        assert!(err.contains("differing cell"));
    }

    #[test]
    fn window_size_round_trips() {
        let size = WindowSize::new(80, 24, 640, 480);
        assert_eq!(size.width(), 80);
        assert_eq!(size.height(), 24);
        assert_eq!(size.pixels().inner, RSize::new(640, 480));
        assert_eq!(
            WindowSize::new(1, 2, 0, 0).columns_rows().inner,
            RSize::new(1, 2)
        );
    }

    #[test]
    fn clear_types_are_distinct() {
        assert_eq!(ClearType::All().name(), "All");
        assert_eq!(ClearType::UntilNewLine().name(), "UntilNewLine");
        assert_eq!(ClearType::All().__repr__(), "BackendClearType.All");
        assert_ne!(ClearType::All(), ClearType::CurrentLine());
    }
}
