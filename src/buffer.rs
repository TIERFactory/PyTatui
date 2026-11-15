//! Python bindings for ratatui's `Buffer` type.
//!
//! The `Buffer` is ratatui's intermediate rendering surface.
//! Widgets write into it; the terminal backend flushes it.
//!
//! This module also binds the buffer cell API:
//! - [`BufferCell`] — ratatui's `buffer::Cell` (renamed to avoid clashing with
//!   the table widget's `Cell`).
//! - [`CellDiffOption`] — how a cell participates in buffer diffing.
//! - [`BufferDiff`] — an eagerly collected list of changed cells between two
//!   buffers (ratatui's `BufferDiff` iterator materialised on construction).

use std::num::NonZeroU16;

use pyo3::exceptions::{PyIndexError, PyTypeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::PyList;
use ratatui::buffer::{
    Buffer as RBuffer, Cell as RCell, CellDiffOption as RCellDiffOption, CellWidth,
};
use ratatui::layout::Rect as RRect;
use ratatui::symbols::merge::MergeStrategy as RMergeStrategy;
use ratatui::text::Line as RLine;

use crate::layout::Rect;
use crate::style::{Color, Modifier, Style};
use crate::text::{Line, Span, rendered_line_width};

// ─── Conversion helpers (Rust-only, not exposed to Python) ────────────────────

/// Returns `true` when the global coordinates `(x, y)` are inside `area`.
fn area_contains(area: RRect, x: u16, y: u16) -> bool {
    (area.x..area.right()).contains(&x) && (area.y..area.bottom()).contains(&y)
}

/// Validates that `(x, y)` can be used as the start of a horizontal write.
///
/// `x` may sit exactly on the right edge (nothing is written) but must not be
/// left of the buffer, and `y` must point at an existing row.
fn ensure_write_origin(area: RRect, x: u16, y: u16) -> PyResult<()> {
    if !(area.y..area.bottom()).contains(&y) {
        return Err(PyIndexError::new_err(format!(
            "row {y} is outside of buffer area {area:?}"
        )));
    }
    if x < area.x {
        return Err(PyIndexError::new_err(format!(
            "column {x} is outside of buffer area {area:?}"
        )));
    }
    Ok(())
}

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

/// Parses a merge strategy name: `"replace"`, `"exact"` or `"fuzzy"`.
fn merge_strategy_from_str(strategy: &str) -> PyResult<RMergeStrategy> {
    match strategy.to_ascii_lowercase().as_str() {
        "replace" => Ok(RMergeStrategy::Replace),
        "exact" => Ok(RMergeStrategy::Exact),
        "fuzzy" => Ok(RMergeStrategy::Fuzzy),
        other => Err(PyValueError::new_err(format!(
            "unknown merge strategy {other:?}; expected 'replace', 'exact' or 'fuzzy'"
        ))),
    }
}

/// Converts a Python merge strategy: a strategy name or a `MergeStrategy` value.
fn merge_strategy_from_py(obj: &Bound<'_, PyAny>) -> PyResult<RMergeStrategy> {
    if let Ok(name) = obj.extract::<String>() {
        return merge_strategy_from_str(&name);
    }
    if let Ok(strategy) = obj.extract::<crate::symbols::MergeStrategy>() {
        return Ok(strategy.to_ratatui());
    }
    Err(PyTypeError::new_err(
        "strategy must be a MergeStrategy or one of 'replace', 'exact', 'fuzzy'",
    ))
}

// ─── CellDiffOption ───────────────────────────────────────────────────────────

/// How a [`BufferCell`] participates when diffing two buffers.
///
/// ```python
/// from pytatui import CellDiffOption
///
/// CellDiffOption.none()
/// CellDiffOption.skip()
/// CellDiffOption.always_update()
/// CellDiffOption.forced_width(2)
/// ```
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Debug)]
pub struct CellDiffOption {
    pub(crate) inner: RCellDiffOption,
}

#[pymethods]
impl CellDiffOption {
    /// No special diff handling.
    #[staticmethod]
    pub fn none() -> Self {
        Self {
            inner: RCellDiffOption::None,
        }
    }

