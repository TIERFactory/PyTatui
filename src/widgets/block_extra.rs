//! Block extras: `Borders`, `Padding`, `TitlePosition`, `Shadow`, `Dimmed`.
//!
//! These types complete the ratatui 0.30 block API:
//!
//! - [`Borders`] — bitflags selecting which sides of a block are drawn.
//! - [`Padding`] — inner spacing of a block (upstream `block::Padding`).
//! - [`TitlePosition`] — default top/bottom placement of block titles.
//! - [`Shadow`] — a soft shadow rendered behind a block (`Block.shadow`).
//! - [`Dimmed`] — the built-in "dim the cells" shadow effect, also exposed via
//!   the module-level [`dimmed`] function.
//!
//! Upstream traits (`BlockExt`, `CellEffect`) cannot be bound 1:1 to Python:
//! `BlockExt::inner_if_some` is already covered by [`Block.inner`](crate::Block),
//! and `CellEffect` is only supported through the built-in [`Dimmed`] effect
//! accepted by [`Shadow.custom`]/[`Shadow.new`].
//!
//! Implementation owner: widgets-block agent.

// PyO3's `from_py_object` opt-in generates a `clone()` for `#[pyclass]` wrappers;
// clippy 1.99+ flags that generated clone for wrappers that also derive `Copy`.
#![allow(clippy::clone_on_copy)]

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use ratatui::widgets::{
    Borders as RBorders, CellEffect, Dimmed as RDimmed, Padding as RPadding, Shadow as RShadow,
    TitlePosition as RTitlePosition,
};

use crate::buffer::Buffer;
use crate::layout::{Offset, Rect};
use crate::style::Style;

// ─── Borders ─────────────────────────────────────────────────────────────────

/// Bitflags selecting which borders of a [`Block`](crate::Block) are drawn.
///
/// Combinable with `|`, `&`, `^`, `-` and `~`; test single sides with
/// [`contains`](Borders.contains) / [`intersects`](Borders.intersects).
///
/// ```python
/// from pytatui import Block, Borders
///
/// sides = Borders.TOP | Borders.LEFT
/// sides.contains(Borders.TOP)     # True
/// block = Block().borders_mask(sides)
/// ```
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Borders {
    pub(crate) inner: RBorders,
}

impl Borders {
    /// Wrap an upstream `Borders` value.
    pub(crate) fn from_inner(inner: RBorders) -> Self {
        Self { inner }
    }
}

#[pymethods]
impl Borders {
    /// Build a border bitmask from raw bits (`TOP=1`, `RIGHT=2`, `BOTTOM=4`,
    /// `LEFT=8`; `ALL=15`, `NONE=0`).
    ///
    /// Raises `ValueError` when `bits` contains unknown flags.
    #[new]
    #[pyo3(signature = (bits=0))]
    pub fn new(bits: u8) -> PyResult<Self> {
        RBorders::from_bits(bits)
            .map(Self::from_inner)
            .ok_or_else(|| PyValueError::new_err(format!("invalid Borders bits: 0b{bits:b}")))
    }

    /// Build a border bitmask from raw bits, returning `None` when invalid.
    #[staticmethod]
    pub fn from_bits(bits: u8) -> Option<Self> {
        RBorders::from_bits(bits).map(Self::from_inner)
    }

    /// All four borders.
    #[staticmethod]
    pub fn all() -> Self {
        Self::from_inner(RBorders::ALL)
    }

    /// No borders.
    #[staticmethod]
    pub fn empty() -> Self {
        Self::from_inner(RBorders::NONE)
    }

    /// Show the top border.
    #[classattr]
    #[allow(non_snake_case)]
    pub fn TOP() -> Self {
        Self::from_inner(RBorders::TOP)
    }

    /// Show the right border.
    #[classattr]
    #[allow(non_snake_case)]
    pub fn RIGHT() -> Self {
        Self::from_inner(RBorders::RIGHT)
    }

    /// Show the bottom border.
    #[classattr]
    #[allow(non_snake_case)]
    pub fn BOTTOM() -> Self {
        Self::from_inner(RBorders::BOTTOM)
    }

    /// Show the left border.
    #[classattr]
    #[allow(non_snake_case)]
    pub fn LEFT() -> Self {
        Self::from_inner(RBorders::LEFT)
    }

    /// Show all four borders.
    #[classattr]
    #[allow(non_snake_case)]
    pub fn ALL() -> Self {
        Self::from_inner(RBorders::ALL)
    }

