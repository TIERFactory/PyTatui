//! Python bindings for the `Scrollbar` widget, its state and orientation enum.

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use ratatui::widgets::{
    Scrollbar as RScrollbar, ScrollbarOrientation as RScrollbarOrientation,
    ScrollbarState as RScrollbarState,
};

use crate::style::Style;
use crate::symbols::ScrollbarSet;
use crate::widgets::misc::ScrollDirection;

/// Orientation of a scrollbar.
#[pyclass(module = "pytatui", eq, eq_int, from_py_object)]
#[derive(Clone, Debug, PartialEq)]
pub enum ScrollbarOrientation {
    VerticalRight,
    VerticalLeft,
    HorizontalBottom,
    HorizontalTop,
}

impl ScrollbarOrientation {
    pub(crate) fn to_ratatui(&self) -> RScrollbarOrientation {
        match self {
            ScrollbarOrientation::VerticalRight => RScrollbarOrientation::VerticalRight,
            ScrollbarOrientation::VerticalLeft => RScrollbarOrientation::VerticalLeft,
            ScrollbarOrientation::HorizontalBottom => RScrollbarOrientation::HorizontalBottom,
            ScrollbarOrientation::HorizontalTop => RScrollbarOrientation::HorizontalTop,
        }
    }
}

#[pymethods]
impl ScrollbarOrientation {
    /// `True` for `VerticalRight` / `VerticalLeft`.
    pub fn is_vertical(&self) -> bool {
        self.to_ratatui().is_vertical()
    }

    /// `True` for `HorizontalBottom` / `HorizontalTop`.
    pub fn is_horizontal(&self) -> bool {
        self.to_ratatui().is_horizontal()
    }

    fn __repr__(&self) -> String {
        format!("ScrollbarOrientation.{self:?}")
    }

    fn __str__(&self) -> String {
        format!("{self:?}")
    }
}

/// Mutable scroll position state.
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Debug)]
pub struct ScrollbarState {
    pub(crate) inner: RScrollbarState,
}

#[pymethods]
impl ScrollbarState {
    #[new]
    pub fn new() -> Self {
        Self {
            inner: RScrollbarState::default(),
        }
    }

    /// Set the total length of the scrollable content (builder style).
    pub fn content_length(&self, n: usize) -> ScrollbarState {
        let mut s = self.clone();
        s.inner = s.inner.content_length(n);
        s
    }
    /// Set the scroll position (builder style — returns new state).
    pub fn position(&self, p: usize) -> ScrollbarState {
        let mut s = self.clone();
        s.inner = s.inner.position(p);
        s
    }
    /// Set the length of the content visible in the viewport (builder style).
    ///
    /// When left at the default `0`, the scrollbar uses the rendered track
    /// length instead.
    pub fn viewport_content_length(&self, n: usize) -> ScrollbarState {
        let mut s = self.clone();
        s.inner = s.inner.viewport_content_length(n);
        s
    }

    /// Decrement the position by one (never below zero).
    pub fn prev(&mut self) {
        self.inner.prev();
    }

    /// Increment the position by one (never past the content length).
    pub fn next(&mut self) {
        self.inner.next();
    }

    /// Scroll one step in the given direction.
    ///
    /// Accepts either a [`ScrollDirection`] (`Forward` / `Backward`) or an
    /// integer delta (positive scrolls forward, negative backward).
    pub fn scroll(&mut self, delta: &Bound<'_, PyAny>) -> PyResult<()> {
        if let Ok(direction) = delta.extract::<PyRef<ScrollDirection>>() {
            self.inner.scroll(direction.to_ratatui());
            return Ok(());
        }
        if let Ok(steps) = delta.extract::<i64>() {
            if steps >= 0 {
                for _ in 0..steps {
                    self.inner.next();
                }
            } else {
                for _ in 0..steps.unsigned_abs() {
                    self.inner.prev();
                }
            }
            return Ok(());
        }
        Err(PyValueError::new_err(
            "ScrollbarState.scroll() expects a ScrollDirection or an int delta",
        ))
    }

    /// Current scroll position.
    pub fn get_position(&self) -> usize {
        self.inner.get_position()
    }

    /// Legacy alias for [`next`](Self::next).
    pub fn scroll_next(&mut self) {
        self.inner.next();
    }
    /// Legacy alias for [`prev`](Self::prev).
    pub fn scroll_prev(&mut self) {
        self.inner.prev();
    }
    /// Jump to the start of the content.
    pub fn first(&mut self) {
        self.inner.first();
    }
    /// Jump to the end of the content.
    pub fn last(&mut self) {
        self.inner.last();
    }

    fn __repr__(&self) -> String {
        format!("ScrollbarState(pos={})", self.inner.get_position())
    }
}

/// A scroll indicator widget.
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Debug)]
pub struct Scrollbar {
    orientation: ScrollbarOrientation,
    symbol_set: Option<ScrollbarSet>,
    /// `None` means "keep the default"; `Some(None)` means "hide the part".
    track_symbol: Option<Option<String>>,
    begin_symbol: Option<Option<String>>,
    end_symbol: Option<Option<String>>,
    thumb_symbol: Option<String>,
    thumb_style: Option<Style>,
    track_style: Option<Style>,
    begin_style: Option<Style>,
    end_style: Option<Style>,
}