    /// Skip this cell when diffing (do not emit it to the terminal).
    #[staticmethod]
    pub fn skip() -> Self {
        Self {
            inner: RCellDiffOption::Skip,
        }
    }

    /// Always emit this cell, even when it compares equal to the previous one.
    #[staticmethod]
    pub fn always_update() -> Self {
        Self {
            inner: RCellDiffOption::AlwaysUpdate,
        }
    }

    /// Pretend the symbol occupies `width` terminal columns regardless of its
    /// measured width. `width` must be non-zero.
    #[staticmethod]
    pub fn forced_width(width: u16) -> PyResult<Self> {
        let width = NonZeroU16::new(width)
            .ok_or_else(|| PyValueError::new_err("forced width must be greater than zero"))?;
        Ok(Self {
            inner: RCellDiffOption::ForcedWidth(width),
        })
    }

    /// Name of the variant: `"none"`, `"skip"`, `"always_update"` or
    /// `"forced_width"`.
    #[getter]
    pub fn variant(&self) -> &'static str {
        variant_name(self.inner)
    }

    /// The forced width, or `None` for every other variant.
    #[getter]
    pub fn width(&self) -> Option<u16> {
        match self.inner {
            RCellDiffOption::ForcedWidth(width) => Some(width.get()),
            _ => None,
        }
    }

    fn __eq__(&self, other: &CellDiffOption) -> bool {
        self.inner == other.inner
    }

    fn __repr__(&self) -> String {
        match self.inner {
            RCellDiffOption::ForcedWidth(width) => {
                format!("CellDiffOption.forced_width({})", width.get())
            }
            other => format!("CellDiffOption.{}", variant_name(other)),
        }
    }
}

/// Variant name for `CellDiffOption` (also used by `__repr__`).
fn variant_name(option: RCellDiffOption) -> &'static str {
    match option {
        RCellDiffOption::None => "none",
        RCellDiffOption::Skip => "skip",
        RCellDiffOption::AlwaysUpdate => "always_update",
        RCellDiffOption::ForcedWidth(_) => "forced_width",
    }
}

// ─── BufferCell ───────────────────────────────────────────────────────────────

/// A single styled cell in a [`Buffer`] (ratatui's `buffer::Cell`).
///
/// Values returned by `Buffer.cell`, `Buffer.get`, `Buffer.get_mut` and
/// `Buffer.content` are detached copies: mutate the copy in place with the
/// setters, then write it back with `Buffer.set_cell`, or use
/// `Buffer.edit_cell` to apply an edit automatically.
///
/// ```python
/// from pytatui import Buffer, BufferCell, Color, Rect
///
/// buf = Buffer(Rect(0, 0, 10, 1))
/// cell = BufferCell("A")
/// cell.set_fg(Color.red())
/// buf.set_cell(0, 0, cell)
/// ```
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Debug)]
pub struct BufferCell {
    pub(crate) inner: RCell,
}

#[pymethods]
impl BufferCell {
    /// Create an empty cell, or a cell with an explicitly set symbol.
    ///
    /// An empty cell displays as a space but accepts a first merged symbol;
    /// an explicit `" "` behaves differently with exact and fuzzy merges.
    #[new]
    #[pyo3(signature = (symbol=None))]
    pub fn new(symbol: Option<&str>) -> Self {
        let mut inner = RCell::default();
        if let Some(symbol) = symbol {
            inner.set_symbol(symbol);
        }
        Self { inner }
    }

    /// The grapheme displayed in this cell (`" "` when unset).
    #[getter]
    pub fn symbol(&self) -> String {
        self.inner.symbol().to_string()
    }