    /// Show no borders.
    #[classattr]
    #[allow(non_snake_case)]
    pub fn NONE() -> Self {
        Self::from_inner(RBorders::NONE)
    }

    /// `True` when every flag set in `other` is also set in `self`.
    pub fn contains(&self, other: &Borders) -> bool {
        self.inner.contains(other.inner)
    }

    /// `True` when at least one flag set in `other` is also set in `self`.
    pub fn intersects(&self, other: &Borders) -> bool {
        self.inner.intersects(other.inner)
    }

    /// `True` when no border is selected.
    pub fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }

    /// `True` when all four borders are selected.
    pub fn is_all(&self) -> bool {
        self.inner.is_all()
    }

    /// Raw bit representation (`TOP=1`, `RIGHT=2`, `BOTTOM=4`, `LEFT=8`).
    pub fn bits(&self) -> u8 {
        self.inner.bits()
    }

    /// Union of two border sets.
    pub fn __or__(&self, other: &Borders) -> Borders {
        Self::from_inner(self.inner | other.inner)
    }

    /// Intersection of two border sets.
    pub fn __and__(&self, other: &Borders) -> Borders {
        Self::from_inner(self.inner & other.inner)
    }

    /// Symmetric difference of two border sets.
    pub fn __xor__(&self, other: &Borders) -> Borders {
        Self::from_inner(self.inner ^ other.inner)
    }

    /// Difference of two border sets (`self` minus `other`).
    pub fn __sub__(&self, other: &Borders) -> Borders {
        Self::from_inner(self.inner.difference(other.inner))
    }

    /// Complement of the border set (within the known flags).
    pub fn __invert__(&self) -> Borders {
        Self::from_inner(!self.inner)
    }

    fn __eq__(&self, other: &Borders) -> bool {
        self.inner == other.inner
    }

    fn __hash__(&self) -> u64 {
        u64::from(self.inner.bits())
    }

    fn __repr__(&self) -> String {
        format!("Borders({:?})", self.inner)
    }
}

// ─── Padding ─────────────────────────────────────────────────────────────────

/// Inner padding of a [`Block`](crate::Block) (upstream `block::Padding`).
///
/// The upstream per-side constructors (`Padding::left` etc.) collide with the
/// field getters of the same name in Python, so they are exposed as
/// `from_left`/`from_right`/`from_top`/`from_bottom`; the getters keep the
/// upstream field names.
///
/// ```python
/// from pytatui import Block, Padding
///
/// block = Block().bordered().with_padding(Padding.horizontal(2))
/// block = Block().bordered().with_padding(Padding.from_top(1))
/// ```
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Padding {
    pub(crate) inner: RPadding,
}

impl Padding {
    /// Wrap an upstream `Padding` value.
    pub(crate) fn from_inner(inner: RPadding) -> Self {
        Self { inner }
    }
}

#[pymethods]
impl Padding {
    /// Create padding with every side specified individually.
    #[new]
    #[pyo3(signature = (left=0, right=0, top=0, bottom=0))]
    pub fn new(left: u16, right: u16, top: u16, bottom: u16) -> Self {
        Self::from_inner(RPadding::new(left, right, top, bottom))
    }

    /// Padding with all four sides set to `0`.
    #[staticmethod]
    pub fn zero() -> Self {
        Self::from_inner(RPadding::ZERO)
    }

    /// Equal padding on the left and right, `0` on top and bottom.
    #[staticmethod]
    pub fn horizontal(value: u16) -> Self {
        Self::from_inner(RPadding::horizontal(value))
    }

    /// Equal padding on the top and bottom, `0` on left and right.
    #[staticmethod]
    pub fn vertical(value: u16) -> Self {
        Self::from_inner(RPadding::vertical(value))
    }

    /// Equal padding on all four sides.
    #[staticmethod]
    pub fn uniform(value: u16) -> Self {
        Self::from_inner(RPadding::uniform(value))
    }

    /// Visually proportional padding: `2 * value` horizontally, `value`
    /// vertically (terminal cells are taller than they are wide).
    #[staticmethod]
    pub fn proportional(value: u16) -> Self {
        Self::from_inner(RPadding::proportional(value))
    }

    /// Symmetric padding: `x` on the left/right, `y` on the top/bottom.
    #[staticmethod]
    pub fn symmetric(x: u16, y: u16) -> Self {
        Self::from_inner(RPadding::symmetric(x, y))
    }

