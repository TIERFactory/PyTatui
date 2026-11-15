//! Python bindings for ratatui's layout primitives.

// PyO3's `from_py_object` opt-in generates a `clone()` for `#[pyclass]` wrappers;
// clippy 1.99+ flags that generated clone for wrappers that also derive `Copy`.
#![allow(clippy::clone_on_copy)]

use pyo3::IntoPyObjectExt;
use pyo3::exceptions::{PyOverflowError, PyTypeError, PyValueError};
use pyo3::prelude::*;
use ratatui::layout::{
    Columns as RColumns, Constraint as RConstraint, Direction as RDirection, Flex as RFlex,
    HorizontalAlignment as RHorizontalAlignment, Layout as RLayout, Margin as RMargin,
    Offset as ROffset, Position as RPosition, Positions as RPositions, Rect as RRect,
    Rows as RRows, Size as RSize, Spacing as RSpacing, VerticalAlignment as RVerticalAlignment,
};

// ─── Rect ─────────────────────────────────────────────────────────────────────

/// A rectangular region on the terminal screen.
///
/// ```python
/// from pytatui import Rect
///
/// r = Rect(0, 0, 80, 24)
/// inner = r.inner(1, 1)  # shrink by margin
/// ```
#[pyclass(module = "pytatui", skip_from_py_object)]
#[derive(Clone, Debug, Copy)]
pub struct Rect {
    pub(crate) inner: RRect,
}

#[pymethods]
impl Rect {
    #[new]
    pub fn new(x: u16, y: u16, width: u16, height: u16) -> Self {
        Self {
            inner: RRect::new(x, y, width, height),
        }
    }

    #[classattr]
    const ZERO: Self = Self { inner: RRect::ZERO };
    #[classattr]
    const MIN: Self = Self { inner: RRect::MIN };
    #[classattr]
    const MAX: Self = Self { inner: RRect::MAX };

    #[getter]
    pub fn x(&self) -> u16 {
        self.inner.x
    }
    #[getter]
    pub fn y(&self) -> u16 {
        self.inner.y
    }
    #[getter]
    pub fn width(&self) -> u16 {
        self.inner.width
    }
    #[getter]
    pub fn height(&self) -> u16 {
        self.inner.height
    }
    #[getter]
    pub fn right(&self) -> u16 {
        self.inner.right()
    }
    #[getter]
    pub fn bottom(&self) -> u16 {
        self.inner.bottom()
    }
    #[getter]
    pub fn left(&self) -> u16 {
        self.inner.left()
    }
    #[getter]
    pub fn top(&self) -> u16 {
        self.inner.top()
    }