    /// Set the displayed symbol (may be a multi-column grapheme cluster).
    pub fn set_symbol<'py>(mut slf: PyRefMut<'py, Self>, symbol: &str) -> PyRefMut<'py, Self> {
        slf.inner.set_symbol(symbol);
        slf
    }

    /// Merge `symbol` into the current symbol using the box-drawing merge
    /// strategy.
    ///
    /// `strategy` is either a `MergeStrategy` value or its name as a string
    /// (`"replace"`, `"exact"` or `"fuzzy"`); it defaults to
    /// `MergeStrategy.Replace`.
    #[pyo3(signature = (symbol, strategy=None))]
    pub fn merge_symbol<'py>(
        mut slf: PyRefMut<'py, Self>,
        symbol: &str,
        strategy: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<PyRefMut<'py, Self>> {
        let strategy = match strategy {
            Some(strategy) => merge_strategy_from_py(strategy)?,
            None => RMergeStrategy::Replace,
        };
        slf.inner.merge_symbol(symbol, strategy);
        Ok(slf)
    }

    /// Set the symbol to a single character. Raises `ValueError` otherwise.
    pub fn set_char<'py>(mut slf: PyRefMut<'py, Self>, ch: &str) -> PyResult<PyRefMut<'py, Self>> {
        let mut chars = ch.chars();
        let Some(ch) = chars.next() else {
            return Err(PyValueError::new_err(
                "set_char expects exactly one character",
            ));
        };
        if chars.next().is_some() {
            return Err(PyValueError::new_err(
                "set_char expects exactly one character",
            ));
        }
        slf.inner.set_char(ch);
        Ok(slf)
    }

    /// Foreground colour.
    #[getter]
    pub fn fg(&self) -> Color {
        Color {
            inner: self.inner.fg,
        }
    }

    /// Set the foreground colour.
    pub fn set_fg<'py>(mut slf: PyRefMut<'py, Self>, color: &Color) -> PyRefMut<'py, Self> {
        slf.inner.set_fg(color.inner);
        slf
    }

    /// Background colour.
    #[getter]
    pub fn bg(&self) -> Color {
        Color {
            inner: self.inner.bg,
        }
    }

    /// Set the background colour.
    pub fn set_bg<'py>(mut slf: PyRefMut<'py, Self>, color: &Color) -> PyRefMut<'py, Self> {
        slf.inner.set_bg(color.inner);
        slf
    }

    /// Underline colour.
    #[getter]
    pub fn underline_color(&self) -> Color {
        Color {
            inner: self.inner.underline_color,
        }
    }

    /// Text modifiers (bold, italic, …).
    #[getter]
    pub fn modifier(&self) -> Modifier {
        Modifier {
            inner: self.inner.modifier,
        }
    }

    /// The cell's style (colours + modifiers).
    pub fn style(&self) -> Style {
        Style {
            inner: self.inner.style(),
        }
    }

    /// Apply a style: set colours that are defined and add/remove modifiers.
    pub fn set_style<'py>(mut slf: PyRefMut<'py, Self>, style: &Style) -> PyRefMut<'py, Self> {
        slf.inner.set_style(style.inner);
        slf
    }

    /// Whether this cell is flagged with the legacy `skip` flag.
    #[getter]
    #[allow(deprecated)]
    pub fn skip(&self) -> bool {
        self.inner.skip
    }

    /// Set the legacy `skip` flag (prefer `set_diff_option` with
    /// `CellDiffOption.skip()`).
    #[allow(deprecated)]
    pub fn set_skip(mut slf: PyRefMut<'_, Self>, skip: bool) -> PyRefMut<'_, Self> {
        slf.inner.set_skip(skip);
        slf
    }

    /// How this cell participates in diffing.
    #[getter]
    pub fn diff_option(&self) -> CellDiffOption {
        CellDiffOption {
            inner: self.inner.diff_option,
        }
    }

    /// Set how this cell participates in diffing.
    pub fn set_diff_option<'py>(
        mut slf: PyRefMut<'py, Self>,
        option: &CellDiffOption,
    ) -> PyRefMut<'py, Self> {
        slf.inner.set_diff_option(option.inner);
        slf
    }

    /// Effective terminal width, including a forced diff width when present.
    pub fn cell_width(&self) -> u16 {
        let symbol = self.inner.symbol();
        if !matches!(self.inner.diff_option, RCellDiffOption::ForcedWidth(_))
            && symbol.len() == 1
            && symbol.as_bytes()[0].is_ascii_control()
        {
            // Avoid upstream's debug assertion for a low-level control symbol.
            return 1;
        }
        self.inner.cell_width()
    }

    /// Reset the cell to a blank, unstyled state.
    pub fn reset(&mut self) {
        self.inner.reset();
    }

    fn __eq__(&self, other: &BufferCell) -> bool {
        self.inner == other.inner
    }

    fn __repr__(&self) -> String {
        format!("BufferCell(symbol={:?})", self.inner.symbol())
    }
}

