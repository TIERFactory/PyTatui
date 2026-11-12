// src/widgets/table.rs
//! Python bindings for `Table`, `Row`, `Cell`, and `TableState`.
//!
//! ratatui 0.30 breaking changes:
//! - `Row::height()` is now `Row::height_with_margin()` for rows taller than 1.
//!   The plain `Row::new(cells)` / `.height(n)` builder still exists; no change needed.
//! - `Table::column_spacing()` renamed to `Table::column_spacing()` (unchanged).
//! - All types remain in `ratatui::widgets`.

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use ratatui::Frame as RFrame;
use ratatui::layout::Constraint as RConstraint;
use ratatui::layout::Rect as RRect;
use ratatui::widgets::{
    Cell as RCell, HighlightSpacing as RHighlightSpacing, Row as RRow, Table as RTable,
    TableState as RTableState,
};

use crate::layout::Constraint;
use crate::layout::Flex;
use crate::style::Style;
use crate::text::Text;
use crate::widgets::block::Block;

// ─── HighlightSpacing ────────────────────────────────────────────────────────

/// When to allocate the column reserved for the highlight symbol.
///
/// Shared by `Table` and `List` (`Table::highlight_spacing`,
/// `List::highlight_spacing`).
///
/// ```python
/// from pytatui import HighlightSpacing
///
/// HighlightSpacing.Always.should_add(False)   # True
/// HighlightSpacing.WhenSelected.should_add(False)  # False
/// HighlightSpacing.Never.should_add(True)     # False
/// ```
#[pyclass(module = "pytatui", eq, eq_int, from_py_object)]
#[derive(Clone, Debug, PartialEq)]
pub enum HighlightSpacing {
    /// Always reserve the selection-symbol column.
    Always,
    /// Only reserve the column while something is selected (upstream default).
    WhenSelected,
    /// Never reserve the column; the highlight symbol is not drawn.
    Never,
}

impl HighlightSpacing {
    /// Convert to the upstream value.
    ///
    /// Note: upstream `HighlightSpacing::should_add` is `pub(crate)` in
    /// ratatui-widgets 0.3.2, so the same logic is reimplemented here.
    pub(crate) fn to_ratatui(&self) -> RHighlightSpacing {
        match self {
            HighlightSpacing::Always => RHighlightSpacing::Always,
            HighlightSpacing::WhenSelected => RHighlightSpacing::WhenSelected,
            HighlightSpacing::Never => RHighlightSpacing::Never,
        }
    }
}

#[pymethods]
impl HighlightSpacing {
    /// Whether the selection column should be allocated.
    ///
    /// `has_selection` is True when a row (table) or item (list) is selected.
    pub fn should_add(&self, has_selection: bool) -> bool {
        match self {
            HighlightSpacing::Always => true,
            HighlightSpacing::WhenSelected => has_selection,
            HighlightSpacing::Never => false,
        }
    }

    fn __repr__(&self) -> String {
        format!("HighlightSpacing.{:?}", self)
    }
}

// ─── Cell ─────────────────────────────────────────────────────────────────────

/// A single styled cell in a table row.
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Debug)]
pub struct Cell {
    text: Text,
    style: Option<Style>,
    column_span: u16,
}

impl Cell {
    pub(crate) fn to_ratatui(&self) -> RCell<'static> {
        let mut c = RCell::new(self.text.to_ratatui()).column_span(self.column_span);
        if let Some(ref s) = self.style {
            c = c.style(s.inner);
        }
        c
    }
}

#[pymethods]
impl Cell {
    #[new]
    #[pyo3(signature = (text, style=None))]
    pub fn new(text: &str, style: Option<&Style>) -> Self {
        Self {
            text: Text::from_string(text),
            style: style.cloned(),
            column_span: 1,
        }
    }
    pub fn style(&self, style: &Style) -> Cell {
        let mut c = self.clone();
        c.style = Some(style.clone());
        c
    }

    /// Replace the cell content (`Cell::content`).
    ///
    /// Upstream accepts anything convertible into `Text`; from Python pass either
    /// a `Text` or a `str`. Returns a new cell, the receiver is unchanged.
    pub fn content(&self, content: &Bound<'_, PyAny>) -> PyResult<Cell> {
        let text = if let Ok(text) = content.extract::<PyRef<Text>>() {
            (*text).clone()
        } else if let Ok(text) = content.extract::<String>() {
            Text::from_string(&text)
        } else {
            return Err(PyValueError::new_err("content must be a str or a Text"));
        };
        let mut c = self.clone();
        c.text = text;
        Ok(c)
    }