    pub fn area(&self) -> u32 {
        self.inner.area()
    }
    pub fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }

    /// Shrink by a `Margin`, or by separate horizontal and vertical amounts.
    #[pyo3(signature = (horizontal=None, vertical=None, *, margin=None))]
    pub fn inner(
        &self,
        horizontal: Option<&Bound<'_, PyAny>>,
        vertical: Option<u16>,
        margin: Option<&Margin>,
    ) -> PyResult<Rect> {
        if let Some(margin) = margin {
            if horizontal.is_some() || vertical.is_some() {
                return Err(PyTypeError::new_err(
                    "margin cannot be combined with horizontal or vertical",
                ));
            }
            return Ok(Rect {
                inner: self.inner.inner(margin.inner),
            });
        }
        let margin = match horizontal {
            Some(value) => {
                if let Ok(margin) = value.extract::<PyRef<'_, Margin>>() {
                    if vertical.is_some() {
                        return Err(PyTypeError::new_err(
                            "vertical cannot be supplied with a Margin",
                        ));
                    }
                    margin.inner
                } else {
                    RMargin::new(value.extract::<u16>()?, vertical.unwrap_or(1))
                }
            }
            None => RMargin::new(1, vertical.unwrap_or(1)),
        };
        Ok(Rect {
            inner: self.inner.inner(margin),
        })
    }

    /// Return the rect grown by `margin` on every side.
    ///
    /// The result may extend beyond the buffer; use `clamp()` to constrain it.
    pub fn outer(&self, margin: &Margin) -> Rect {
        Rect {
            inner: self.inner.outer(margin.inner),
        }
    }

    /// Move the rect by `offset` without changing its size.
    ///
    /// Positive x moves right, negative left; positive y moves down, negative up.
    pub fn offset(&self, offset: &Offset) -> Rect {
        Rect {
            inner: self.inner.offset(offset.inner),
        }
    }

    /// Resize the rect to `size`, keeping the top-left corner.
    pub fn resize(&self, size: &Size) -> Rect {
        Rect {
            inner: self.inner.resize(size.inner),
        }
    }

    /// True when this rect and `other` overlap.
    pub fn intersects(&self, other: &Rect) -> bool {
        self.inner.intersects(other.inner)
    }

    /// Move/resize this rect so that it fits inside `other`.
    ///
    /// Unlike `intersection()`, this keeps the rect intact and only repositions it.
    pub fn clamp(&self, other: &Rect) -> Rect {
        Rect {
            inner: self.inner.clamp(other.inner),
        }
    }

    /// One `Rect` of height 1 per row, top to bottom.
    pub fn rows(&self) -> Vec<Rect> {
        self.inner.rows().map(|r| Rect { inner: r }).collect()
    }

    /// One `Rect` of width 1 per column, left to right.
    pub fn columns(&self) -> Vec<Rect> {
        self.inner.columns().map(|r| Rect { inner: r }).collect()
    }

    /// Every cell position within the rect, in row-major order.
    pub fn positions(&self) -> Vec<Position> {
        self.inner
            .positions()
            .map(|p| Position { inner: p })
            .collect()
    }

    /// Iterate over rows without first allocating a list.
    pub fn iter_rows(&self) -> Rows {
        Rows::new(self)
    }

    /// Iterate over columns without first allocating a list.
    pub fn iter_columns(&self) -> Columns {
        Columns::new(self)
    }

    /// Iterate over positions without first allocating a list.
    pub fn iter_positions(&self) -> Positions {
        Positions::new(self)
    }

    /// The top-left corner of the rect as a `Position`.
    pub fn as_position(&self) -> Position {
        Position {
            inner: self.inner.as_position(),
        }
    }

    /// The size of the rect as a `Size`.
    pub fn as_size(&self) -> Size {
        Size {
            inner: self.inner.as_size(),
        }
    }

    /// Center a rect of the given width / constraint inside this rect.
    ///
    /// `constraint` may be a `Constraint` or an `int` (treated as `Constraint.length`).
    pub fn centered_horizontally(&self, constraint: &Bound<'_, PyAny>) -> PyResult<Rect> {
        let constraint = constraint_arg(constraint)?;
        Ok(Rect {
            inner: self.inner.centered_horizontally(constraint),
        })
    }

    /// Center a rect of the given height / constraint inside this rect.
    ///
    /// `constraint` may be a `Constraint` or an `int` (treated as `Constraint.length`).
    pub fn centered_vertically(&self, constraint: &Bound<'_, PyAny>) -> PyResult<Rect> {
        let constraint = constraint_arg(constraint)?;
        Ok(Rect {
            inner: self.inner.centered_vertically(constraint),
        })
    }

    /// Center a rect horizontally and vertically inside this rect.
    ///
    /// Both arguments may be a `Constraint` or an `int` (treated as `Constraint.length`).
    pub fn centered(
        &self,
        horizontal_constraint: &Bound<'_, PyAny>,
        vertical_constraint: &Bound<'_, PyAny>,
    ) -> PyResult<Rect> {
        let horizontal = constraint_arg(horizontal_constraint)?;
        let vertical = constraint_arg(vertical_constraint)?;
        Ok(Rect {
            inner: self.inner.centered(horizontal, vertical),
        })
    }

    /// Split this rect using `layout` and return the resulting rects.
    ///
    /// Equivalent to `layout.split(rect)`.
    pub fn layout_vec(&self, layout: &Layout) -> Vec<Rect> {
        if layout.constraints.is_empty() {
            return Vec::new();
        }
        layout
            .to_ratatui()
            .split(self.inner)
            .iter()
            .map(|r| Rect { inner: *r })
            .collect()
    }

    /// Shift the rect right by `offset` and shrink its width by the same amount.
    pub fn indent_x(&self, offset: u16) -> Rect {
        Rect {
            inner: RRect {
                x: self.inner.x.saturating_add(offset),
                width: self.inner.width.saturating_sub(offset),
                ..self.inner
            },
        }
    }

    /// Test whether `other` is inside this rect.
    ///
    /// `other` may be a `Rect` (fully contained) or a `Position` (point contained,
    /// matching upstream `Rect::contains(Position)`).
    pub fn contains(&self, other: &Bound<'_, PyAny>) -> PyResult<bool> {
        if let Ok(position) = other.extract::<PyRef<'_, Position>>() {
            return Ok(self.inner.contains(position.inner));
        }
        if let Ok(rect) = other.extract::<PyRef<'_, Rect>>() {
            let inner = rect.inner;
            return Ok(inner.x >= self.inner.x
                && inner.y >= self.inner.y
                && inner.right() <= self.inner.right()
                && inner.bottom() <= self.inner.bottom());
        }
        Err(PyTypeError::new_err(
            "contains() expects a Position or a Rect",
        ))
    }

    pub fn intersection(&self, other: &Rect) -> Option<Rect> {
        let i = self.inner.intersection(other.inner);
        if i.is_empty() {
            None
        } else {
            Some(Rect { inner: i })
        }
    }

    /// Return the upstream intersection, including its empty geometry.
    pub fn intersection_rect(&self, other: &Rect) -> Rect {
        Rect {
            inner: self.inner.intersection(other.inner),
        }
    }

    pub fn union(&self, other: &Rect) -> Rect {
        Rect {
            inner: self.inner.union(other.inner),
        }
    }

    fn __repr__(&self) -> String {
        format!(
            "Rect(x={}, y={}, width={}, height={})",
            self.inner.x, self.inner.y, self.inner.width, self.inner.height
        )
    }
    fn __eq__(&self, other: &Rect) -> bool {
        self.inner == other.inner
    }
    fn __add__(&self, offset: &Offset) -> Rect {
        self.offset(offset)
    }
    fn __radd__(&self, offset: &Offset) -> Rect {
        self.offset(offset)
    }
    fn __sub__(&self, offset: &Offset) -> Rect {
        Rect {
            inner: self.inner - offset.inner,
        }
    }
}

