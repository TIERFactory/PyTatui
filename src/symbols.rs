//! ratatui `symbols` module bindings: symbol sets and constants.
//!
//! Mirrors `ratatui::symbols` (ratatui-core 0.1.2):
//!
//! - Set wrappers: [`BorderSet`] (`symbols::border::Set`), [`BlockSet`]
//!   (`symbols::block::Set`), [`BarSet`] (`symbols::bar::Set`), [`LineSet`]
//!   (`symbols::line::Set`) and [`ScrollbarSet`] (`symbols::scrollbar::Set`).
//!   All are immutable value objects with one getter per field.
//! - [`MergeStrategy`] (`symbols::merge::MergeStrategy`) with its `merge` method.
//! - Every module-level constant documented in `MISSING_BINDINGS.md` §3.5.
//!
//! # Constant naming / collisions
//!
//! Python names are the upstream constant name prefixed with its source module
//! (`BAR_FULL`, `BORDER_PLAIN`, `LINE_VERTICAL`, …) to keep all 133 unique
//! constants in one flat module namespace.
//!
//! Two upstream paths are deduplicated deliberately:
//!
//! - `symbols::DOT` and `symbols::marker::DOT` are the same `&str`; they are
//!   exposed once as [`DOT`](crate::DOT) (upstream re-export name).
//! - `symbols::braille::BRAILLE` would stutter as `BRAILLE_BRAILLE`; it is
//!   exposed as `BRAILLE` (the upstream constant name).
//!
//! So the 134 documented constant *paths* collapse to 133 Python names.
//! `symbols::marker::Marker` is intentionally **not** re-bound here: the
//! `Marker` enum already lives in `crate::chart` (see `MISSING_BINDINGS.md`
//! §3.5 / §4) and adding a second class with the same Python name would
//! conflict.
//!
//! Note: the struct constants (`BORDER_PLAIN`, `LINE_ROUNDED`, `BAR_NINE_LEVELS`,
//! `SCROLLBAR_VERTICAL`, …) are exposed as set *objects*, not strings; the
//! plain `&str` constants keep their exact upstream values.

use pyo3::prelude::*;
use ratatui::symbols::{
    bar, block, border, braille, half_block, line, merge, pixel, scrollbar, shade,
};

// ─── MergeStrategy ───────────────────────────────────────────────────────────

/// How two overlapping symbols should be merged.
///
/// Mirrors `ratatui::symbols::merge::MergeStrategy`:
///
/// - `MergeStrategy.Replace`: the next symbol replaces the previous one.
/// - `MergeStrategy.Exact`: merge only when the composite box-drawing symbol
///   exists, otherwise replace.
/// - `MergeStrategy.Fuzzy`: merge using the closest available symbol
///   (dashes/rounded corners degrade to plain lines).
///
/// ```python
/// from pytatui import MergeStrategy
///
/// MergeStrategy.Exact.merge("│", "─")   # "┼"
/// MergeStrategy.Replace.merge("│", "━") # "━"
/// ```
#[pyclass(module = "pytatui", eq, eq_int, from_py_object)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MergeStrategy {
    Replace,
    Exact,
    Fuzzy,
}

impl MergeStrategy {
    fn to_ratatui(&self) -> merge::MergeStrategy {
        match self {
            MergeStrategy::Replace => merge::MergeStrategy::Replace,
            MergeStrategy::Exact => merge::MergeStrategy::Exact,
            MergeStrategy::Fuzzy => merge::MergeStrategy::Fuzzy,
        }
    }
}

#[pymethods]
impl MergeStrategy {
    /// Merge the `prev` symbol into the `next` symbol using this strategy.
    ///
    /// Follows upstream semantics for non-box-drawing symbols: `Replace`
    /// always returns `next`; `Exact`/`Fuzzy` keep `prev` when only `next` is a
    /// box-drawing symbol, and return `next` when `next` is not one.
    pub fn merge(&self, prev: &str, next: &str) -> String {
        self.to_ratatui().merge(prev, next).to_string()
    }

    fn __repr__(&self) -> String {
        format!("MergeStrategy.{self:?}")
    }
}

// ─── BorderSet ───────────────────────────────────────────────────────────────

/// A complete set of border-drawing symbols (`symbols::border::Set`).
///
/// Used to draw custom borders around [`Block`](crate::Block). Predefined sets
/// are available as module constants such as [`BORDER_PLAIN`],
/// [`BORDER_ROUNDED`], [`BORDER_DOUBLE`], [`BORDER_THICK`],
/// [`BORDER_QUADRANT_INSIDE`] or [`BORDER_EMPTY`].
///
/// ```python
/// from pytatui import BorderSet
///
/// ascii = BorderSet(
///     top_left="+", top_right="+", bottom_left="+", bottom_right="+",
///     vertical_left="|", vertical_right="|",
///     horizontal_top="-", horizontal_bottom="-",
/// )
/// ```
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BorderSet {
    pub(crate) top_left: String,
    pub(crate) top_right: String,
    pub(crate) bottom_left: String,
    pub(crate) bottom_right: String,
    pub(crate) vertical_left: String,
    pub(crate) vertical_right: String,
    pub(crate) horizontal_top: String,
    pub(crate) horizontal_bottom: String,
}

impl BorderSet {
    /// Wrap an upstream border set (used for the module constants).
    pub(crate) fn from_set(set: border::Set<'_>) -> Self {
        Self {
            top_left: set.top_left.to_owned(),
            top_right: set.top_right.to_owned(),
            bottom_left: set.bottom_left.to_owned(),
            bottom_right: set.bottom_right.to_owned(),
            vertical_left: set.vertical_left.to_owned(),
            vertical_right: set.vertical_right.to_owned(),
            horizontal_top: set.horizontal_top.to_owned(),
            horizontal_bottom: set.horizontal_bottom.to_owned(),
        }
    }