    /// Padding on the left side only.
    #[staticmethod]
    pub fn from_left(value: u16) -> Self {
        Self::from_inner(RPadding::left(value))
    }

    /// Padding on the right side only.
    #[staticmethod]
    pub fn from_right(value: u16) -> Self {
        Self::from_inner(RPadding::right(value))
    }

    /// Padding on the top side only.
    #[staticmethod]
    pub fn from_top(value: u16) -> Self {
        Self::from_inner(RPadding::top(value))
    }

    /// Padding on the bottom side only.
    #[staticmethod]
    pub fn from_bottom(value: u16) -> Self {
        Self::from_inner(RPadding::bottom(value))
    }

    /// Left padding.
    #[getter]
    pub fn left(&self) -> u16 {
        self.inner.left
    }

    /// Right padding.
    #[getter]
    pub fn right(&self) -> u16 {
        self.inner.right
    }

    /// Top padding.
    #[getter]
    pub fn top(&self) -> u16 {
        self.inner.top
    }

    /// Bottom padding.
    #[getter]
    pub fn bottom(&self) -> u16 {
        self.inner.bottom
    }

    fn __eq__(&self, other: &Padding) -> bool {
        self.inner == other.inner
    }

    fn __repr__(&self) -> String {
        format!(
            "Padding(left={}, right={}, top={}, bottom={})",
            self.inner.left, self.inner.right, self.inner.top, self.inner.bottom
        )
    }
}

// ─── TitlePosition ───────────────────────────────────────────────────────────

/// Default position of a block title: `TitlePosition.Top` or `.Bottom`.
///
/// ```python
/// from pytatui import Block, TitlePosition
///
/// Block().bordered().title_position(TitlePosition.Bottom).title("status")
/// ```
#[pyclass(module = "pytatui", eq, eq_int, from_py_object)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TitlePosition {
    /// Place the title on the top border.
    Top,
    /// Place the title on the bottom border.
    Bottom,
}

impl TitlePosition {
    /// Convert to the upstream enum.
    pub(crate) fn to_ratatui(self) -> RTitlePosition {
        match self {
            TitlePosition::Top => RTitlePosition::Top,
            TitlePosition::Bottom => RTitlePosition::Bottom,
        }
    }
}

#[pymethods]
impl TitlePosition {
    fn __repr__(&self) -> String {
        format!("TitlePosition.{self:?}")
    }
}

// ─── Dimmed ──────────────────────────────────────────────────────────────────

/// The built-in shadow effect that dims the cells covered by a shadow.
///
/// Cells in the shadow area get the `DIM` modifier; an RGB background is
/// halved, any other background becomes black. Usually created with
/// [`dimmed`] and passed to [`Shadow.custom`]/[`Shadow.new`].
///
/// ```python
/// from pytatui import Block, Shadow, dimmed
///
/// block = Block().bordered().shadow(Shadow.custom(dimmed()))
/// ```
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Copy, Debug, Default)]
pub struct Dimmed {
    pub(crate) inner: RDimmed,
}

#[pymethods]
impl Dimmed {
    /// Create the dim effect.
    #[new]
    pub fn new() -> Self {
        Self { inner: RDimmed }
    }

    /// Apply the dim effect to `shadow_area`, skipping cells inside `base_area`.
    ///
    /// This is the same operation a `Shadow` performs when it uses this effect;
    /// it is exposed so the effect can be applied to a `Buffer` directly.
    #[pyo3(signature = (shadow_area, base_area, buffer))]
    pub fn apply(&self, shadow_area: &Rect, base_area: &Rect, mut buffer: PyRefMut<'_, Buffer>) {
        self.inner
            .apply(shadow_area.inner, base_area.inner, &mut buffer.inner);
    }

    fn __repr__(&self) -> String {
        "Dimmed()".to_string()
    }
}

/// Create a [`Dimmed`] shadow effect.
///
/// ```python
/// from pytatui import Shadow, dimmed
///
/// shadow = Shadow.custom(dimmed()).offset(Offset(1, 1))
/// ```
#[pyfunction]
pub fn dimmed() -> Dimmed {
    Dimmed::new()
}

// ─── Shadow ──────────────────────────────────────────────────────────────────