// ─── Constraint ───────────────────────────────────────────────────────────────

/// A sizing rule for layout children.
///
/// ```python
/// from pytatui import Constraint
///
/// fixed = Constraint.length(20)
/// pct   = Constraint.percentage(50)
/// fill  = Constraint.fill(1)
/// ```
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Debug)]
pub struct Constraint {
    pub(crate) inner: RConstraint,
}

#[pymethods]
impl Constraint {
    #[staticmethod]
    pub fn length(n: u16) -> Self {
        Self {
            inner: RConstraint::Length(n),
        }
    }
    #[staticmethod]
    pub fn percentage(pct: u16) -> Self {
        Self {
            inner: RConstraint::Percentage(pct),
        }
    }
    #[staticmethod]
    pub fn fill(n: u16) -> Self {
        Self {
            inner: RConstraint::Fill(n),
        }
    }
    #[staticmethod]
    pub fn min(n: u16) -> Self {
        Self {
            inner: RConstraint::Min(n),
        }
    }
    #[staticmethod]
    pub fn max(n: u16) -> Self {
        Self {
            inner: RConstraint::Max(n),
        }
    }
    #[staticmethod]
    pub fn ratio(num: u32, den: u32) -> Self {
        Self {
            inner: RConstraint::Ratio(num, den),
        }
    }

    /// Resolve this constraint against an available `length` and return the size.
    ///
    /// Mirrors upstream `Constraint::apply` (deprecated upstream but still the
    /// documented single-constraint resolution rule).
    pub fn apply(&self, length: u16) -> u16 {
        match self.inner {
            RConstraint::Percentage(p) => {
                let p = f32::from(p) / 100.0;
                let length = f32::from(length);
                (p * length).min(length) as u16
            }
            RConstraint::Ratio(numerator, denominator) => {
                // Avoid division by zero: 0/0 -> 0 and x/0 -> x for x != 0.
                let percentage = numerator as f32 / denominator.max(1) as f32;
                let length = f32::from(length);
                (percentage * length).min(length) as u16
            }
            RConstraint::Length(l) | RConstraint::Fill(l) => length.min(l),
            RConstraint::Max(m) => length.min(m),
            RConstraint::Min(m) => length.max(m),
        }
    }

    /// Build a list of `Constraint.length` values.
    #[staticmethod]
    pub fn from_lengths(lengths: Vec<u16>) -> Vec<Constraint> {
        lengths.into_iter().map(Constraint::length).collect()
    }

    /// Build a list of `Constraint.ratio` values from `(numerator, denominator)` pairs.
    #[staticmethod]
    pub fn from_ratios(ratios: Vec<(u32, u32)>) -> Vec<Constraint> {
        ratios
            .into_iter()
            .map(|(num, den)| Constraint::ratio(num, den))
            .collect()
    }

    /// Build a list of `Constraint.percentage` values.
    #[staticmethod]
    pub fn from_percentages(percentages: Vec<u16>) -> Vec<Constraint> {
        percentages
            .into_iter()
            .map(Constraint::percentage)
            .collect()
    }

    /// Build a list of `Constraint.max` values.
    #[staticmethod]
    pub fn from_maxes(maxes: Vec<u16>) -> Vec<Constraint> {
        maxes.into_iter().map(Constraint::max).collect()
    }

    /// Build a list of `Constraint.min` values.
    #[staticmethod]
    pub fn from_mins(mins: Vec<u16>) -> Vec<Constraint> {
        mins.into_iter().map(Constraint::min).collect()
    }

    /// Build a list of `Constraint.fill` values.
    #[staticmethod]
    pub fn from_fills(proportional_factors: Vec<u16>) -> Vec<Constraint> {
        proportional_factors
            .into_iter()
            .map(Constraint::fill)
            .collect()
    }

    /// The constraint variant, in lowercase.
    #[getter]
    pub fn kind(&self) -> &'static str {
        match self.inner {
            RConstraint::Length(_) => "length",
            RConstraint::Percentage(_) => "percentage",
            RConstraint::Fill(_) => "fill",
            RConstraint::Min(_) => "min",
            RConstraint::Max(_) => "max",
            RConstraint::Ratio(_, _) => "ratio",
        }
    }

    /// The amount, or `(numerator, denominator)` for a ratio.
    #[getter]
    pub fn value(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        match self.inner {
            RConstraint::Length(n)
            | RConstraint::Percentage(n)
            | RConstraint::Fill(n)
            | RConstraint::Min(n)
            | RConstraint::Max(n) => n.into_py_any(py),
            RConstraint::Ratio(numerator, denominator) => (numerator, denominator).into_py_any(py),
        }
    }

    fn __repr__(&self) -> String {
        format!("Constraint({:?})", self.inner)
    }
    fn __eq__(&self, other: &Constraint) -> bool {
        self.inner == other.inner
    }
}

