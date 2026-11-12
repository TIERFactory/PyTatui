// src/widgets/list.rs
//! Python bindings for the `List` widget and `ListState`.
//!
//! ratatui 0.30 breaking change:
//! - `List::highlight_symbol()` now accepts `Into<Line>` instead of `&str`.
//!   A plain `&str` still satisfies `Into<Line<'_>>`, so no source change needed
//!   at the Rust call site, but we use `.to_string()` to keep 'static lifetime.

use pyo3::prelude::*;
use ratatui::Frame as RFrame;
use ratatui::layout::Rect as RRect;
use ratatui::text::Line as RLine;
use ratatui::widgets::{
    List as RList, ListDirection as RListDirection, ListItem as RListItem, ListState as RListState,
};

use crate::style::Style;
use crate::text::Text;
use crate::widgets::block::Block;
use crate::widgets::table::HighlightSpacing;

/// Direction in which the list scrolls.
#[pyclass(module = "pytatui", eq, eq_int, from_py_object)]
#[derive(Clone, Debug, PartialEq)]
pub enum ListDirection {
    TopToBottom,
    BottomToTop,
}

impl ListDirection {
    fn to_ratatui(&self) -> RListDirection {
        match self {
            ListDirection::TopToBottom => RListDirection::TopToBottom,
            ListDirection::BottomToTop => RListDirection::BottomToTop,
        }
    }
}

/// A single item in a `List`.
///
/// ```python
/// from pytatui import ListItem, Style, Color
///
/// item = ListItem("Server A", Style().fg(Color.green()))
/// ```
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Debug)]
pub struct ListItem {
    text: Text,
    style: Option<Style>,
}

impl ListItem {
    pub(crate) fn to_ratatui(&self) -> RListItem<'static> {
        let mut item = RListItem::new(self.text.to_ratatui());
        if let Some(ref s) = self.style {
            item = item.style(s.inner);
        }
        item
    }
}

#[pymethods]
impl ListItem {
    #[new]
    #[pyo3(signature = (text, style=None))]
    pub fn new(text: &str, style: Option<&Style>) -> Self {
        Self {
            text: Text::from_string(text),
            style: style.cloned(),
        }
    }

    #[staticmethod]
    pub fn from_text(text: &Text) -> ListItem {
        ListItem {
            text: text.clone(),
            style: None,
        }
    }

    pub fn style(&self, style: &Style) -> ListItem {
        let mut i = self.clone();
        i.style = Some(style.clone());
        i
    }

    /// Height of the item in lines (`ListItem::height` upstream).
    ///
    /// A single-line item has a height of `1`; each `\n` adds one line.
    pub fn height(&self) -> usize {
        self.text.height()
    }

    /// Width of the widest line of the item (`ListItem::width` upstream).
    pub fn width(&self) -> usize {
        self.text.width()
    }

    fn __repr__(&self) -> String {
        format!("ListItem(width={})", self.text.width())
    }
}

/// Mutable selection state for a `List`.
///
/// ```python
/// from pytatui import ListState
///
/// state = ListState()
/// state.select(2)     # select index 2
/// state.select_next() # move down
/// print(state.selected)
/// ```
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Debug)]
pub struct ListState {
    pub(crate) inner: RListState,
}

#[pymethods]
impl ListState {
    #[new]
    pub fn new() -> Self {
        Self {
            inner: RListState::default(),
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

    /// Scroll the selection down by `amount` items (`ListState::scroll_down_by`).
    ///
    /// The selection saturates at the last item.
    pub fn scroll_down_by(&mut self, amount: u16) {
        self.inner.scroll_down_by(amount);
    }

    /// Scroll the selection up by `amount` items (`ListState::scroll_up_by`).
    ///
    /// The selection saturates at the first item.
    pub fn scroll_up_by(&mut self, amount: u16) {
        self.inner.scroll_up_by(amount);
    }

    /// Return a copy of this state with the scroll offset set
    /// (`ListState::with_offset`).
    ///
    /// Upstream `with_offset` consumes `self`; the Python binding mirrors that by
    /// returning a new state and leaving the receiver unchanged.
    pub fn with_offset(&self, offset: usize) -> ListState {
        let mut state = self.clone();
        state.inner = state.inner.with_offset(offset);
        state
    }

    /// Return a copy of this state with the selected index set
    /// (`ListState::with_selected`).
    ///
    /// Pass `None` to clear the selection. Upstream `with_selected` consumes
    /// `self`; the receiver is left unchanged.
    #[pyo3(signature = (index=None))]
    pub fn with_selected(&self, index: Option<usize>) -> ListState {
        let mut state = self.clone();
        state.inner = state.inner.with_selected(index);
        state
    }

    #[getter]
    pub fn selected(&self) -> Option<usize> {
        self.inner.selected()
    }

    /// Set the selected index without touching the scroll offset
    /// (`ListState::selected_mut`).
    ///
    /// Unlike `select(None)` this does **not** reset the offset to `0`.
    #[setter(selected)]
    pub fn set_selected(&mut self, selected: Option<usize>) {
        *self.inner.selected_mut() = selected;
    }

    #[getter]
    pub fn offset(&self) -> usize {
        self.inner.offset()
    }

    /// Set the scroll offset directly (`ListState::offset_mut`).
    #[setter(offset)]
    pub fn set_offset(&mut self, offset: usize) {
        *self.inner.offset_mut() = offset;
    }

    fn __repr__(&self) -> String {
        format!("ListState(selected={:?})", self.inner.selected())
    }
}

/// A scrollable, selectable list of items.
///
/// ```python
/// from pytatui import List, ListItem, ListState, Style, Color, Block
///
/// items = [ListItem(f"Item {i}") for i in range(20)]
/// lst = (List(items)
///     .block(Block().bordered().title("Items"))
///     .highlight_style(Style().fg(Color.yellow()).bold())
///     .highlight_symbol("▶ "))
///
/// state = ListState()
/// state.select(0)
/// ```
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Debug)]
pub struct List {
    items: Vec<ListItem>,
    block: Option<Block>,
    style: Option<Style>,
    highlight_style: Option<Style>,
    highlight_symbol: Option<String>,
    direction: ListDirection,
    repeat_highlight_symbol: bool,
    highlight_spacing: Option<HighlightSpacing>,
    scroll_padding: usize,
}