    /// Borrow this set as an upstream border set (for widget bindings).
    #[allow(dead_code)]
    pub(crate) fn to_ratatui(&self) -> border::Set<'_> {
        border::Set {
            top_left: &self.top_left,
            top_right: &self.top_right,
            bottom_left: &self.bottom_left,
            bottom_right: &self.bottom_right,
            vertical_left: &self.vertical_left,
            vertical_right: &self.vertical_right,
            horizontal_top: &self.horizontal_top,
            horizontal_bottom: &self.horizontal_bottom,
        }
    }
}

#[pymethods]
impl BorderSet {
    /// Create a custom border set. Omitted fields default to `BORDER_PLAIN`.
    #[new]
    #[pyo3(signature = (top_left=None, top_right=None, bottom_left=None, bottom_right=None, vertical_left=None, vertical_right=None, horizontal_top=None, horizontal_bottom=None))]
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        top_left: Option<&str>,
        top_right: Option<&str>,
        bottom_left: Option<&str>,
        bottom_right: Option<&str>,
        vertical_left: Option<&str>,
        vertical_right: Option<&str>,
        horizontal_top: Option<&str>,
        horizontal_bottom: Option<&str>,
    ) -> Self {
        let d = border::PLAIN;
        Self {
            top_left: top_left.unwrap_or(d.top_left).to_owned(),
            top_right: top_right.unwrap_or(d.top_right).to_owned(),
            bottom_left: bottom_left.unwrap_or(d.bottom_left).to_owned(),
            bottom_right: bottom_right.unwrap_or(d.bottom_right).to_owned(),
            vertical_left: vertical_left.unwrap_or(d.vertical_left).to_owned(),
            vertical_right: vertical_right.unwrap_or(d.vertical_right).to_owned(),
            horizontal_top: horizontal_top.unwrap_or(d.horizontal_top).to_owned(),
            horizontal_bottom: horizontal_bottom.unwrap_or(d.horizontal_bottom).to_owned(),
        }
    }

    /// Top-left corner symbol.
    #[getter]
    pub fn top_left(&self) -> String {
        self.top_left.clone()
    }
    /// Top-right corner symbol.
    #[getter]
    pub fn top_right(&self) -> String {
        self.top_right.clone()
    }
    /// Bottom-left corner symbol.
    #[getter]
    pub fn bottom_left(&self) -> String {
        self.bottom_left.clone()
    }
    /// Bottom-right corner symbol.
    #[getter]
    pub fn bottom_right(&self) -> String {
        self.bottom_right.clone()
    }
    /// Left vertical edge symbol.
    #[getter]
    pub fn vertical_left(&self) -> String {
        self.vertical_left.clone()
    }
    /// Right vertical edge symbol.
    #[getter]
    pub fn vertical_right(&self) -> String {
        self.vertical_right.clone()
    }
    /// Top horizontal edge symbol.
    #[getter]
    pub fn horizontal_top(&self) -> String {
        self.horizontal_top.clone()
    }
    /// Bottom horizontal edge symbol.
    #[getter]
    pub fn horizontal_bottom(&self) -> String {
        self.horizontal_bottom.clone()
    }

    fn __repr__(&self) -> String {
        format!("{self:?}")
    }

    fn __eq__(&self, other: &BorderSet) -> bool {
        self == other
    }
}

// ─── BlockSet ────────────────────────────────────────────────────────────────

/// A set of block (fractional fill) symbols (`symbols::block::Set`).
///
/// Used by block-based widgets such as [`Gauge`](crate::Gauge). Predefined sets
/// are [`BLOCK_THREE_LEVELS`] and [`BLOCK_NINE_LEVELS`].
///
/// ```python
/// from pytatui import BlockSet
///
/// custom = BlockSet(full="#", empty=" ")
/// ```
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlockSet {
    pub(crate) full: String,
    pub(crate) seven_eighths: String,
    pub(crate) three_quarters: String,
    pub(crate) five_eighths: String,
    pub(crate) half: String,
    pub(crate) three_eighths: String,
    pub(crate) one_quarter: String,
    pub(crate) one_eighth: String,
    pub(crate) empty: String,
}

impl BlockSet {
    /// Wrap an upstream block set (used for the module constants).
    pub(crate) fn from_set(set: block::Set<'_>) -> Self {
        Self {
            full: set.full.to_owned(),
            seven_eighths: set.seven_eighths.to_owned(),
            three_quarters: set.three_quarters.to_owned(),
            five_eighths: set.five_eighths.to_owned(),
            half: set.half.to_owned(),
            three_eighths: set.three_eighths.to_owned(),
            one_quarter: set.one_quarter.to_owned(),
            one_eighth: set.one_eighth.to_owned(),
            empty: set.empty.to_owned(),
        }
    }

    /// Borrow this set as an upstream block set (for widget bindings).
    #[allow(dead_code)]
    pub(crate) fn to_ratatui(&self) -> block::Set<'_> {
        block::Set {
            full: &self.full,
            seven_eighths: &self.seven_eighths,
            three_quarters: &self.three_quarters,
            five_eighths: &self.five_eighths,
            half: &self.half,
            three_eighths: &self.three_eighths,
            one_quarter: &self.one_quarter,
            one_eighth: &self.one_eighth,
            empty: &self.empty,
        }
    }
}