// ─── Direction ────────────────────────────────────────────────────────────────

/// Split axis for a Layout.
#[pyclass(module = "pytatui", eq, eq_int, from_py_object)]
#[derive(Clone, Debug, PartialEq)]
pub enum Direction {
    Horizontal,
    Vertical,
}

impl Direction {
    pub(crate) fn to_ratatui(&self) -> RDirection {
        match self {
            Direction::Horizontal => RDirection::Horizontal,
            Direction::Vertical => RDirection::Vertical,
        }
    }
}

#[pymethods]
impl Direction {
    /// The perpendicular direction: `Horizontal` -> `Vertical` and vice versa.
    pub fn perpendicular(&self) -> Direction {
        match self {
            Direction::Horizontal => Direction::Vertical,
            Direction::Vertical => Direction::Horizontal,
        }
    }
}

// ─── Alignment ────────────────────────────────────────────────────────────────

/// Horizontal alignment for text and widgets.
#[pyclass(module = "pytatui", eq, eq_int, from_py_object)]
#[derive(Clone, Debug, PartialEq)]
pub enum Alignment {
    Left,
    Center,
    Right,
}

/// Horizontal content alignment (ratatui 0.30 name for `Alignment`).
///
/// Kept as a separate class so the legacy `Alignment` binding stays unchanged.
#[pyclass(module = "pytatui", eq, eq_int, from_py_object)]
#[derive(Clone, Debug, PartialEq)]
pub enum HorizontalAlignment {
    Left,
    Center,
    Right,
}

impl HorizontalAlignment {
    /// Convert to the upstream alignment value.
    #[allow(dead_code)] // cross-module helper for widget bindings
    pub(crate) fn to_ratatui(&self) -> RHorizontalAlignment {
        match self {
            HorizontalAlignment::Left => RHorizontalAlignment::Left,
            HorizontalAlignment::Center => RHorizontalAlignment::Center,
            HorizontalAlignment::Right => RHorizontalAlignment::Right,
        }
    }
}

#[pymethods]
impl HorizontalAlignment {
    fn __repr__(&self) -> String {
        format!("HorizontalAlignment.{:?}", self)
    }
}

/// Vertical content alignment.
#[pyclass(module = "pytatui", eq, eq_int, from_py_object)]
#[derive(Clone, Debug, PartialEq)]
pub enum VerticalAlignment {
    Top,
    Center,
    Bottom,
}

impl VerticalAlignment {
    /// Convert to the upstream alignment value.
    #[allow(dead_code)] // cross-module helper for widget bindings
    pub(crate) fn to_ratatui(&self) -> RVerticalAlignment {
        match self {
            VerticalAlignment::Top => RVerticalAlignment::Top,
            VerticalAlignment::Center => RVerticalAlignment::Center,
            VerticalAlignment::Bottom => RVerticalAlignment::Bottom,
        }
    }
}

#[pymethods]
impl VerticalAlignment {
    fn __repr__(&self) -> String {
        format!("VerticalAlignment.{:?}", self)
    }
}

// ─── Flex ─────────────────────────────────────────────────────────────────────

/// Flex justification mode for a `Layout`.
///
/// ```python
/// from pytatui import Flex, Layout, Constraint
///
/// row = Layout.horizontal([Constraint.length(10)]).flex(Flex.Center)
/// ```
#[pyclass(module = "pytatui", eq, eq_int, from_py_object)]
#[derive(Clone, Debug, PartialEq)]
pub enum Flex {
    Legacy,
    Start,
    End,
    Center,
    SpaceBetween,
    SpaceEvenly,
    SpaceAround,
}

impl Flex {
    /// Convert to the upstream flex value.
    pub(crate) fn to_ratatui(&self) -> RFlex {
        match self {
            Flex::Legacy => RFlex::Legacy,
            Flex::Start => RFlex::Start,
            Flex::End => RFlex::End,
            Flex::Center => RFlex::Center,
            Flex::SpaceBetween => RFlex::SpaceBetween,
            Flex::SpaceEvenly => RFlex::SpaceEvenly,
            Flex::SpaceAround => RFlex::SpaceAround,
        }
    }
}

#[pymethods]
impl Flex {
    fn __repr__(&self) -> String {
        format!("Flex.{:?}", self)
    }
}

// ─── Margin / Offset / Position / Size / Spacing ──────────────────────────────

/// Spacing around a rectangular area.
///
/// `horizontal` is applied to the left and right, `vertical` to the top and bottom.
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Debug, Copy, PartialEq)]
pub struct Margin {
    pub(crate) inner: RMargin,
}

#[pymethods]
impl Margin {
    /// Create a margin with the given horizontal and vertical spacing.
    #[new]
    pub fn new(horizontal: u16, vertical: u16) -> Self {
        Self {
            inner: RMargin::new(horizontal, vertical),
        }
    }

    /// Spacing applied to the left and right sides.
    #[getter]
    pub fn horizontal(&self) -> u16 {
        self.inner.horizontal
    }
    /// Spacing applied to the top and bottom sides.
    #[getter]
    pub fn vertical(&self) -> u16 {
        self.inner.vertical
    }