// ─── Buffer ───────────────────────────────────────────────────────────────────

/// An in-memory grid of styled cells used as ratatui's render target.
///
/// Direct manipulation is rarely needed from Python — the `Frame` exposes
/// `render_widget` which writes into the buffer automatically.
///
/// ```python
/// from pytatui import Buffer, Rect
///
/// buf = Buffer(Rect(0, 0, 80, 24))
/// buf.set_string(0, 0, "Hello!", None)
/// content = buf.get_string(0, 0, 6)
/// ```
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone)]
pub struct Buffer {
    pub(crate) inner: RBuffer,
}

#[pymethods]
impl Buffer {
    /// Create a new blank buffer filling the given area.
    #[new]
    pub fn new(area: &Rect) -> Self {
        Self {
            inner: RBuffer::empty(area.inner),
        }
    }

    /// Create a blank buffer covering `area` (same as `Buffer(area)`).
    #[staticmethod]
    pub fn empty(area: &Rect) -> Self {
        Self {
            inner: RBuffer::empty(area.inner),
        }
    }

    /// Create a buffer filled with a symbol or a complete `BufferCell`.
    ///
    /// The legacy `symbol` argument accepts either a string or a `BufferCell`;
    /// a cell may alternatively be passed with the keyword `cell`.
    #[staticmethod]
    #[pyo3(signature = (area, symbol=None, *, cell=None))]
    pub fn filled(
        area: &Rect,
        symbol: Option<&Bound<'_, PyAny>>,
        cell: Option<&BufferCell>,
    ) -> PyResult<Self> {
        let fill = if let Some(cell) = cell {
            if symbol.is_some() {
                return Err(PyTypeError::new_err("pass either symbol or cell, not both"));
            }
            cell.inner.clone()
        } else if let Some(symbol) = symbol {
            if let Ok(cell) = symbol.extract::<PyRef<'_, BufferCell>>() {
                cell.inner.clone()
            } else if let Ok(symbol) = symbol.extract::<&str>() {
                let mut cell = RCell::default();
                cell.set_symbol(symbol);
                cell
            } else {
                return Err(PyTypeError::new_err("symbol must be a str or BufferCell"));
            }
        } else {
            let mut cell = RCell::default();
            cell.set_symbol(" ");
            cell
        };
        Ok(Self {
            inner: RBuffer::filled(area.inner, fill),
        })
    }

    /// Build a buffer from an iterable of lines (`str`, `Line` or `list[Span]`).
    ///
    /// Two call forms are supported:
    ///
    /// - `Buffer.with_lines(lines)` — the area is computed from ratatui's
    ///   per-grapheme cell widths, excluding control characters.
    /// - `Buffer.with_lines(area, lines)` — the lines are laid out from the top
    ///   left of `area`, truncated to its width and height.
    ///
    /// These cell widths may differ from `Span.width()` and `Line.width()`,
    /// which report Unicode string widths. Ratatui widget layout and actual
    /// terminal rendering may differ from these buffer-write measurements.
    /// Auto-sized widths or heights over 65535 raise `ValueError`.
    #[staticmethod]
    #[pyo3(signature = (first, second=None))]
    pub fn with_lines(
        first: &Bound<'_, PyAny>,
        second: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<Self> {
        let (area, lines_obj) = if first.is_instance_of::<Rect>() {
            let rect = first.extract::<PyRef<'_, Rect>>()?;
            let lines = second.ok_or_else(|| {
                PyTypeError::new_err("Buffer.with_lines(area, lines) requires an iterable of lines")
            })?;
            (Some(rect.inner), lines)
        } else {
            if second.is_some() {
                return Err(PyTypeError::new_err(
                    "Buffer.with_lines(lines) takes a single iterable; pass a Rect first to size the buffer",
                ));
            }
            (None, first)
        };

        let lines = lines_from_py(lines_obj)?;
        let area = match area {
            Some(area) => area,
            None => {
                let width = lines.iter().map(rendered_line_width).max().unwrap_or(0);
                let width = u16::try_from(width)
                    .map_err(|_| PyValueError::new_err("line is too wide for a buffer"))?;
                let height = u16::try_from(lines.len())
                    .map_err(|_| PyValueError::new_err("too many lines for a buffer"))?;
                RRect::new(0, 0, width, height)
            }
        };

        let mut inner = RBuffer::empty(area);
        for (y, line) in lines.iter().enumerate() {
            let Ok(offset) = u16::try_from(y) else {
                break;
            };
            if offset >= area.height {
                break;
            }
            inner.set_line(area.x, area.y + offset, line, area.width);
        }
        Ok(Self { inner })
    }

    /// The area this buffer covers.
    #[getter]
    pub fn area(&self) -> Rect {
        Rect {
            inner: self.inner.area,
        }
    }

    /// All cells of the buffer, row-major, as detached [`BufferCell`] copies.
    pub fn content(&self) -> Vec<BufferCell> {
        self.inner
            .content
            .iter()
            .map(|cell| BufferCell {
                inner: cell.clone(),
            })
            .collect()
    }

    /// The cell at `(x, y)`, or `None` when the coordinates are outside the
    /// buffer area.
    pub fn cell(&self, x: u16, y: u16) -> Option<BufferCell> {
        self.inner.cell((x, y)).map(|cell| BufferCell {
            inner: cell.clone(),
        })
    }

    /// The cell at `(x, y)` as an editable copy, or `None` when outside the
    /// buffer area.
    ///
    /// The returned value is detached; write it back with `set_cell`.
    pub fn cell_mut(&mut self, x: u16, y: u16) -> Option<BufferCell> {
        self.inner.cell_mut((x, y)).map(|cell| BufferCell {
            inner: cell.clone(),
        })
    }

    /// Like `cell`, but raises `IndexError` when `(x, y)` is outside the area.
    pub fn get(&self, x: u16, y: u16) -> PyResult<BufferCell> {
        self.inner
            .cell((x, y))
            .map(|cell| BufferCell {
                inner: cell.clone(),
            })
            .ok_or_else(|| {
                PyIndexError::new_err(format!(
                    "cell ({x}, {y}) is outside of buffer area {:?}",
                    self.inner.area
                ))
            })
    }

    /// Like `get`, returning an editable copy. Write it back with `set_cell`.
    pub fn get_mut(&mut self, x: u16, y: u16) -> PyResult<BufferCell> {
        self.inner
            .cell_mut((x, y))
            .map(|cell| BufferCell {
                inner: cell.clone(),
            })
            .ok_or_else(|| {
                PyIndexError::new_err(format!(
                    "cell ({x}, {y}) is outside of buffer area {:?}",
                    self.inner.area
                ))
            })
    }

    /// Write `cell` at `(x, y)`. Raises `IndexError` when outside the area.
    pub fn set_cell(&mut self, x: u16, y: u16, cell: &BufferCell) -> PyResult<()> {
        let area = self.inner.area;
        let target = self.inner.cell_mut((x, y)).ok_or_else(|| {
            PyIndexError::new_err(format!(
                "cell ({x}, {y}) is outside of buffer area {area:?}"
            ))
        })?;
        *target = cell.inner.clone();
        Ok(())
    }

    /// Edit a detached cell and copy it back only if `edit(cell)` succeeds.
    ///
    /// The callback cannot access this buffer while it is being edited, and
    /// retained references to the cell remain detached after the call.
    pub fn edit_cell(
        &mut self,
        py: Python<'_>,
        x: u16,
        y: u16,
        edit: &Bound<'_, PyAny>,
    ) -> PyResult<()> {
        let cell = Py::new(py, self.get(x, y)?)?;
        edit.call1((cell.clone_ref(py),))?;
        let updated = cell.try_borrow(py)?;
        self.set_cell(x, y, &updated)
    }

    /// The flat content index of the cell at `(x, y)`.
    ///
    /// Raises `IndexError` when the coordinates are outside the buffer, instead
    /// of panicking like the Rust method does.
    pub fn index_of(&self, x: u16, y: u16) -> PyResult<usize> {
        if !area_contains(self.inner.area, x, y) {
            return Err(PyIndexError::new_err(format!(
                "index ({x}, {y}) is outside of buffer area {:?}",
                self.inner.area
            )));
        }
        Ok(self.inner.index_of(x, y))
    }

    /// The global `(x, y)` coordinates of the flat content index `index`.
    ///
    /// Raises `IndexError` when `index` is outside the buffer content.
    pub fn pos_of(&self, index: usize) -> PyResult<(u16, u16)> {
        if index >= self.inner.content.len() {
            return Err(PyIndexError::new_err(format!(
                "index {index} is outside of buffer content (length {})",
                self.inner.content.len()
            )));
        }
        Ok(self.inner.pos_of(index))
    }

    /// Write a plain string at `(x, y)` using an optional style.
    #[pyo3(signature = (x, y, text, style=None))]
    pub fn set_string(
        &mut self,
        x: u16,
        y: u16,
        text: &str,
        style: Option<&Style>,
    ) -> PyResult<()> {
        ensure_write_origin(self.inner.area, x, y)?;
        let s = style.map(|st| st.inner).unwrap_or_default();
        self.inner.set_string(x, y, text, s);
        Ok(())
    }

    /// Write at most `width` columns of `text` at `(x, y)`.
    ///
    /// Returns the coordinates just past the last written grapheme.
    #[pyo3(signature = (x, y, text, width, style=None))]
    pub fn set_stringn(
        &mut self,
        x: u16,
        y: u16,
        text: &str,
        width: usize,
        style: Option<&Style>,
    ) -> PyResult<(u16, u16)> {
        ensure_write_origin(self.inner.area, x, y)?;
        let style = style.map(|st| st.inner).unwrap_or_default();
        Ok(self.inner.set_stringn(x, y, text, width, style))
    }

    /// Write a styled span at `(x, y)`, returning the end coordinates.
    ///
    /// `max_width` defaults to the remaining width of the buffer row.
    #[pyo3(signature = (x, y, span, max_width=None))]
    pub fn set_span(
        &mut self,
        x: u16,
        y: u16,
        span: &Span,
        max_width: Option<u16>,
    ) -> PyResult<(u16, u16)> {
        ensure_write_origin(self.inner.area, x, y)?;
        let rspan = span.to_ratatui();
        let max_width = max_width.unwrap_or_else(|| self.inner.area.right().saturating_sub(x));
        Ok(self.inner.set_span(x, y, &rspan, max_width))
    }

    /// Write a line at `(x, y)`.
    ///
    /// `line` may be a `str`, a `Line`, or a list of `Span`. `max_width`
    /// defaults to the remaining width of the buffer row.
    ///
    /// Returns the coordinates just past the last written grapheme.
    #[pyo3(signature = (x, y, line, max_width=None))]
    pub fn set_line(
        &mut self,
        x: u16,
        y: u16,
        line: &Bound<'_, PyAny>,
        max_width: Option<u16>,
    ) -> PyResult<(u16, u16)> {
        let line = line_from_py(line)?;
        ensure_write_origin(self.inner.area, x, y)?;
        let max_width = max_width.unwrap_or_else(|| self.inner.area.right().saturating_sub(x));
        Ok(self.inner.set_line(x, y, &line, max_width))
    }

    /// Apply `style` to every cell in `area` (clipped to the buffer).
    pub fn set_style(&mut self, area: &Rect, style: &Style) {
        self.inner.set_style(area.inner, style.inner);
    }

    /// Resize the buffer so its area becomes `area`.
    pub fn resize(&mut self, area: &Rect) {
        self.inner.resize(area.inner);
    }

    /// Read the text content of `width` cells starting at `(x, y)`.
    /// Read `width` symbols starting at `(x, y)`.
    ///
    /// Raises `IndexError` when the requested range is outside the buffer
    /// instead of panicking upstream.
    pub fn get_string(&self, x: u16, y: u16, width: u16) -> PyResult<String> {
        let area = self.inner.area;
        let end_x = u32::from(x) + u32::from(width);
        if !area_contains(area, x, y) || end_x > u32::from(area.right()) {
            return Err(PyIndexError::new_err(format!(
                "range ({x}, {y}, width={width}) is outside buffer area {area:?}"
            )));
        }
        Ok((x..x + width)
            .map(|cx| {
                let idx = self.inner.index_of(cx, y);
                self.inner.content[idx].symbol().to_string()
            })
            .collect())
    }

    /// Reset all cells to blank.
    pub fn reset(&mut self) {
        self.inner.reset();
    }

    /// Merge `other` into `self` (all overlapping cells, including blanks, overwrite).
    pub fn merge(&mut self, other: &Buffer) {
        self.inner.merge(&other.inner);
    }

    /// Collect the cells that changed between `self` and `other`.
    ///
    /// Both buffers must share the same `x`, `y` and `width`; otherwise a
    /// `ValueError` is raised.
    pub fn diff(&self, other: &Buffer) -> PyResult<BufferDiff> {
        BufferDiff::new(self, other)
    }

    fn __repr__(&self) -> String {
        format!("Buffer(area={:?})", self.inner.area)
    }
}