    /// Number of table columns this cell spans (`Cell::column_span`).
    ///
    /// Defaults to `1`. Cells spanning more than one column swallow the space of
    /// the columns they cover plus the gaps between them.
    pub fn column_span(&self, column_span: u16) -> Cell {
        let mut c = self.clone();
        c.column_span = column_span;
        c
    }

    fn __repr__(&self) -> String {
        format!(
            "Cell(width={}, column_span={})",
            self.text.width(),
            self.column_span
        )
    }
}

// ─── Row ──────────────────────────────────────────────────────────────────────

/// A row of cells in a table.
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Debug)]
pub struct Row {
    cells: Vec<Cell>,
    style: Option<Style>,
    height: u16,
    top_margin: u16,
    bottom_margin: u16,
}

impl Row {
    pub(crate) fn to_ratatui(&self) -> RRow<'static> {
        let cells: Vec<RCell<'static>> = self.cells.iter().map(|c| c.to_ratatui()).collect();
        let mut row = RRow::new(cells)
            .height(self.height)
            .top_margin(self.top_margin)
            .bottom_margin(self.bottom_margin);
        if let Some(ref s) = self.style {
            row = row.style(s.inner);
        }
        row
    }
}

#[pymethods]
impl Row {
    #[new]
    pub fn new(cells: Vec<PyRef<Cell>>) -> Self {
        Self {
            cells: cells.iter().map(|c| (**c).clone()).collect(),
            style: None,
            height: 1,
            top_margin: 0,
            bottom_margin: 0,
        }
    }
    #[staticmethod]
    pub fn from_strings(texts: Vec<String>) -> Row {
        Row {
            cells: texts.iter().map(|t| Cell::new(t, None)).collect(),
            style: None,
            height: 1,
            top_margin: 0,
            bottom_margin: 0,
        }
    }
    pub fn style(&self, style: &Style) -> Row {
        let mut r = self.clone();
        r.style = Some(style.clone());
        r
    }
    pub fn height(&self, height: u16) -> Row {
        let mut r = self.clone();
        r.height = height;
        r
    }

    /// Replace the cells of the row (`Row::cells`).
    ///
    /// Upstream `cells` consumes `self`; the Python binding returns a new row and
    /// leaves the receiver unchanged.
    pub fn cells(&self, cells: Vec<PyRef<Cell>>) -> Row {
        let mut r = self.clone();
        r.cells = cells.iter().map(|c| (**c).clone()).collect();
        r
    }

    /// Blank lines inserted before the row (`Row::top_margin`). Default `0`.
    pub fn top_margin(&self, margin: u16) -> Row {
        let mut r = self.clone();
        r.top_margin = margin;
        r
    }

    /// Blank lines inserted after the row (`Row::bottom_margin`). Default `0`.
    pub fn bottom_margin(&self, margin: u16) -> Row {
        let mut r = self.clone();
        r.bottom_margin = margin;
        r
    }

    /// Total height of the row including both margins
    /// (`Row::height_with_margin`).
    pub fn height_with_margin(&self) -> u16 {
        self.height
            .saturating_add(self.top_margin)
            .saturating_add(self.bottom_margin)
    }

    fn __repr__(&self) -> String {
        format!(
            "Row(cells={}, height_with_margin={})",
            self.cells.len(),
            self.height_with_margin()
        )
    }
}

// ─── TableState ───────────────────────────────────────────────────────────────

/// Mutable selection state for a `Table`.
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Debug)]
pub struct TableState {
    pub(crate) inner: RTableState,
}

#[pymethods]
impl TableState {
    #[new]
    pub fn new() -> Self {
        Self {
            inner: RTableState::default(),
        }
    }

    #[pyo3(signature = (index=None))]
    pub fn select(&mut self, index: Option<usize>) {
        self.inner.select(index);
    }

    pub fn select_next(&mut self) {
        self.inner.select_next();
    }
    pub fn select_previous(&mut self) {
        self.inner.select_previous();
    }
    pub fn select_first(&mut self) {
        self.inner.select_first();
    }
    pub fn select_last(&mut self) {
        self.inner.select_last();
    }