    fn __repr__(&self) -> String {
        format!(
            "Margin(horizontal={}, vertical={})",
            self.inner.horizontal, self.inner.vertical
        )
    }
    fn __eq__(&self, other: &Margin) -> bool {
        self.inner == other.inner
    }
}

/// A relative movement of a `Rect` (positive x/y move right/down).
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Debug, Copy, PartialEq)]
pub struct Offset {
    pub(crate) inner: ROffset,
}

#[pymethods]
impl Offset {
    /// Create an offset; positive values move right/down, negative left/up.
    #[new]
    pub fn new(x: i32, y: i32) -> Self {
        Self {
            inner: ROffset::new(x, y),
        }
    }

    #[classattr]
    const ZERO: Self = Self {
        inner: ROffset::ZERO,
    };
    #[classattr]
    const MIN: Self = Self {
        inner: ROffset::MIN,
    };
    #[classattr]
    const MAX: Self = Self {
        inner: ROffset::MAX,
    };

    /// Horizontal movement (positive moves right).
    #[getter]
    pub fn x(&self) -> i32 {
        self.inner.x
    }
    /// Vertical movement (positive moves down).
    #[getter]
    pub fn y(&self) -> i32 {
        self.inner.y
    }

    fn __repr__(&self) -> String {
        format!("Offset(x={}, y={})", self.inner.x, self.inner.y)
    }
    fn __eq__(&self, other: &Offset) -> bool {
        self.inner == other.inner
    }
    fn __neg__(&self) -> PyResult<Offset> {
        let x = self
            .inner
            .x
            .checked_neg()
            .ok_or_else(|| PyOverflowError::new_err("offset component cannot be negated"))?;
        let y = self
            .inner
            .y
            .checked_neg()
            .ok_or_else(|| PyOverflowError::new_err("offset component cannot be negated"))?;
        Ok(Offset {
            inner: ROffset::new(x, y),
        })
    }
}

/// A point in the terminal coordinate system (origin is the top-left corner).
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Debug, Copy, PartialEq)]
pub struct Position {
    pub(crate) inner: RPosition,
}

#[pymethods]
impl Position {
    /// Create a position from x/y coordinates (origin is the top-left corner).
    #[new]
    pub fn new(x: u16, y: u16) -> Self {
        Self {
            inner: RPosition::new(x, y),
        }
    }

    #[classattr]
    const ORIGIN: Self = Self {
        inner: RPosition::ORIGIN,
    };
    #[classattr]
    const MIN: Self = Self {
        inner: RPosition::MIN,
    };
    #[classattr]
    const MAX: Self = Self {
        inner: RPosition::MAX,
    };

    /// The x coordinate (column).
    #[getter]
    pub fn x(&self) -> u16 {
        self.inner.x
    }
    /// The y coordinate (row).
    #[getter]
    pub fn y(&self) -> u16 {
        self.inner.y
    }

    /// Move the position by `offset`, clamping to the `u16` range.
    pub fn offset(&self, offset: &Offset) -> Position {
        Position {
            inner: self.inner.offset(offset.inner),
        }
    }

    fn __repr__(&self) -> String {
        format!("Position(x={}, y={})", self.inner.x, self.inner.y)
    }
    fn __eq__(&self, other: &Position) -> bool {
        self.inner == other.inner
    }
    fn __add__(&self, offset: &Offset) -> Position {
        self.offset(offset)
    }
    fn __radd__(&self, offset: &Offset) -> Position {
        self.offset(offset)
    }
    fn __sub__(&self, offset: &Offset) -> Position {
        Position {
            inner: self.inner - offset.inner,
        }
    }
}

/// A width/height pair in terminal cells.
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Debug, Copy, PartialEq)]
pub struct Size {
    pub(crate) inner: RSize,
}

#[pymethods]
impl Size {
    /// Create a size from a width and height in cells.
    #[new]
    pub fn new(width: u16, height: u16) -> Self {
        Self {
            inner: RSize::new(width, height),
        }
    }

    #[classattr]
    const ZERO: Self = Self { inner: RSize::ZERO };
    #[classattr]
    const MIN: Self = Self { inner: RSize::MIN };
    #[classattr]
    const MAX: Self = Self { inner: RSize::MAX };

    /// The zero size.
    #[staticmethod]
    pub fn zero() -> Self {
        Self { inner: RSize::ZERO }
    }

    /// The width in columns.
    #[getter]
    pub fn width(&self) -> u16 {
        self.inner.width
    }
    /// The height in rows.
    #[getter]
    pub fn height(&self) -> u16 {
        self.inner.height
    }

    /// Total number of cells covered by this size.
    pub fn area(&self) -> u32 {
        self.inner.area()
    }

    fn __repr__(&self) -> String {
        format!(
            "Size(width={}, height={})",
            self.inner.width, self.inner.height
        )
    }
    fn __eq__(&self, other: &Size) -> bool {
        self.inner == other.inner
    }
}