#[pymethods]
impl BlockSet {
    /// Create a custom block set. Omitted fields default to `BLOCK_NINE_LEVELS`.
    #[new]
    #[pyo3(signature = (full=None, seven_eighths=None, three_quarters=None, five_eighths=None, half=None, three_eighths=None, one_quarter=None, one_eighth=None, empty=None))]
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        full: Option<&str>,
        seven_eighths: Option<&str>,
        three_quarters: Option<&str>,
        five_eighths: Option<&str>,
        half: Option<&str>,
        three_eighths: Option<&str>,
        one_quarter: Option<&str>,
        one_eighth: Option<&str>,
        empty: Option<&str>,
    ) -> Self {
        let d = block::NINE_LEVELS;
        Self {
            full: full.unwrap_or(d.full).to_owned(),
            seven_eighths: seven_eighths.unwrap_or(d.seven_eighths).to_owned(),
            three_quarters: three_quarters.unwrap_or(d.three_quarters).to_owned(),
            five_eighths: five_eighths.unwrap_or(d.five_eighths).to_owned(),
            half: half.unwrap_or(d.half).to_owned(),
            three_eighths: three_eighths.unwrap_or(d.three_eighths).to_owned(),
            one_quarter: one_quarter.unwrap_or(d.one_quarter).to_owned(),
            one_eighth: one_eighth.unwrap_or(d.one_eighth).to_owned(),
            empty: empty.unwrap_or(d.empty).to_owned(),
        }
    }

    /// Full block symbol.
    #[getter]
    pub fn full(&self) -> String {
        self.full.clone()
    }
    /// Seven-eighths block symbol.
    #[getter]
    pub fn seven_eighths(&self) -> String {
        self.seven_eighths.clone()
    }
    /// Three-quarters block symbol.
    #[getter]
    pub fn three_quarters(&self) -> String {
        self.three_quarters.clone()
    }
    /// Five-eighths block symbol.
    #[getter]
    pub fn five_eighths(&self) -> String {
        self.five_eighths.clone()
    }
    /// Half block symbol.
    #[getter]
    pub fn half(&self) -> String {
        self.half.clone()
    }
    /// Three-eighths block symbol.
    #[getter]
    pub fn three_eighths(&self) -> String {
        self.three_eighths.clone()
    }
    /// One-quarter block symbol.
    #[getter]
    pub fn one_quarter(&self) -> String {
        self.one_quarter.clone()
    }
    /// One-eighth block symbol.
    #[getter]
    pub fn one_eighth(&self) -> String {
        self.one_eighth.clone()
    }
    /// Empty (unfilled) symbol.
    #[getter]
    pub fn empty(&self) -> String {
        self.empty.clone()
    }

    fn __repr__(&self) -> String {
        format!("{self:?}")
    }

    fn __eq__(&self, other: &BlockSet) -> bool {
        self == other
    }
}

// ─── BarSet ──────────────────────────────────────────────────────────────────

/// A set of bar symbols (`symbols::bar::Set`).
///
/// Used by bar-style widgets such as [`Sparkline`](crate::Sparkline) and
/// [`BarChart`](crate::BarChart). Predefined sets are [`BAR_THREE_LEVELS`] and
/// [`BAR_NINE_LEVELS`].
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BarSet {
    pub(crate) full: String,
    pub(crate) seven_eighths: String,
    pub(crate) three_quarters: String,
    pub(crate) five_eighths: String,
    pub(crate) half: String,
    pub(crate) three_eighths: String,
    pub(crate) one_quarter: String,
    pub(crate) one_eighth: String,
    pub(crate) empty: String,
}

impl BarSet {
    /// Wrap an upstream bar set (used for the module constants).
    pub(crate) fn from_set(set: bar::Set<'_>) -> Self {
        Self {
            full: set.full.to_owned(),
            seven_eighths: set.seven_eighths.to_owned(),
            three_quarters: set.three_quarters.to_owned(),
            five_eighths: set.five_eighths.to_owned(),
            half: set.half.to_owned(),
            three_eighths: set.three_eighths.to_owned(),
            one_quarter: set.one_quarter.to_owned(),
            one_eighth: set.one_eighth.to_owned(),
            empty: set.empty.to_owned(),
        }
    }

    /// Borrow this set as an upstream bar set (for widget bindings).
    #[allow(dead_code)]
    pub(crate) fn to_ratatui(&self) -> bar::Set<'_> {
        bar::Set {
            full: &self.full,
            seven_eighths: &self.seven_eighths,
            three_quarters: &self.three_quarters,
            five_eighths: &self.five_eighths,
            half: &self.half,
            three_eighths: &self.three_eighths,
            one_quarter: &self.one_quarter,
            one_eighth: &self.one_eighth,
            empty: &self.empty,
        }
    }
}

#[pymethods]
impl BarSet {
    /// Create a custom bar set. Omitted fields default to `BAR_NINE_LEVELS`.
    #[new]
    #[pyo3(signature = (full=None, seven_eighths=None, three_quarters=None, five_eighths=None, half=None, three_eighths=None, one_quarter=None, one_eighth=None, empty=None))]
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        full: Option<&str>,
        seven_eighths: Option<&str>,
        three_quarters: Option<&str>,
        five_eighths: Option<&str>,
        half: Option<&str>,
        three_eighths: Option<&str>,
        one_quarter: Option<&str>,
        one_eighth: Option<&str>,
        empty: Option<&str>,
    ) -> Self {
        let d = bar::NINE_LEVELS;
        Self {
            full: full.unwrap_or(d.full).to_owned(),
            seven_eighths: seven_eighths.unwrap_or(d.seven_eighths).to_owned(),
            three_quarters: three_quarters.unwrap_or(d.three_quarters).to_owned(),
            five_eighths: five_eighths.unwrap_or(d.five_eighths).to_owned(),
            half: half.unwrap_or(d.half).to_owned(),
            three_eighths: three_eighths.unwrap_or(d.three_eighths).to_owned(),
            one_quarter: one_quarter.unwrap_or(d.one_quarter).to_owned(),
            one_eighth: one_eighth.unwrap_or(d.one_eighth).to_owned(),
            empty: empty.unwrap_or(d.empty).to_owned(),
        }
    }

    /// Full bar symbol.
    #[getter]
    pub fn full(&self) -> String {
        self.full.clone()
    }
    /// Seven-eighths bar symbol.
    #[getter]
    pub fn seven_eighths(&self) -> String {
        self.seven_eighths.clone()
    }
    /// Three-quarters bar symbol.
    #[getter]
    pub fn three_quarters(&self) -> String {
        self.three_quarters.clone()
    }
    /// Five-eighths bar symbol.
    #[getter]
    pub fn five_eighths(&self) -> String {
        self.five_eighths.clone()
    }
    /// Half bar symbol.
    #[getter]
    pub fn half(&self) -> String {
        self.half.clone()
    }
    /// Three-eighths bar symbol.
    #[getter]
    pub fn three_eighths(&self) -> String {
        self.three_eighths.clone()
    }
    /// One-quarter bar symbol.
    #[getter]
    pub fn one_quarter(&self) -> String {
        self.one_quarter.clone()
    }
    /// One-eighth bar symbol.
    #[getter]
    pub fn one_eighth(&self) -> String {
        self.one_eighth.clone()
    }
    /// Empty (zero) symbol.
    #[getter]
    pub fn empty(&self) -> String {
        self.empty.clone()
    }

    fn __repr__(&self) -> String {
        format!("{self:?}")
    }

    fn __eq__(&self, other: &BarSet) -> bool {
        self == other
    }
}