    #[getter]
    pub fn selected(&self) -> Option<usize> {
        self.inner.selected()
    }
    #[getter]
    pub fn offset(&self) -> usize {
        self.inner.offset()
    }

    /// Index of the selected column (`TableState::selected_column`).
    #[getter]
    pub fn selected_column(&self) -> Option<usize> {
        self.inner.selected_column()
    }

    /// Indexes of the selected cell as `(row, column)`, or `None`
    /// (`TableState::selected_cell`).
    #[getter]
    pub fn selected_cell(&self) -> Option<(usize, usize)> {
        self.inner.selected_cell()
    }

    /// Return a copy of this state with the row offset set
    /// (`TableState::with_offset`).
    ///
    /// Upstream `with_offset` consumes `self`; the Python binding mirrors that by
    /// returning a new state and leaving the receiver unchanged.
    pub fn with_offset(&self, offset: usize) -> TableState {
        let mut state = self.clone();
        state.inner = state.inner.with_offset(offset);
        state
    }

    /// Return a copy of this state with the selected row set
    /// (`TableState::with_selected`). Pass `None` to clear it.
    #[pyo3(signature = (index=None))]
    pub fn with_selected(&self, index: Option<usize>) -> TableState {
        let mut state = self.clone();
        state.inner = state.inner.with_selected(index);
        state
    }

    /// Return a copy of this state with the selected column set
    /// (`TableState::with_selected_column`). Pass `None` to clear it.
    #[pyo3(signature = (index=None))]
    pub fn with_selected_column(&self, index: Option<usize>) -> TableState {
        let mut state = self.clone();
        state.inner = state.inner.with_selected_column(index);
        state
    }

    /// Return a copy of this state with the selected cell set
    /// (`TableState::with_selected_cell`).
    ///
    /// Pass a `(row, column)` tuple, or `None` to clear both indexes.
    #[pyo3(signature = (indexes=None))]
    pub fn with_selected_cell(&self, indexes: Option<(usize, usize)>) -> TableState {
        let mut state = self.clone();
        state.inner = state.inner.with_selected_cell(indexes);
        state
    }

    /// Select a column, or clear the column selection with `None`
    /// (`TableState::select_column`).
    #[pyo3(signature = (index=None))]
    pub fn select_column(&mut self, index: Option<usize>) {
        self.inner.select_column(index);
    }

    /// Select a cell by `(row, column)` tuple, or clear it with `None`
    /// (`TableState::select_cell`).
    ///
    /// Clearing also resets the row offset to `0`.
    #[pyo3(signature = (indexes=None))]
    pub fn select_cell(&mut self, indexes: Option<(usize, usize)>) {
        self.inner.select_cell(indexes);
    }

    /// Select the next column or the first one (`TableState::select_next_column`).
    pub fn select_next_column(&mut self) {
        self.inner.select_next_column();
    }

    /// Select the previous column or the last one
    /// (`TableState::select_previous_column`).
    pub fn select_previous_column(&mut self) {
        self.inner.select_previous_column();
    }

    /// Select the first column (`TableState::select_first_column`).
    pub fn select_first_column(&mut self) {
        self.inner.select_first_column();
    }

    /// Select the last column (`TableState::select_last_column`).
    pub fn select_last_column(&mut self) {
        self.inner.select_last_column();
    }

    /// Scroll the selected row down by `amount` (`TableState::scroll_down_by`).
    pub fn scroll_down_by(&mut self, amount: u16) {
        self.inner.scroll_down_by(amount);
    }

    /// Scroll the selected row up by `amount` (`TableState::scroll_up_by`).
    pub fn scroll_up_by(&mut self, amount: u16) {
        self.inner.scroll_up_by(amount);
    }

    /// Scroll the selected column right by `amount`
    /// (`TableState::scroll_right_by`).
    pub fn scroll_right_by(&mut self, amount: u16) {
        self.inner.scroll_right_by(amount);
    }

    /// Scroll the selected column left by `amount`
    /// (`TableState::scroll_left_by`).
    pub fn scroll_left_by(&mut self, amount: u16) {
        self.inner.scroll_left_by(amount);
    }

    /// Set the selected row without resetting the offset
    /// (`TableState::selected_mut`).
    #[setter(selected)]
    pub fn set_selected(&mut self, selected: Option<usize>) {
        *self.inner.selected_mut() = selected;
    }