/// Spacing between layout segments: positive (`space`) or negative (`overlap`).
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Debug, PartialEq)]
pub struct Spacing {
    pub(crate) inner: RSpacing,
}

impl Spacing {
    /// Convert to the upstream spacing value.
    pub(crate) fn to_ratatui(&self) -> RSpacing {
        self.inner.clone()
    }
}

#[pymethods]
impl Spacing {
    /// Positive spacing between segments.
    #[staticmethod]
    pub fn space(n: u16) -> Self {
        Self {
            inner: RSpacing::Space(n),
        }
    }

    /// Negative spacing: segments overlap by `n` cells.
    #[staticmethod]
    pub fn overlap(n: u16) -> Self {
        Self {
            inner: RSpacing::Overlap(n),
        }
    }

    /// The spacing amount (always positive; see `is_overlap`).
    #[getter]
    pub fn value(&self) -> u16 {
        match self.inner {
            RSpacing::Space(n) | RSpacing::Overlap(n) => n,
        }
    }

    /// True for positive spacing.
    pub fn is_space(&self) -> bool {
        matches!(self.inner, RSpacing::Space(_))
    }

    /// True for negative (overlapping) spacing.
    pub fn is_overlap(&self) -> bool {
        matches!(self.inner, RSpacing::Overlap(_))
    }

    fn __repr__(&self) -> String {
        match self.inner {
            RSpacing::Space(n) => format!("Spacing.space({n})"),
            RSpacing::Overlap(n) => format!("Spacing.overlap({n})"),
        }
    }
    fn __eq__(&self, other: &Spacing) -> bool {
        self.inner == other.inner
    }
}

// ─── Columns / Rows / Positions ───────────────────────────────────────────────

/// Lazy iterator yielding one `Rect` of width 1 per column.
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Debug)]
pub struct Columns {
    pub(crate) inner: RRect,
    index: usize,
}

#[pymethods]
impl Columns {
    /// Build a column iterator view over `rect`.
    #[new]
    pub fn new(rect: &Rect) -> Self {
        Self {
            inner: rect.inner,
            index: 0,
        }
    }

    /// Collect every column, independent of the current iterator position.
    pub fn to_list(&self) -> Vec<Rect> {
        RColumns::new(self.inner)
            .map(|r| Rect { inner: r })
            .collect()
    }

    fn __len__(&self) -> usize {
        self.inner.width as usize - self.index
    }

    fn __iter__(slf: PyRef<'_, Self>) -> PyRef<'_, Self> {
        slf
    }

    fn __next__(&mut self) -> Option<Rect> {
        if self.index >= self.inner.width as usize {
            return None;
        }
        let column = RRect::new(
            self.inner.x + self.index as u16,
            self.inner.y,
            1,
            self.inner.height,
        );
        self.index += 1;
        Some(Rect { inner: column })
    }

    fn __repr__(&self) -> String {
        format!("Columns({:?})", self.inner)
    }
}

/// Lazy iterator yielding one `Rect` of height 1 per row.
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Debug)]
pub struct Rows {
    pub(crate) inner: RRect,
    index: usize,
}

#[pymethods]
impl Rows {
    /// Build a row iterator view over `rect`.
    #[new]
    pub fn new(rect: &Rect) -> Self {
        Self {
            inner: rect.inner,
            index: 0,
        }
    }

    /// Collect every row, independent of the current iterator position.
    pub fn to_list(&self) -> Vec<Rect> {
        RRows::new(self.inner).map(|r| Rect { inner: r }).collect()
    }

    fn __len__(&self) -> usize {
        self.inner.height as usize - self.index
    }

    fn __iter__(slf: PyRef<'_, Self>) -> PyRef<'_, Self> {
        slf
    }

    fn __next__(&mut self) -> Option<Rect> {
        if self.index >= self.inner.height as usize {
            return None;
        }
        let row = RRect::new(
            self.inner.x,
            self.inner.y + self.index as u16,
            self.inner.width,
            1,
        );
        self.index += 1;
        Some(Rect { inner: row })
    }

    fn __repr__(&self) -> String {
        format!("Rows({:?})", self.inner)
    }
}

/// Lazy iterator yielding every cell `Position` in a rectangle.
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Debug)]
pub struct Positions {
    pub(crate) inner: RRect,
    index: usize,
}

#[pymethods]
impl Positions {
    /// Build a position iterator view over `rect`.
    #[new]
    pub fn new(rect: &Rect) -> Self {
        Self {
            inner: rect.inner,
            index: 0,
        }
    }

    /// Collect every position, independent of the current iterator position.
    pub fn to_list(&self) -> Vec<Position> {
        RPositions::new(self.inner)
            .map(|p| Position { inner: p })
            .collect()
    }

    fn __len__(&self) -> usize {
        self.inner.area() as usize - self.index
    }