impl Scrollbar {
    fn reset_visible_symbols(&mut self) {
        self.thumb_symbol = None;
        for symbol in [
            &mut self.track_symbol,
            &mut self.begin_symbol,
            &mut self.end_symbol,
        ] {
            if matches!(&*symbol, Some(Some(_))) {
                *symbol = None;
            }
        }
    }

    pub(crate) fn to_ratatui(&self) -> RScrollbar<'_> {
        let mut s = RScrollbar::new(self.orientation.to_ratatui());
        if let Some(ref set) = self.symbol_set {
            s = s.symbols(set.to_ratatui());
        }
        if let Some(ref symbol) = self.thumb_symbol {
            s = s.thumb_symbol(symbol);
        }
        if let Some(ref symbol) = self.track_symbol {
            s = s.track_symbol(symbol.as_deref());
        }
        if let Some(ref symbol) = self.begin_symbol {
            s = s.begin_symbol(symbol.as_deref());
        }
        if let Some(ref symbol) = self.end_symbol {
            s = s.end_symbol(symbol.as_deref());
        }
        if let Some(ref st) = self.thumb_style {
            s = s.thumb_style(st.inner);
        }
        if let Some(ref st) = self.track_style {
            s = s.track_style(st.inner);
        }
        if let Some(ref st) = self.begin_style {
            s = s.begin_style(st.inner);
        }
        if let Some(ref st) = self.end_style {
            s = s.end_style(st.inner);
        }
        s
    }
}

#[pymethods]
impl Scrollbar {
    #[new]
    #[pyo3(signature = (orientation=None))]
    pub fn new(orientation: Option<&ScrollbarOrientation>) -> Self {
        Self {
            orientation: orientation
                .cloned()
                .unwrap_or(ScrollbarOrientation::VerticalRight),
            symbol_set: None,
            track_symbol: None,
            begin_symbol: None,
            end_symbol: None,
            thumb_symbol: None,
            thumb_style: None,
            track_style: None,
            begin_style: None,
            end_style: None,
        }
    }
    pub fn orientation(&self, o: &ScrollbarOrientation) -> Scrollbar {
        let mut s = self.clone();
        s.orientation = o.clone();
        s.symbol_set = None;
        s.reset_visible_symbols();
        s
    }
    /// Set the orientation and the symbols for every part at once.
    pub fn orientation_and_symbol(
        &self,
        o: &ScrollbarOrientation,
        symbols: &ScrollbarSet,
    ) -> Scrollbar {
        let mut s = self.clone();
        s.orientation = o.clone();
        s.symbol_set = Some(symbols.clone());
        s.reset_visible_symbols();
        s
    }
    /// Set the thumb symbol.
    pub fn thumb_symbol(&self, symbol: &str) -> Scrollbar {
        let mut s = self.clone();
        s.thumb_symbol = Some(symbol.to_string());
        s
    }
    /// Set the track symbol (`None` hides the track).
    #[pyo3(signature = (symbol=None))]
    pub fn track_symbol(&self, symbol: Option<&str>) -> Scrollbar {
        let mut s = self.clone();
        s.track_symbol = Some(symbol.map(ToString::to_string));
        s
    }
    /// Set the begin symbol (`None` hides it).
    #[pyo3(signature = (symbol=None))]
    pub fn begin_symbol(&self, symbol: Option<&str>) -> Scrollbar {
        let mut s = self.clone();
        s.begin_symbol = Some(symbol.map(ToString::to_string));
        s
    }
    /// Set the end symbol (`None` hides it).
    #[pyo3(signature = (symbol=None))]
    pub fn end_symbol(&self, symbol: Option<&str>) -> Scrollbar {
        let mut s = self.clone();
        s.end_symbol = Some(symbol.map(ToString::to_string));
        s
    }
    /// Apply a whole symbol set (e.g. `SCROLLBAR_DOUBLE_VERTICAL`).
    pub fn symbols(&self, symbols: &ScrollbarSet) -> Scrollbar {
        let mut s = self.clone();
        s.symbol_set = Some(symbols.clone());
        s.reset_visible_symbols();
        s
    }
    /// Apply one style to the track, thumb, begin and end parts.
    pub fn style(&self, style: &Style) -> Scrollbar {
        let mut s = self.clone();
        s.thumb_style = Some(style.clone());
        s.track_style = Some(style.clone());
        s.begin_style = Some(style.clone());
        s.end_style = Some(style.clone());
        s
    }
    pub fn thumb_style(&self, st: &Style) -> Scrollbar {
        let mut s = self.clone();
        s.thumb_style = Some(st.clone());
        s
    }
    pub fn track_style(&self, st: &Style) -> Scrollbar {
        let mut s = self.clone();
        s.track_style = Some(st.clone());
        s
    }
    pub fn begin_style(&self, st: &Style) -> Scrollbar {
        let mut s = self.clone();
        s.begin_style = Some(st.clone());
        s
    }
    pub fn end_style(&self, st: &Style) -> Scrollbar {
        let mut s = self.clone();
        s.end_style = Some(st.clone());
        s
    }
    fn __repr__(&self) -> String {
        format!("Scrollbar(orientation={:?})", self.orientation)
    }
}

pub fn register_scrollbar(_py: Python<'_>, m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<ScrollbarOrientation>()?;
    m.add_class::<ScrollbarState>()?;
    m.add_class::<Scrollbar>()?;
    Ok(())
}