// ─── LineSet ─────────────────────────────────────────────────────────────────

/// A complete set of line-drawing symbols (`symbols::line::Set`).
///
/// Used to draw lines/gauges with a matching junction style. Predefined sets
/// are [`LINE_NORMAL`], [`LINE_ROUNDED`], [`LINE_DOUBLE`], [`LINE_THICK`] and
/// the dashed variants.
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LineSet {
    pub(crate) vertical: String,
    pub(crate) horizontal: String,
    pub(crate) top_right: String,
    pub(crate) top_left: String,
    pub(crate) bottom_right: String,
    pub(crate) bottom_left: String,
    pub(crate) vertical_left: String,
    pub(crate) vertical_right: String,
    pub(crate) horizontal_down: String,
    pub(crate) horizontal_up: String,
    pub(crate) cross: String,
}

impl LineSet {
    /// Wrap an upstream line set (used for the module constants).
    pub(crate) fn from_set(set: line::Set<'_>) -> Self {
        Self {
            vertical: set.vertical.to_owned(),
            horizontal: set.horizontal.to_owned(),
            top_right: set.top_right.to_owned(),
            top_left: set.top_left.to_owned(),
            bottom_right: set.bottom_right.to_owned(),
            bottom_left: set.bottom_left.to_owned(),
            vertical_left: set.vertical_left.to_owned(),
            vertical_right: set.vertical_right.to_owned(),
            horizontal_down: set.horizontal_down.to_owned(),
            horizontal_up: set.horizontal_up.to_owned(),
            cross: set.cross.to_owned(),
        }
    }

    /// Borrow this set as an upstream line set (for widget bindings).
    #[allow(dead_code)]
    pub(crate) fn to_ratatui(&self) -> line::Set<'_> {
        line::Set {
            vertical: &self.vertical,
            horizontal: &self.horizontal,
            top_right: &self.top_right,
            top_left: &self.top_left,
            bottom_right: &self.bottom_right,
            bottom_left: &self.bottom_left,
            vertical_left: &self.vertical_left,
            vertical_right: &self.vertical_right,
            horizontal_down: &self.horizontal_down,
            horizontal_up: &self.horizontal_up,
            cross: &self.cross,
        }
    }
}

#[pymethods]
impl LineSet {
    /// Create a custom line set. Omitted fields default to `LINE_NORMAL`.
    #[new]
    #[pyo3(signature = (vertical=None, horizontal=None, top_right=None, top_left=None, bottom_right=None, bottom_left=None, vertical_left=None, vertical_right=None, horizontal_down=None, horizontal_up=None, cross=None))]
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        vertical: Option<&str>,
        horizontal: Option<&str>,
        top_right: Option<&str>,
        top_left: Option<&str>,
        bottom_right: Option<&str>,
        bottom_left: Option<&str>,
        vertical_left: Option<&str>,
        vertical_right: Option<&str>,
        horizontal_down: Option<&str>,
        horizontal_up: Option<&str>,
        cross: Option<&str>,
    ) -> Self {
        let d = line::NORMAL;
        Self {
            vertical: vertical.unwrap_or(d.vertical).to_owned(),
            horizontal: horizontal.unwrap_or(d.horizontal).to_owned(),
            top_right: top_right.unwrap_or(d.top_right).to_owned(),
            top_left: top_left.unwrap_or(d.top_left).to_owned(),
            bottom_right: bottom_right.unwrap_or(d.bottom_right).to_owned(),
            bottom_left: bottom_left.unwrap_or(d.bottom_left).to_owned(),
            vertical_left: vertical_left.unwrap_or(d.vertical_left).to_owned(),
            vertical_right: vertical_right.unwrap_or(d.vertical_right).to_owned(),
            horizontal_down: horizontal_down.unwrap_or(d.horizontal_down).to_owned(),
            horizontal_up: horizontal_up.unwrap_or(d.horizontal_up).to_owned(),
            cross: cross.unwrap_or(d.cross).to_owned(),
        }
    }

    /// Vertical line symbol.
    #[getter]
    pub fn vertical(&self) -> String {
        self.vertical.clone()
    }
    /// Horizontal line symbol.
    #[getter]
    pub fn horizontal(&self) -> String {
        self.horizontal.clone()
    }
    /// Top-right corner symbol.
    #[getter]
    pub fn top_right(&self) -> String {
        self.top_right.clone()
    }
    /// Top-left corner symbol.
    #[getter]
    pub fn top_left(&self) -> String {
        self.top_left.clone()
    }
    /// Bottom-right corner symbol.
    #[getter]
    pub fn bottom_right(&self) -> String {
        self.bottom_right.clone()
    }
    /// Bottom-left corner symbol.
    #[getter]
    pub fn bottom_left(&self) -> String {
        self.bottom_left.clone()
    }
    /// Junction with a line leaving to the left.
    #[getter]
    pub fn vertical_left(&self) -> String {
        self.vertical_left.clone()
    }
    /// Junction with a line leaving to the right.
    #[getter]
    pub fn vertical_right(&self) -> String {
        self.vertical_right.clone()
    }
    /// Junction with a line going down.
    #[getter]
    pub fn horizontal_down(&self) -> String {
        self.horizontal_down.clone()
    }
    /// Junction with a line going up.
    #[getter]
    pub fn horizontal_up(&self) -> String {
        self.horizontal_up.clone()
    }
    /// Four-way crossing symbol.
    #[getter]
    pub fn cross(&self) -> String {
        self.cross.clone()
    }

    fn __repr__(&self) -> String {
        format!("{self:?}")
    }

    fn __eq__(&self, other: &LineSet) -> bool {
        self == other
    }
}