    fn __iter__(slf: PyRef<'_, Self>) -> PyRef<'_, Self> {
        slf
    }

    fn __next__(&mut self) -> Option<Position> {
        if self.index >= self.inner.area() as usize {
            return None;
        }
        let width = self.inner.width as usize;
        let position = RPosition::new(
            self.inner.x + (self.index % width) as u16,
            self.inner.y + (self.index / width) as u16,
        );
        self.index += 1;
        Some(Position { inner: position })
    }

    fn __repr__(&self) -> String {
        format!("Positions({:?})", self.inner)
    }
}

// ─── Layout ───────────────────────────────────────────────────────────────────

/// A layout engine that splits a `Rect` into child `Rect`s.
///
/// ```python
/// from pytatui import Layout, Constraint, Direction, Rect
///
/// area = Rect(0, 0, 80, 24)
/// header, body, footer = (
///     Layout()
///     .direction(Direction.Vertical)
///     .constraints([Constraint.length(3), Constraint.fill(1), Constraint.length(1)])
///     .split(area)
/// )
/// ```
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Debug)]
pub struct Layout {
    constraints: Vec<Constraint>,
    direction: Direction,
    margin: u16,
    horizontal_margin: Option<u16>,
    vertical_margin: Option<u16>,
    spacing: u16,
    spacing_value: Option<Spacing>,
    flex: String,
    flex_value: Option<Flex>,
}

impl Default for Layout {
    fn default() -> Self {
        Self {
            constraints: vec![],
            direction: Direction::Vertical,
            margin: 0,
            horizontal_margin: None,
            vertical_margin: None,
            spacing: 0,
            spacing_value: None,
            flex: "start".into(),
            flex_value: None,
        }
    }
}

impl Layout {
    /// Materialise the upstream `Layout` described by this builder.
    pub(crate) fn to_ratatui(&self) -> RLayout {
        let constraints: Vec<RConstraint> = self.constraints.iter().map(|c| c.inner).collect();
        let flex = match &self.flex_value {
            Some(flex) => flex.to_ratatui(),
            None => flex_from_str(&self.flex),
        };
        let mut layout = RLayout::default()
            .direction(self.direction.to_ratatui())
            .constraints(constraints)
            .margin(self.margin)
            .spacing(self.spacing)
            .flex(flex);

        if let Some(horizontal) = self.horizontal_margin {
            layout = layout.horizontal_margin(horizontal);
        }
        if let Some(vertical) = self.vertical_margin {
            layout = layout.vertical_margin(vertical);
        }
        if let Some(ref spacing) = self.spacing_value {
            layout = layout.spacing(spacing.to_ratatui());
        }
        layout
    }
}

/// Map the legacy string form of `Layout.flex_mode` onto an upstream `Flex`.
fn flex_from_str(flex: &str) -> RFlex {
    match flex {
        "legacy" => RFlex::Legacy,
        "end" => RFlex::End,
        "center" => RFlex::Center,
        "space_between" => RFlex::SpaceBetween,
        "space_evenly" => RFlex::SpaceEvenly,
        "space_around" => RFlex::SpaceAround,
        _ => RFlex::Start,
    }
}

/// Extract a constraint from either a `Constraint` or a plain integer (length).
fn constraint_arg(obj: &Bound<'_, PyAny>) -> PyResult<RConstraint> {
    if let Ok(constraint) = obj.extract::<PyRef<'_, Constraint>>() {
        return Ok(constraint.inner);
    }
    match obj.extract::<u16>() {
        Ok(length) => return Ok(RConstraint::Length(length)),
        Err(err) if err.is_instance_of::<PyOverflowError>(obj.py()) => return Err(err),
        Err(_) => {}
    }
    Err(PyTypeError::new_err(
        "expected a Constraint or an int (treated as Constraint.length)",
    ))
}

fn constraints_arg(obj: &Bound<'_, PyAny>) -> PyResult<Vec<Constraint>> {
    obj.try_iter()?
        .map(|item| {
            Ok(Constraint {
                inner: constraint_arg(&item?)?,
            })
        })
        .collect()
}