    /// Set the selected column (`TableState::selected_column_mut`).
    #[setter(selected_column)]
    pub fn set_selected_column(&mut self, selected: Option<usize>) {
        *self.inner.selected_column_mut() = selected;
    }

    /// Set the row offset directly (`TableState::offset_mut`).
    #[setter(offset)]
    pub fn set_offset(&mut self, offset: usize) {
        *self.inner.offset_mut() = offset;
    }

    fn __repr__(&self) -> String {
        format!(
            "TableState(selected={:?}, selected_column={:?})",
            self.inner.selected(),
            self.inner.selected_column()
        )
    }
}

// ─── Table ────────────────────────────────────────────────────────────────────

/// A scrollable table widget with row and column selection.
///
/// `column_widths`, `header`, and `footer` can be passed to the constructor
/// or set later with the builder methods of the same name.
///
/// ```python
/// from pytatui import Table, Row, Cell, Constraint, TableState, Block
///
/// rows = [
///     Row([Cell("Name"), Cell("Value")]),
///     Row([Cell("Alice"), Cell("42")]),
/// ]
/// table = Table(
///     rows,
///     column_widths=[Constraint.length(20), Constraint.fill(1)],
///     header=Row([Cell("Key"), Cell("Val")]),
/// ).block(Block().bordered().title("Data"))
///
/// state = TableState()
/// state.select(0)
/// # render with frame.render_stateful_table(table, area, state)
/// ```
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Debug)]
pub struct Table {
    rows: Vec<Row>,
    header: Option<Row>,
    footer: Option<Row>,
    block: Option<Block>,
    column_widths: Vec<Constraint>,
    style: Option<Style>,
    highlight_style: Option<Style>,
    column_highlight_style: Option<Style>,
    cell_highlight_style: Option<Style>,
    highlight_symbol: Option<String>,
    column_spacing: u16,
    highlight_spacing: Option<HighlightSpacing>,
    flex: Flex,
}

impl Table {
    pub(crate) fn to_ratatui(&self) -> RTable<'_> {
        let rows: Vec<RRow<'static>> = self.rows.iter().map(|r| r.to_ratatui()).collect();
        let widths: Vec<RConstraint> = self.column_widths.iter().map(|c| c.inner).collect();
        let mut table = RTable::new(rows, widths).column_spacing(self.column_spacing);

        if let Some(ref h) = self.header {
            table = table.header(h.to_ratatui());
        }
        if let Some(ref f) = self.footer {
            table = table.footer(f.to_ratatui());
        }
        if let Some(ref b) = self.block {
            table = table.block(b.to_ratatui());
        }
        if let Some(ref s) = self.style {
            table = table.style(s.inner);
        }
        if let Some(ref s) = self.highlight_style {
            table = table.row_highlight_style(s.inner);
        }
        if let Some(ref s) = self.column_highlight_style {
            table = table.column_highlight_style(s.inner);
        }
        if let Some(ref s) = self.cell_highlight_style {
            table = table.cell_highlight_style(s.inner);
        }
        if let Some(ref sym) = self.highlight_symbol {
            table = table.highlight_symbol(sym.as_str());
        }
        // Preserve the historic PyTatui behaviour (symbol implies always-allocated
        // spacing) unless the user configured the spacing explicitly.
        if let Some(ref spacing) = self.highlight_spacing {
            table = table.highlight_spacing(spacing.to_ratatui());
        } else if self.highlight_symbol.is_some() {
            table = table.highlight_spacing(RHighlightSpacing::Always);
        }
        table = table.flex(self.flex.to_ratatui());
        table
    }
}

impl Table {
    pub(crate) fn render_raw(&self, frame: &mut RFrame<'_>, area: RRect) -> PyResult<()> {
        frame.render_widget(self.to_ratatui(), area);
        Ok(())
    }
}

#[pymethods]
impl Table {
    #[new]
    #[pyo3(signature = (rows, column_widths=None, header=None, footer=None))]
    pub fn new(
        rows: Vec<PyRef<Row>>,
        column_widths: Option<Vec<PyRef<Constraint>>>,
        header: Option<PyRef<Row>>,
        footer: Option<PyRef<Row>>,
    ) -> Self {
        Self {
            rows: rows.iter().map(|r| (**r).clone()).collect(),
            header: header.as_ref().map(|r| (**r).clone()),
            footer: footer.as_ref().map(|r| (**r).clone()),
            block: None,
            column_widths: column_widths
                .map(|w| w.iter().map(|c| (**c).clone()).collect())
                .unwrap_or_default(),
            style: None,
            highlight_style: None,
            column_highlight_style: None,
            cell_highlight_style: None,
            highlight_symbol: None,
            column_spacing: 1,
            highlight_spacing: None,
            flex: Flex::Start,
        }
    }