// ─── BufferDiff ───────────────────────────────────────────────────────────────

/// The changed cells between two [`Buffer`]s.
///
/// Ratatui's `BufferDiff` is a borrowing iterator; this binding materialises it
/// eagerly so it can be inspected and iterated safely from Python.
///
/// ```python
/// from pytatui import Buffer, Rect
///
/// prev = Buffer(Rect(0, 0, 5, 1))
/// next = Buffer.filled(Rect(0, 0, 5, 1), "a")
/// diff = prev.diff(next)
/// for x, y, cell in diff:
///     print(x, y, cell.symbol)
/// ```
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Debug)]
pub struct BufferDiff {
    prev: RBuffer,
    next: RBuffer,
    area: RRect,
    changes: Vec<(u16, u16, RCell)>,
}

#[pymethods]
impl BufferDiff {
    /// Diff `prev` against `next`.
    ///
    /// Both buffers must share the same `x`, `y` and `width`; otherwise a
    /// `ValueError` is raised.
    #[new]
    pub fn new(prev: &Buffer, next: &Buffer) -> PyResult<Self> {
        let prev_area = prev.inner.area;
        let next_area = next.inner.area;
        if prev_area.x != next_area.x
            || prev_area.y != next_area.y
            || prev_area.width != next_area.width
        {
            return Err(PyValueError::new_err(format!(
                "buffer areas must have the same x, y and width: prev={prev_area:?}, next={next_area:?}"
            )));
        }
        let mut area = prev_area;
        area.height = prev_area.height.min(next_area.height);
        let changes = prev
            .inner
            .diff_iter(&next.inner)
            .map(|(x, y, cell)| (x, y, cell.clone()))
            .collect();
        Ok(Self {
            prev: prev.inner.clone(),
            next: next.inner.clone(),
            area,
            changes,
        })
    }