#[pymethods]
impl Layout {
    #[new]
    #[pyo3(signature = (direction=None, constraints=None))]
    pub fn new(
        direction: Option<Direction>,
        constraints: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<Self> {
        Ok(Self {
            direction: direction.unwrap_or(Direction::Vertical),
            constraints: match constraints {
                Some(values) => constraints_arg(values)?,
                None => Vec::new(),
            },
            ..Self::default()
        })
    }

    /// Create a vertical layout with the given constraints.
    #[staticmethod]
    pub fn vertical(constraints: &Bound<'_, PyAny>) -> PyResult<Layout> {
        Ok(Layout {
            constraints: constraints_arg(constraints)?,
            direction: Direction::Vertical,
            ..Layout::default()
        })
    }

    /// Create a horizontal layout with the given constraints.
    #[staticmethod]
    pub fn horizontal(constraints: &Bound<'_, PyAny>) -> PyResult<Layout> {
        Ok(Layout {
            constraints: constraints_arg(constraints)?,
            direction: Direction::Horizontal,
            ..Layout::default()
        })
    }

    pub fn constraints(&self, constraints: &Bound<'_, PyAny>) -> PyResult<Layout> {
        let mut l = self.clone();
        l.constraints = constraints_arg(constraints)?;
        Ok(l)
    }
    pub fn direction(&self, direction: &Direction) -> Layout {
        let mut l = self.clone();
        l.direction = direction.clone();
        l
    }
    /// Set both margins using an int, or set them separately with a `Margin`.
    pub fn margin(&self, margin: &Bound<'_, PyAny>) -> PyResult<Layout> {
        let mut l = self.clone();
        if let Ok(value) = margin.extract::<PyRef<'_, Margin>>() {
            l.margin = 0;
            l.horizontal_margin = Some(value.inner.horizontal);
            l.vertical_margin = Some(value.inner.vertical);
        } else {
            l.margin = margin.extract::<u16>()?;
            l.horizontal_margin = None;
            l.vertical_margin = None;
        }
        Ok(l)
    }
    /// Set the horizontal margin (overrides `margin` for the left/right sides).
    pub fn horizontal_margin(&self, horizontal: u16) -> Layout {
        let mut l = self.clone();
        l.horizontal_margin = Some(horizontal);
        l
    }
    /// Set the vertical margin (overrides `margin` for the top/bottom sides).
    pub fn vertical_margin(&self, vertical: u16) -> Layout {
        let mut l = self.clone();
        l.vertical_margin = Some(vertical);
        l
    }
    /// Set the gap (positive int), overlap (negative int), or `Spacing`.
    ///
    /// Magnitudes above 32767 are rejected because the upstream solver uses i16.
    pub fn spacing(&self, spacing: &Bound<'_, PyAny>) -> PyResult<Layout> {
        if let Ok(value) = spacing.extract::<PyRef<'_, Spacing>>() {
            if value.value() > i16::MAX as u16 {
                return Err(PyValueError::new_err(
                    "spacing magnitude must not exceed 32767",
                ));
            }
            let mut l = self.clone();
            l.spacing_value = Some((*value).clone());
            return Ok(l);
        }
        let gap = spacing.extract::<i64>().map_err(|err| {
            if err.is_instance_of::<PyTypeError>(spacing.py()) {
                PyTypeError::new_err("spacing must be an int or a Spacing value")
            } else {
                err
            }
        })?;
        if !(-32767..=32767).contains(&gap) {
            return Err(PyValueError::new_err(
                "spacing magnitude must not exceed 32767",
            ));
        }
        let mut l = self.clone();
        l.spacing = 0;
        l.spacing_value = Some(if gap < 0 {
            Spacing::overlap((-gap) as u16)
        } else {
            Spacing::space(gap as u16)
        });
        Ok(l)
    }
    /// Flex mode: "start" | "end" | "center" | "space_between" | "space_around".
    pub fn flex_mode(&self, mode: &str) -> Layout {
        let mut l = self.clone();
        l.flex = mode.to_string();
        l.flex_value = None;
        l
    }
    /// Set how excess space is distributed (`Flex`).
    pub fn flex(&self, flex: &Flex) -> Layout {
        let mut l = self.clone();
        l.flex_value = Some(flex.clone());
        l
    }

    /// Split `area` and return a list of `Rect` — one per constraint.
    pub fn split(&self, area: &Rect) -> PyResult<Vec<Rect>> {
        if self.constraints.is_empty() {
            return Ok(Vec::new());
        }
        Ok(self
            .to_ratatui()
            .split(area.inner)
            .iter()
            .map(|r| Rect { inner: *r })
            .collect())
    }

    /// Split `area` and return `(areas, spacers)` as two lists of `Rect`.
    ///
    /// `spacers` always has one more entry than `areas`: one before the first
    /// segment, one between each pair, and one after the last.
    pub fn split_with_spacers(&self, area: &Rect) -> PyResult<(Vec<Rect>, Vec<Rect>)> {
        if self.constraints.is_empty() {
            let margin = RMargin::new(
                self.horizontal_margin.unwrap_or(self.margin),
                self.vertical_margin.unwrap_or(self.margin),
            );
            return Ok((
                Vec::new(),
                vec![Rect {
                    inner: area.inner.inner(margin),
                }],
            ));
        }
        let (areas, spacers) = self.to_ratatui().split_with_spacers(area.inner);
        Ok((
            areas.iter().map(|r| Rect { inner: *r }).collect(),
            spacers.iter().map(|r| Rect { inner: *r }).collect(),
        ))
    }

    fn __repr__(&self) -> String {
        format!(
            "Layout(direction={:?}, constraints={}, margin={})",
            self.direction,
            self.constraints.len(),
            self.margin
        )
    }
}

// ─── Module registration ───────────────────────────────────────────────────────

pub fn register_layout(_py: Python<'_>, m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<Rect>()?;
    m.add_class::<Constraint>()?;
    m.add_class::<Direction>()?;
    m.add_class::<Alignment>()?;
    m.add_class::<Layout>()?;
    m.add_class::<Flex>()?;
    m.add_class::<Margin>()?;
    m.add_class::<Offset>()?;
    m.add_class::<Position>()?;
    m.add_class::<Size>()?;
    m.add_class::<Spacing>()?;
    m.add_class::<HorizontalAlignment>()?;
    m.add_class::<VerticalAlignment>()?;
    m.add_class::<Columns>()?;
    m.add_class::<Positions>()?;
    m.add_class::<Rows>()?;
    Ok(())
}