impl List {
    pub(crate) fn to_ratatui(&self) -> RList<'_> {
        let items: Vec<RListItem<'static>> = self.items.iter().map(|i| i.to_ratatui()).collect();
        let mut lst = RList::new(items);

        if let Some(ref b) = self.block {
            lst = lst.block(b.to_ratatui());
        }
        if let Some(ref s) = self.style {
            lst = lst.style(s.inner);
        }
        if let Some(ref s) = self.highlight_style {
            lst = lst.highlight_style(s.inner);
        }
        if let Some(ref sym) = self.highlight_symbol {
            // ratatui 0.30: highlight_symbol() now takes Into<Line>.
            // RLine::from(&str) implements Into<Line>, and String → &str is cheap.
            lst = lst.highlight_symbol(RLine::from(sym.clone()));
        }
        lst = lst.direction(self.direction.to_ratatui());
        if self.repeat_highlight_symbol {
            lst = lst.repeat_highlight_symbol(true);
        }
        // Leave the upstream default (`WhenSelected`) in place unless configured.
        if let Some(ref spacing) = self.highlight_spacing {
            lst = lst.highlight_spacing(spacing.to_ratatui());
        }
        lst = lst.scroll_padding(self.scroll_padding);
        lst
    }
}

impl List {
    pub(crate) fn render_raw(&self, frame: &mut RFrame<'_>, area: RRect) -> PyResult<()> {
        frame.render_widget(self.to_ratatui(), area);
        Ok(())
    }
}

#[pymethods]
impl List {
    #[new]
    pub fn new(items: Vec<PyRef<ListItem>>) -> Self {
        Self {
            items: items.iter().map(|i| (**i).clone()).collect(),
            block: None,
            style: None,
            highlight_style: None,
            highlight_symbol: None,
            direction: ListDirection::TopToBottom,
            repeat_highlight_symbol: false,
            highlight_spacing: None,
            scroll_padding: 0,
        }
    }

    pub fn block(&self, block: &Block) -> List {
        let mut l = self.clone();
        l.block = Some(block.clone());
        l
    }
    pub fn style(&self, style: &Style) -> List {
        let mut l = self.clone();
        l.style = Some(style.clone());
        l
    }
    pub fn highlight_style(&self, style: &Style) -> List {
        let mut l = self.clone();
        l.highlight_style = Some(style.clone());
        l
    }
    pub fn highlight_symbol(&self, sym: &str) -> List {
        let mut l = self.clone();
        l.highlight_symbol = Some(sym.to_string());
        l
    }
    pub fn direction(&self, dir: &ListDirection) -> List {
        let mut l = self.clone();
        l.direction = dir.clone();
        l
    }
    pub fn repeat_highlight_symbol(&self, v: bool) -> List {
        let mut l = self.clone();
        l.repeat_highlight_symbol = v;
        l
    }

    /// Replace the items of the list (`List::items`).
    ///
    /// Upstream `items` consumes `self`; the Python binding returns a new list,
    /// leaving the receiver unchanged.
    pub fn items(&self, items: Vec<PyRef<ListItem>>) -> List {
        let mut l = self.clone();
        l.items = items.iter().map(|i| (**i).clone()).collect();
        l
    }

    /// Set when the highlight-symbol column is allocated
    /// (`List::highlight_spacing`).
    ///
    /// `HighlightSpacing.Always` keeps the list from shifting when the selection
    /// changes, `WhenSelected` (upstream default) only reserves space while an
    /// item is selected, and `Never` never reserves any space.
    pub fn highlight_spacing(&self, spacing: &HighlightSpacing) -> List {
        let mut l = self.clone();
        l.highlight_spacing = Some(spacing.clone());
        l
    }

    /// Keep `padding` items visible above and below the selected item
    /// (`List::scroll_padding`).
    pub fn scroll_padding(&self, padding: usize) -> List {
        let mut l = self.clone();
        l.scroll_padding = padding;
        l
    }

    /// Number of items in the list (`List::len`).
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// True when the list has no items (`List::is_empty`).
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    fn __repr__(&self) -> String {
        format!("List(items={})", self.items.len())
    }
}

pub fn register_list(_py: Python<'_>, m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<ListItem>()?;
    m.add_class::<ListState>()?;
    m.add_class::<List>()?;
    m.add_class::<ListDirection>()?;
    Ok(())
}