    pub fn header(&self, row: &Row) -> Table {
        let mut t = self.clone();
        t.header = Some(row.clone());
        t
    }
    pub fn footer(&self, row: &Row) -> Table {
        let mut t = self.clone();
        t.footer = Some(row.clone());
        t
    }
    pub fn block(&self, block: &Block) -> Table {
        let mut t = self.clone();
        t.block = Some(block.clone());
        t
    }
    pub fn column_widths(&self, widths: Vec<PyRef<Constraint>>) -> Table {
        let mut t = self.clone();
        t.column_widths = widths.iter().map(|c| (**c).clone()).collect();
        t
    }
    pub fn style(&self, style: &Style) -> Table {
        let mut t = self.clone();
        t.style = Some(style.clone());
        t
    }
    pub fn highlight_style(&self, style: &Style) -> Table {
        let mut t = self.clone();
        t.highlight_style = Some(style.clone());
        t
    }
    pub fn highlight_symbol(&self, sym: &str) -> Table {
        let mut t = self.clone();
        t.highlight_symbol = Some(sym.to_string());
        t
    }
    pub fn column_spacing(&self, n: u16) -> Table {
        let mut t = self.clone();
        t.column_spacing = n;
        t
    }

    /// Replace the rows of the table (`Table::rows`).
    ///
    /// Upstream `rows` consumes `self`; the Python binding returns a new table and
    /// leaves the receiver unchanged. Column widths are **not** derived from the
    /// new rows — call `widths()` as well if needed.
    pub fn rows(&self, rows: Vec<PyRef<Row>>) -> Table {
        let mut t = self.clone();
        t.rows = rows.iter().map(|r| (**r).clone()).collect();
        t
    }

    /// Set the column width constraints (`Table::widths`).
    ///
    /// Alias of `column_widths()` using the upstream name. When empty, ratatui
    /// renders every column with an equal share of the available width.
    pub fn widths(&self, widths: Vec<PyRef<Constraint>>) -> Table {
        let mut t = self.clone();
        t.column_widths = widths.iter().map(|c| (**c).clone()).collect();
        t
    }

    /// Set the style of the selected row (`Table::row_highlight_style`).
    ///
    /// This is the non-deprecated upstream spelling of `highlight_style()`.
    pub fn row_highlight_style(&self, style: &Style) -> Table {
        let mut t = self.clone();
        t.highlight_style = Some(style.clone());
        t
    }

    /// Set the style of the selected column (`Table::column_highlight_style`).
    pub fn column_highlight_style(&self, style: &Style) -> Table {
        let mut t = self.clone();
        t.column_highlight_style = Some(style.clone());
        t
    }

    /// Set the style of the selected cell (`Table::cell_highlight_style`).
    pub fn cell_highlight_style(&self, style: &Style) -> Table {
        let mut t = self.clone();
        t.cell_highlight_style = Some(style.clone());
        t
    }

    /// Set when the highlight-symbol column is allocated
    /// (`Table::highlight_spacing`).
    ///
    /// `HighlightSpacing.Always` keeps the table from shifting when a row is
    /// selected, `WhenSelected` (upstream default) only reserves space while a
    /// row is selected, and `Never` never reserves any space.
    pub fn highlight_spacing(&self, spacing: &HighlightSpacing) -> Table {
        let mut t = self.clone();
        t.highlight_spacing = Some(spacing.clone());
        t
    }

    /// Set how extra horizontal space is distributed among the columns
    /// (`Table::flex`).
    ///
    /// Upstream default is `Flex.Start` (extra space left unused).
    pub fn flex(&self, flex: &Flex) -> Table {
        let mut t = self.clone();
        t.flex = flex.clone();
        t
    }

    fn __repr__(&self) -> String {
        format!("Table(rows={})", self.rows.len())
    }
}

pub fn register_table(_py: Python<'_>, m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<Cell>()?;
    m.add_class::<Row>()?;
    m.add_class::<TableState>()?;
    m.add_class::<Table>()?;
    m.add_class::<HighlightSpacing>()?;
    Ok(())
}