    /// The diffed area (the union width, minimum height).
    #[getter]
    pub fn area(&self) -> Rect {
        Rect { inner: self.area }
    }

    /// The previous buffer.
    #[getter]
    pub fn prev_buffer(&self) -> Buffer {
        Buffer {
            inner: self.prev.clone(),
        }
    }

    /// The next (current) buffer.
    #[getter]
    pub fn next_buffer(&self) -> Buffer {
        Buffer {
            inner: self.next.clone(),
        }
    }

    /// The changed cells as `(x, y, BufferCell)` tuples.
    pub fn changed_cells(&self) -> Vec<(u16, u16, BufferCell)> {
        self.changes
            .iter()
            .map(|(x, y, cell)| {
                (
                    *x,
                    *y,
                    BufferCell {
                        inner: cell.clone(),
                    },
                )
            })
            .collect()
    }

    /// `True` when no cell changed.
    pub fn is_empty(&self) -> bool {
        self.changes.is_empty()
    }

    fn __len__(&self) -> usize {
        self.changes.len()
    }

    fn __iter__(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        let list = PyList::new(py, self.changed_cells())?;
        Ok(list.call_method0("__iter__")?.unbind())
    }

    fn __repr__(&self) -> String {
        format!(
            "BufferDiff(area={:?}, changed={})",
            self.area,
            self.changes.len()
        )
    }
}

// ─── Module registration ──────────────────────────────────────────────────────

pub fn register_buffer(_py: Python<'_>, m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<Buffer>()?;
    m.add_class::<BufferCell>()?;
    m.add_class::<BufferDiff>()?;
    m.add_class::<CellDiffOption>()?;
    Ok(())
}