/// A soft shadow rendered behind a [`Block`](crate::Block).
///
/// Build one of the presets ([`overlay`](Shadow.overlay), [`block`](Shadow.block),
/// [`light_shade`](Shadow.light_shade), [`medium_shade`](Shadow.medium_shade),
/// [`dark_shade`](Shadow.dark_shade)), a custom symbol
/// ([`symbol`](Shadow.symbol)) or the dimming effect
/// ([`custom`](Shadow.custom) with [`dimmed`]), then attach it with
/// `Block.shadow`.
///
/// ```python
/// from pytatui import Block, Offset, Shadow, dimmed
///
/// block = (Block()
///     .bordered()
///     .title("Popup")
///     .shadow(Shadow.dark_shade().offset(Offset(2, 1))))
/// ```
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Debug)]
pub struct Shadow {
    pub(crate) inner: RShadow,
}

impl Shadow {
    /// Wrap an upstream `Shadow` value.
    pub(crate) fn from_inner(inner: RShadow) -> Self {
        Self { inner }
    }
}

#[pymethods]
impl Shadow {
    /// A shadow that only applies style (leaves cell symbols untouched).
    #[staticmethod]
    pub fn overlay() -> Self {
        Self::from_inner(RShadow::overlay())
    }

    /// A shadow filled with full block symbols.
    #[staticmethod]
    pub fn block() -> Self {
        Self::from_inner(RShadow::block())
    }

    /// A shadow filled with light shade symbols.
    #[staticmethod]
    pub fn light_shade() -> Self {
        Self::from_inner(RShadow::light_shade())
    }

    /// A shadow filled with medium shade symbols.
    #[staticmethod]
    pub fn medium_shade() -> Self {
        Self::from_inner(RShadow::medium_shade())
    }

    /// A shadow filled with dark shade symbols.
    #[staticmethod]
    pub fn dark_shade() -> Self {
        Self::from_inner(RShadow::dark_shade())
    }

    /// A shadow filled with `symbol` in every covered cell.
    #[staticmethod]
    pub fn symbol(symbol: &str) -> Self {
        Self::from_inner(RShadow::custom(OwnedShadowSymbol(symbol.to_owned())))
    }

    /// A shadow using a cell effect; only [`Dimmed`] is supported because
    /// `CellEffect` is a Rust trait.
    #[staticmethod]
    pub fn custom(effect: &Dimmed) -> Self {
        Self::from_inner(RShadow::custom(effect.inner))
    }

    /// Alias of [`custom`](Shadow.custom).
    #[staticmethod]
    pub fn new(effect: &Dimmed) -> Self {
        Self::custom(effect)
    }

    /// Set the style applied to the shadow cells.
    pub fn style(&self, style: &Style) -> Shadow {
        Self::from_inner(self.inner.clone().style(style.inner))
    }

    /// Set the shadow offset relative to the block area
    /// (positive values move right/down).
    pub fn offset(&self, offset: &Offset) -> Shadow {
        Self::from_inner(self.inner.clone().offset(offset.inner))
    }

    fn __repr__(&self) -> String {
        format!("Shadow({:?})", self.inner)
    }
}

#[derive(Debug)]
struct OwnedShadowSymbol(String);

impl CellEffect for OwnedShadowSymbol {
    fn apply(
        &self,
        shadow_area: ratatui::layout::Rect,
        base_area: ratatui::layout::Rect,
        buffer: &mut ratatui::buffer::Buffer,
    ) {
        for position in shadow_area.intersection(buffer.area).positions() {
            if !base_area.contains(position) {
                buffer[position].set_symbol(&self.0);
            }
        }
    }
}

// ─── Registration ────────────────────────────────────────────────────────────

/// Register the block-extra classes and the `dimmed()` helper.
pub fn register_block_extra(_py: Python<'_>, m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<Borders>()?;
    m.add_class::<Padding>()?;
    m.add_class::<TitlePosition>()?;
    m.add_class::<Shadow>()?;
    m.add_class::<Dimmed>()?;
    m.add_function(wrap_pyfunction!(dimmed, m)?)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::{buffer::Buffer as RBuffer, layout::Rect as RRect, widgets::Widget};

    #[test]
    fn owned_shadow_symbol_matches_upstream() {
        let area = RRect::new(1, 1, 3, 2);
        let mut actual = RBuffer::empty(RRect::new(0, 0, 7, 5));
        let mut expected = actual.clone();
        let shadow = {
            let symbol = String::from("+");
            Shadow::symbol(&symbol)
        };
        (&shadow.inner).render(area, &mut actual);
        (&RShadow::symbol("+")).render(area, &mut expected);
        assert_eq!(actual, expected);
    }
}