// ─── ScrollbarSet ────────────────────────────────────────────────────────────

/// A set of scrollbar symbols (`symbols::scrollbar::Set`).
///
/// ```text
/// <--▮------->
/// ^  ^   ^   ^
/// │  │   │   └ end
/// │  │   └──── track
/// │  └──────── thumb
/// └─────────── begin
/// ```
///
/// Predefined sets are [`SCROLLBAR_VERTICAL`], [`SCROLLBAR_HORIZONTAL`],
/// [`SCROLLBAR_DOUBLE_VERTICAL`] and [`SCROLLBAR_DOUBLE_HORIZONTAL`].
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScrollbarSet {
    pub(crate) track: String,
    pub(crate) thumb: String,
    pub(crate) begin: String,
    pub(crate) end: String,
}

impl ScrollbarSet {
    /// Wrap an upstream scrollbar set (used for the module constants).
    pub(crate) fn from_set(set: scrollbar::Set<'_>) -> Self {
        Self {
            track: set.track.to_owned(),
            thumb: set.thumb.to_owned(),
            begin: set.begin.to_owned(),
            end: set.end.to_owned(),
        }
    }

    /// Borrow this set as an upstream scrollbar set (for widget bindings).
    #[allow(dead_code)]
    pub(crate) fn to_ratatui(&self) -> scrollbar::Set<'_> {
        scrollbar::Set {
            track: &self.track,
            thumb: &self.thumb,
            begin: &self.begin,
            end: &self.end,
        }
    }
}

#[pymethods]
impl ScrollbarSet {
    /// Create a custom scrollbar set. Omitted fields default to `SCROLLBAR_VERTICAL`.
    #[new]
    #[pyo3(signature = (track=None, thumb=None, begin=None, end=None))]
    pub fn new(
        track: Option<&str>,
        thumb: Option<&str>,
        begin: Option<&str>,
        end: Option<&str>,
    ) -> Self {
        let d = scrollbar::VERTICAL;
        Self {
            track: track.unwrap_or(d.track).to_owned(),
            thumb: thumb.unwrap_or(d.thumb).to_owned(),
            begin: begin.unwrap_or(d.begin).to_owned(),
            end: end.unwrap_or(d.end).to_owned(),
        }
    }

    /// Track symbol (the line the thumb slides along).
    #[getter]
    pub fn track(&self) -> String {
        self.track.clone()
    }
    /// Thumb symbol (the moving part).
    #[getter]
    pub fn thumb(&self) -> String {
        self.thumb.clone()
    }
    /// Begin symbol (arrow at the start of the track).
    #[getter]
    pub fn begin(&self) -> String {
        self.begin.clone()
    }
    /// End symbol (arrow at the end of the track).
    #[getter]
    pub fn end(&self) -> String {
        self.end.clone()
    }

    fn __repr__(&self) -> String {
        format!("{self:?}")
    }

    fn __eq__(&self, other: &ScrollbarSet) -> bool {
        self == other
    }
}

// ─── Constant tables ─────────────────────────────────────────────────────────
//
// One row per upstream `pub const`. Every table is flat so that the symbol
// names are unique across the whole Python module; the module prefix is part
// of the Python name (see the module docs for the two documented collisions).

/// `symbols::bar` string constants.
const BAR_SYMBOLS: &[(&str, &str)] = &[
    ("BAR_FULL", bar::FULL),
    ("BAR_SEVEN_EIGHTHS", bar::SEVEN_EIGHTHS),
    ("BAR_THREE_QUARTERS", bar::THREE_QUARTERS),
    ("BAR_FIVE_EIGHTHS", bar::FIVE_EIGHTHS),
    ("BAR_HALF", bar::HALF),
    ("BAR_THREE_EIGHTHS", bar::THREE_EIGHTHS),
    ("BAR_ONE_QUARTER", bar::ONE_QUARTER),
    ("BAR_ONE_EIGHTH", bar::ONE_EIGHTH),
];

/// `symbols::bar` set constants.
const BAR_SETS: &[(&str, bar::Set<'static>)] = &[
    ("BAR_THREE_LEVELS", bar::THREE_LEVELS),
    ("BAR_NINE_LEVELS", bar::NINE_LEVELS),
];

/// `symbols::block` string constants.
const BLOCK_SYMBOLS: &[(&str, &str)] = &[
    ("BLOCK_FULL", block::FULL),
    ("BLOCK_SEVEN_EIGHTHS", block::SEVEN_EIGHTHS),
    ("BLOCK_THREE_QUARTERS", block::THREE_QUARTERS),
    ("BLOCK_FIVE_EIGHTHS", block::FIVE_EIGHTHS),
    ("BLOCK_HALF", block::HALF),
    ("BLOCK_THREE_EIGHTHS", block::THREE_EIGHTHS),
    ("BLOCK_ONE_QUARTER", block::ONE_QUARTER),
    ("BLOCK_ONE_EIGHTH", block::ONE_EIGHTH),
];

/// `symbols::block` set constants.
const BLOCK_SETS: &[(&str, block::Set<'static>)] = &[
    ("BLOCK_THREE_LEVELS", block::THREE_LEVELS),
    ("BLOCK_NINE_LEVELS", block::NINE_LEVELS),
];

/// `symbols::border` set constants.
const BORDER_SETS: &[(&str, border::Set<'static>)] = &[
    ("BORDER_PLAIN", border::PLAIN),
    ("BORDER_ROUNDED", border::ROUNDED),
    ("BORDER_DOUBLE", border::DOUBLE),
    ("BORDER_THICK", border::THICK),
    ("BORDER_LIGHT_DOUBLE_DASHED", border::LIGHT_DOUBLE_DASHED),
    ("BORDER_HEAVY_DOUBLE_DASHED", border::HEAVY_DOUBLE_DASHED),
    ("BORDER_LIGHT_TRIPLE_DASHED", border::LIGHT_TRIPLE_DASHED),
    ("BORDER_HEAVY_TRIPLE_DASHED", border::HEAVY_TRIPLE_DASHED),
    (
        "BORDER_LIGHT_QUADRUPLE_DASHED",
        border::LIGHT_QUADRUPLE_DASHED,
    ),
    (
        "BORDER_HEAVY_QUADRUPLE_DASHED",
        border::HEAVY_QUADRUPLE_DASHED,
    ),
    ("BORDER_QUADRANT_OUTSIDE", border::QUADRANT_OUTSIDE),
    ("BORDER_QUADRANT_INSIDE", border::QUADRANT_INSIDE),
    ("BORDER_ONE_EIGHTH_WIDE", border::ONE_EIGHTH_WIDE),
    ("BORDER_ONE_EIGHTH_TALL", border::ONE_EIGHTH_TALL),
    ("BORDER_PROPORTIONAL_WIDE", border::PROPORTIONAL_WIDE),
    ("BORDER_PROPORTIONAL_TALL", border::PROPORTIONAL_TALL),
    ("BORDER_FULL", border::FULL),
    ("BORDER_EMPTY", border::EMPTY),
];

/// `symbols::border` string constants.
const BORDER_SYMBOLS: &[(&str, &str)] = &[
    ("BORDER_QUADRANT_TOP_LEFT", border::QUADRANT_TOP_LEFT),
    ("BORDER_QUADRANT_TOP_RIGHT", border::QUADRANT_TOP_RIGHT),
    ("BORDER_QUADRANT_BOTTOM_LEFT", border::QUADRANT_BOTTOM_LEFT),
    (
        "BORDER_QUADRANT_BOTTOM_RIGHT",
        border::QUADRANT_BOTTOM_RIGHT,
    ),
    ("BORDER_QUADRANT_TOP_HALF", border::QUADRANT_TOP_HALF),
    ("BORDER_QUADRANT_BOTTOM_HALF", border::QUADRANT_BOTTOM_HALF),
    ("BORDER_QUADRANT_LEFT_HALF", border::QUADRANT_LEFT_HALF),
    ("BORDER_QUADRANT_RIGHT_HALF", border::QUADRANT_RIGHT_HALF),
    (
        "BORDER_QUADRANT_TOP_LEFT_BOTTOM_LEFT_BOTTOM_RIGHT",
        border::QUADRANT_TOP_LEFT_BOTTOM_LEFT_BOTTOM_RIGHT,
    ),
    (
        "BORDER_QUADRANT_TOP_LEFT_TOP_RIGHT_BOTTOM_LEFT",
        border::QUADRANT_TOP_LEFT_TOP_RIGHT_BOTTOM_LEFT,
    ),
    (
        "BORDER_QUADRANT_TOP_LEFT_TOP_RIGHT_BOTTOM_RIGHT",
        border::QUADRANT_TOP_LEFT_TOP_RIGHT_BOTTOM_RIGHT,
    ),
    (
        "BORDER_QUADRANT_TOP_RIGHT_BOTTOM_LEFT_BOTTOM_RIGHT",
        border::QUADRANT_TOP_RIGHT_BOTTOM_LEFT_BOTTOM_RIGHT,
    ),
    (
        "BORDER_QUADRANT_TOP_LEFT_BOTTOM_RIGHT",
        border::QUADRANT_TOP_LEFT_BOTTOM_RIGHT,
    ),
    (
        "BORDER_QUADRANT_TOP_RIGHT_BOTTOM_LEFT",
        border::QUADRANT_TOP_RIGHT_BOTTOM_LEFT,
    ),
    ("BORDER_QUADRANT_BLOCK", border::QUADRANT_BLOCK),
    ("BORDER_ONE_EIGHTH_TOP_EIGHT", border::ONE_EIGHTH_TOP_EIGHT),
    (
        "BORDER_ONE_EIGHTH_BOTTOM_EIGHT",
        border::ONE_EIGHTH_BOTTOM_EIGHT,
    ),
    (
        "BORDER_ONE_EIGHTH_LEFT_EIGHT",
        border::ONE_EIGHTH_LEFT_EIGHT,
    ),
    (
        "BORDER_ONE_EIGHTH_RIGHT_EIGHT",
        border::ONE_EIGHTH_RIGHT_EIGHT,
    ),
];

/// `symbols::line` set constants.
const LINE_SETS: &[(&str, line::Set<'static>)] = &[
    ("LINE_NORMAL", line::NORMAL),
    ("LINE_ROUNDED", line::ROUNDED),
    ("LINE_DOUBLE", line::DOUBLE),
    ("LINE_THICK", line::THICK),
    ("LINE_LIGHT_DOUBLE_DASHED", line::LIGHT_DOUBLE_DASHED),
    ("LINE_HEAVY_DOUBLE_DASHED", line::HEAVY_DOUBLE_DASHED),
    ("LINE_LIGHT_TRIPLE_DASHED", line::LIGHT_TRIPLE_DASHED),
    ("LINE_HEAVY_TRIPLE_DASHED", line::HEAVY_TRIPLE_DASHED),
    ("LINE_LIGHT_QUADRUPLE_DASHED", line::LIGHT_QUADRUPLE_DASHED),
    ("LINE_HEAVY_QUADRUPLE_DASHED", line::HEAVY_QUADRUPLE_DASHED),
];

/// `symbols::line` string constants.
const LINE_SYMBOLS: &[(&str, &str)] = &[
    ("LINE_VERTICAL", line::VERTICAL),
    ("LINE_DOUBLE_VERTICAL", line::DOUBLE_VERTICAL),
    ("LINE_THICK_VERTICAL", line::THICK_VERTICAL),
    (
        "LINE_LIGHT_DOUBLE_DASH_VERTICAL",
        line::LIGHT_DOUBLE_DASH_VERTICAL,
    ),
    (
        "LINE_HEAVY_DOUBLE_DASH_VERTICAL",
        line::HEAVY_DOUBLE_DASH_VERTICAL,
    ),
    (
        "LINE_LIGHT_TRIPLE_DASH_VERTICAL",
        line::LIGHT_TRIPLE_DASH_VERTICAL,
    ),
    (
        "LINE_HEAVY_TRIPLE_DASH_VERTICAL",
        line::HEAVY_TRIPLE_DASH_VERTICAL,
    ),
    (
        "LINE_LIGHT_QUADRUPLE_DASH_VERTICAL",
        line::LIGHT_QUADRUPLE_DASH_VERTICAL,
    ),
    (
        "LINE_HEAVY_QUADRUPLE_DASH_VERTICAL",
        line::HEAVY_QUADRUPLE_DASH_VERTICAL,
    ),
    ("LINE_HORIZONTAL", line::HORIZONTAL),
    ("LINE_DOUBLE_HORIZONTAL", line::DOUBLE_HORIZONTAL),
    ("LINE_THICK_HORIZONTAL", line::THICK_HORIZONTAL),
    (
        "LINE_LIGHT_DOUBLE_DASH_HORIZONTAL",
        line::LIGHT_DOUBLE_DASH_HORIZONTAL,
    ),
    (
        "LINE_HEAVY_DOUBLE_DASH_HORIZONTAL",
        line::HEAVY_DOUBLE_DASH_HORIZONTAL,
    ),
    (
        "LINE_LIGHT_TRIPLE_DASH_HORIZONTAL",
        line::LIGHT_TRIPLE_DASH_HORIZONTAL,
    ),
    (
        "LINE_HEAVY_TRIPLE_DASH_HORIZONTAL",
        line::HEAVY_TRIPLE_DASH_HORIZONTAL,
    ),
    (
        "LINE_LIGHT_QUADRUPLE_DASH_HORIZONTAL",
        line::LIGHT_QUADRUPLE_DASH_HORIZONTAL,
    ),
    (
        "LINE_HEAVY_QUADRUPLE_DASH_HORIZONTAL",
        line::HEAVY_QUADRUPLE_DASH_HORIZONTAL,
    ),
    ("LINE_TOP_RIGHT", line::TOP_RIGHT),
    ("LINE_ROUNDED_TOP_RIGHT", line::ROUNDED_TOP_RIGHT),
    ("LINE_DOUBLE_TOP_RIGHT", line::DOUBLE_TOP_RIGHT),
    ("LINE_THICK_TOP_RIGHT", line::THICK_TOP_RIGHT),
    ("LINE_TOP_LEFT", line::TOP_LEFT),
    ("LINE_ROUNDED_TOP_LEFT", line::ROUNDED_TOP_LEFT),
    ("LINE_DOUBLE_TOP_LEFT", line::DOUBLE_TOP_LEFT),
    ("LINE_THICK_TOP_LEFT", line::THICK_TOP_LEFT),
    ("LINE_BOTTOM_RIGHT", line::BOTTOM_RIGHT),
    ("LINE_ROUNDED_BOTTOM_RIGHT", line::ROUNDED_BOTTOM_RIGHT),
    ("LINE_DOUBLE_BOTTOM_RIGHT", line::DOUBLE_BOTTOM_RIGHT),
    ("LINE_THICK_BOTTOM_RIGHT", line::THICK_BOTTOM_RIGHT),
    ("LINE_BOTTOM_LEFT", line::BOTTOM_LEFT),
    ("LINE_ROUNDED_BOTTOM_LEFT", line::ROUNDED_BOTTOM_LEFT),
    ("LINE_DOUBLE_BOTTOM_LEFT", line::DOUBLE_BOTTOM_LEFT),
    ("LINE_THICK_BOTTOM_LEFT", line::THICK_BOTTOM_LEFT),
    ("LINE_VERTICAL_LEFT", line::VERTICAL_LEFT),
    ("LINE_DOUBLE_VERTICAL_LEFT", line::DOUBLE_VERTICAL_LEFT),
    ("LINE_THICK_VERTICAL_LEFT", line::THICK_VERTICAL_LEFT),
    ("LINE_VERTICAL_RIGHT", line::VERTICAL_RIGHT),
    ("LINE_DOUBLE_VERTICAL_RIGHT", line::DOUBLE_VERTICAL_RIGHT),
    ("LINE_THICK_VERTICAL_RIGHT", line::THICK_VERTICAL_RIGHT),
    ("LINE_HORIZONTAL_DOWN", line::HORIZONTAL_DOWN),
    ("LINE_DOUBLE_HORIZONTAL_DOWN", line::DOUBLE_HORIZONTAL_DOWN),
    ("LINE_THICK_HORIZONTAL_DOWN", line::THICK_HORIZONTAL_DOWN),
    ("LINE_HORIZONTAL_UP", line::HORIZONTAL_UP),
    ("LINE_DOUBLE_HORIZONTAL_UP", line::DOUBLE_HORIZONTAL_UP),
    ("LINE_THICK_HORIZONTAL_UP", line::THICK_HORIZONTAL_UP),
    ("LINE_CROSS", line::CROSS),
    ("LINE_DOUBLE_CROSS", line::DOUBLE_CROSS),
    ("LINE_THICK_CROSS", line::THICK_CROSS),
];

/// `symbols::scrollbar` set constants.
const SCROLLBAR_SETS: &[(&str, scrollbar::Set<'static>)] = &[
    ("SCROLLBAR_DOUBLE_VERTICAL", scrollbar::DOUBLE_VERTICAL),
    ("SCROLLBAR_DOUBLE_HORIZONTAL", scrollbar::DOUBLE_HORIZONTAL),
    ("SCROLLBAR_VERTICAL", scrollbar::VERTICAL),
    ("SCROLLBAR_HORIZONTAL", scrollbar::HORIZONTAL),
];

/// `symbols::shade` string constants.
const SHADE_SYMBOLS: &[(&str, &str)] = &[
    ("SHADE_EMPTY", shade::EMPTY),
    ("SHADE_LIGHT", shade::LIGHT),
    ("SHADE_MEDIUM", shade::MEDIUM),
    ("SHADE_DARK", shade::DARK),
    ("SHADE_FULL", shade::FULL),
];

/// `symbols::half_block` character constants.
const HALF_BLOCK_SYMBOLS: &[(&str, char)] = &[
    ("HALF_BLOCK_UPPER", half_block::UPPER),
    ("HALF_BLOCK_LOWER", half_block::LOWER),
    ("HALF_BLOCK_FULL", half_block::FULL),
];

// ─── Registration ────────────────────────────────────────────────────────────

/// Register the `symbols` classes, the `MergeStrategy` enum and all constants.
pub fn register_symbols(py: Python<'_>, m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<BorderSet>()?;
    m.add_class::<BlockSet>()?;
    m.add_class::<BarSet>()?;
    m.add_class::<LineSet>()?;
    m.add_class::<ScrollbarSet>()?;
    m.add_class::<MergeStrategy>()?;

    // Plain string constants.
    for &(name, value) in BAR_SYMBOLS
        .iter()
        .chain(BLOCK_SYMBOLS)
        .chain(BORDER_SYMBOLS)
        .chain(LINE_SYMBOLS)
        .chain(SHADE_SYMBOLS)
    {
        m.add(name, value)?;
    }
    for &(name, value) in HALF_BLOCK_SYMBOLS {
        m.add(name, value.to_string())?;
    }

    // Set constants (immutable Python objects).
    // `bar`, `block` and `scrollbar` sets are only `Clone`; `border` and
    // `line` sets are `Copy`, so they are dereferenced instead of cloned.
    for (name, set) in BAR_SETS {
        m.add(*name, Py::new(py, BarSet::from_set(set.clone()))?)?;
    }
    for (name, set) in BLOCK_SETS {
        m.add(*name, Py::new(py, BlockSet::from_set(set.clone()))?)?;
    }
    for (name, set) in BORDER_SETS {
        m.add(*name, Py::new(py, BorderSet::from_set(*set))?)?;
    }
    for (name, set) in LINE_SETS {
        m.add(*name, Py::new(py, LineSet::from_set(*set))?)?;
    }
    for (name, set) in SCROLLBAR_SETS {
        m.add(*name, Py::new(py, ScrollbarSet::from_set(set.clone()))?)?;
    }

    // Marker dot (also re-exported upstream as `symbols::DOT`).
    m.add("DOT", ratatui::symbols::DOT)?;

    // Character array constants, exposed as lists of one-character strings.
    m.add(
        "BRAILLE",
        braille::BRAILLE
            .iter()
            .map(|c| c.to_string())
            .collect::<Vec<_>>(),
    )?;
    m.add(
        "PIXEL_QUADRANTS",
        pixel::QUADRANTS
            .iter()
            .map(|c| c.to_string())
            .collect::<Vec<_>>(),
    )?;
    m.add(
        "PIXEL_SEXTANTS",
        pixel::SEXTANTS
            .iter()
            .map(|c| c.to_string())
            .collect::<Vec<_>>(),
    )?;
    m.add(
        "PIXEL_OCTANTS",
        pixel::OCTANTS
            .iter()
            .map(|c| c.to_string())
            .collect::<Vec<_>>(),
    )?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    /// The 134 documented constant paths collapse to 133 unique Python names.
    #[test]
    fn constant_names_are_unique() {
        let mut names = HashSet::new();
        for &(name, _) in BAR_SYMBOLS
            .iter()
            .chain(BLOCK_SYMBOLS)
            .chain(BORDER_SYMBOLS)
            .chain(LINE_SYMBOLS)
            .chain(SHADE_SYMBOLS)
        {
            assert!(names.insert(name), "duplicate symbol constant {name}");
        }
        for &(name, _) in HALF_BLOCK_SYMBOLS {
            assert!(names.insert(name), "duplicate symbol constant {name}");
        }
        for &(name, _) in BAR_SETS {
            assert!(names.insert(name), "duplicate symbol constant {name}");
        }
        for &(name, _) in BLOCK_SETS {
            assert!(names.insert(name), "duplicate symbol constant {name}");
        }
        for &(name, _) in BORDER_SETS {
            assert!(names.insert(name), "duplicate symbol constant {name}");
        }
        for &(name, _) in LINE_SETS {
            assert!(names.insert(name), "duplicate symbol constant {name}");
        }
        for &(name, _) in SCROLLBAR_SETS {
            assert!(names.insert(name), "duplicate symbol constant {name}");
        }
        assert!(names.insert("DOT"));
        assert!(names.insert("BRAILLE"));
        assert!(names.insert("PIXEL_QUADRANTS"));
        assert!(names.insert("PIXEL_SEXTANTS"));
        assert!(names.insert("PIXEL_OCTANTS"));
        // 10 bar + 10 block + 37 border + 1 braille + 1 dot + 3 half block
        // + 59 line + 3 pixel + 4 scrollbar + 5 shade = 133 unique names.
        assert_eq!(names.len(), 133);
    }

    #[test]
    fn border_set_roundtrip() {
        let set = BorderSet::from_set(border::ROUNDED);
        assert_eq!(set.top_left, "╭");
        assert_eq!(set.horizontal_bottom, "─");
        let upstream = set.to_ratatui();
        assert_eq!(upstream, border::ROUNDED);
        assert_eq!(
            BorderSet::new(None, None, None, None, None, None, None, None),
            BorderSet::from_set(border::PLAIN)
        );
    }

    #[test]
    fn merge_strategy_matches_upstream() {
        assert_eq!(MergeStrategy::Replace.merge("│", "━"), "━");
        assert_eq!(MergeStrategy::Exact.merge("│", "─"), "┼");
        assert_eq!(MergeStrategy::Fuzzy.merge("┘", "╔"), "╬");
    }
}
