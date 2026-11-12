// src/widgets/block.rs
//! Python binding for the `Block` widget.
//!
//! ratatui 0.30 breaking changes handled here:
//! - `block::Title` struct has been **removed**. Use `Line` + `title_top()` / `title_bottom()`.
//! - `Block::title_alignment()` is still available but now accepts `HorizontalAlignment`.
//!   A type-alias `Alignment = HorizontalAlignment` is provided for backwards compatibility.
//! - New `BorderType` variants: `LightDoubleDashed`, `HeavyDoubleDashed`, etc. Added below.
//!
//! ratatui 0.30 additions bound here (all additive):
//! - `title_top()`, `title_position()` — explicit title placement.
//! - `border_set()` / `merge_borders()` — custom border symbols and collapse strategy.
//! - `shadow()` — soft shadow behind the block.
//! - `horizontal_space()` / `vertical_space()` — border + padding + title extents.

use std::sync::{Mutex, OnceLock};

use pyo3::prelude::*;
use ratatui::Frame as RFrame;
use ratatui::layout::HorizontalAlignment;
use ratatui::layout::Rect as RRect;
use ratatui::symbols::merge;
use ratatui::text::Line as RLine;
use ratatui::widgets::{
    Block as RBlock, BorderType as RBorderType, Borders as RBorders, Padding as RPadding,
};

use crate::layout::Rect;
use crate::style::Style;
use crate::symbols::{BorderSet, MergeStrategy};
use crate::widgets::block_extra::{Borders, Padding, Shadow, TitlePosition};

// ─── BorderType ───────────────────────────────────────────────────────────────

/// The visual style of a block border.
///
/// ```python
/// from pytatui import Block, BorderType
///
/// block = Block().bordered().border_type(BorderType.Rounded)
/// ```
#[pyclass(module = "pytatui", eq, eq_int, from_py_object)]
#[derive(Clone, Debug, PartialEq)]
pub enum BorderType {
    Plain,
    Rounded,
    Double,
    Thick,
    QuadrantInside,
    QuadrantOutside,
    // New in ratatui 0.30:
    LightDoubleDashed,
    HeavyDoubleDashed,
    LightTripleDashed,
    HeavyTripleDashed,
    LightQuadrupleDashed,
    HeavyQuadrupleDashed,
}

impl BorderType {
    fn to_ratatui(&self) -> RBorderType {
        match self {
            BorderType::Plain => RBorderType::Plain,
            BorderType::Rounded => RBorderType::Rounded,
            BorderType::Double => RBorderType::Double,
            BorderType::Thick => RBorderType::Thick,
            BorderType::QuadrantInside => RBorderType::QuadrantInside,
            BorderType::QuadrantOutside => RBorderType::QuadrantOutside,
            BorderType::LightDoubleDashed => RBorderType::LightDoubleDashed,
            BorderType::HeavyDoubleDashed => RBorderType::HeavyDoubleDashed,
            BorderType::LightTripleDashed => RBorderType::LightTripleDashed,
            BorderType::HeavyTripleDashed => RBorderType::HeavyTripleDashed,
            BorderType::LightQuadrupleDashed => RBorderType::LightQuadrupleDashed,
            BorderType::HeavyQuadrupleDashed => RBorderType::HeavyQuadrupleDashed,
        }
    }
}

#[pymethods]
impl BorderType {
    /// The complete set of border symbols used by this border type.
    ///
    /// Mirrors upstream `BorderType::border_symbols`; returns a
    /// [`BorderSet`](crate::symbols::BorderSet) that can be passed to
    /// `Block.border_set()`.
    #[staticmethod]
    pub fn border_symbols(border_type: &BorderType) -> BorderSet {
        BorderSet::from_set(RBorderType::border_symbols(border_type.to_ratatui()))
    }

    /// The complete set of border symbols used by this border type.
    ///
    /// Instance-method form of [`border_symbols`](BorderType.border_symbols),
    /// mirroring upstream `BorderType::to_border_set`.
    pub fn to_border_set(&self) -> BorderSet {
        BorderSet::from_set(self.to_ratatui().to_border_set())
    }

    fn __repr__(&self) -> String {
        format!("BorderType.{:?}", self)
    }
}

// ─── Block ────────────────────────────────────────────────────────────────────

/// A bordered container widget.
///
/// ```python
/// from pytatui import Block, Style, Color, BorderType
///
/// block = (Block()
///     .title("My App")
///     .bordered()
///     .border_type(BorderType.Rounded)
///     .style(Style().fg(Color.cyan())))
/// ```
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Debug)]
pub struct Block {
    /// Titles in insertion order; `None` means "use the default position".
    titles: Vec<(Option<TitlePosition>, String)>,
    borders: u8, // bit flags: 1=top, 2=right, 4=bottom, 8=left
    border_type: BorderType,
    /// Custom border symbols. Interned so it can be borrowed as `'static` by
    /// the upstream `Block<'static>` this wrapper builds.
    border_set: Option<&'static BorderSet>,
    merge_borders: MergeStrategy,
    shadow: Option<Shadow>,
    style: Option<Style>,
    title_style: Option<Style>,
    border_style: Option<Style>,
    padding_left: u16,
    padding_right: u16,
    padding_top: u16,
    padding_bottom: u16,
    title_position: TitlePosition,
    title_alignment: String,
}

impl Block {
    fn borders_flags(&self) -> RBorders {
        RBorders::from_bits_truncate(self.borders)
    }

    fn merge_strategy(&self) -> merge::MergeStrategy {
        match &self.merge_borders {
            MergeStrategy::Replace => merge::MergeStrategy::Replace,
            MergeStrategy::Exact => merge::MergeStrategy::Exact,
            MergeStrategy::Fuzzy => merge::MergeStrategy::Fuzzy,
        }
    }

    fn horizontal_alignment(&self) -> HorizontalAlignment {
        match self.title_alignment.as_str() {
            "center" => HorizontalAlignment::Center,
            "right" => HorizontalAlignment::Right,
            _ => HorizontalAlignment::Left,
        }
    }

    /// `True` when a title is rendered at `position` (explicitly or through the
    /// default title position).
    fn has_title_at_position(&self, position: TitlePosition) -> bool {
        self.titles
            .iter()
            .any(|(pos, _)| (*pos).unwrap_or(self.title_position) == position)
    }

    pub(crate) fn to_ratatui(&self) -> RBlock<'static> {
        let mut block = RBlock::default()
            .borders(self.borders_flags())
            .border_type(self.border_type.to_ratatui())
            .merge_borders(self.merge_strategy())
            .title_position(self.title_position.to_ratatui())
            .title_alignment(self.horizontal_alignment())
            .padding(RPadding {
                left: self.padding_left,
                right: self.padding_right,
                top: self.padding_top,
                bottom: self.padding_bottom,
            });

        // A custom border set overrides the border type (upstream `border_set`
        // also overwrites `border_type`).
        if let Some(border_set) = self.border_set {
            block = block.border_set(border_set.to_ratatui());
        }

        if let Some(ref s) = self.title_style {
            block = block.title_style(s.inner);
        }

        // ratatui 0.30: block::Title struct removed. Use title/title_top/
        // title_bottom with one Line per title; alignment defaults are applied
        // through `title_alignment`.
        for (position, title) in &self.titles {
            let line: RLine<'static> = RLine::from(title.clone());
            block = match position {
                None => block.title(line),
                Some(TitlePosition::Top) => block.title_top(line),
                Some(TitlePosition::Bottom) => block.title_bottom(line),
            };
        }

        if let Some(ref s) = self.style {
            block = block.style(s.inner);
        }
        if let Some(ref s) = self.border_style {
            block = block.border_style(s.inner);
        }
        if let Some(ref shadow) = self.shadow {
            block = block.shadow(shadow.inner.clone());
        }
        block
    }
}

impl Block {
    pub(crate) fn render_raw(&self, frame: &mut RFrame<'_>, area: RRect) -> PyResult<()> {
        frame.render_widget(self.to_ratatui(), area);
        Ok(())
    }
}

#[pymethods]
impl Block {
    /// Create an empty block with no borders or title.
    #[new]
    pub fn new() -> Self {
        Self {
            titles: Vec::new(),
            borders: 0,
            border_type: BorderType::Plain,
            border_set: None,
            merge_borders: MergeStrategy::Replace,
            shadow: None,
            style: None,
            title_style: None,
            border_style: None,
            padding_left: 0,
            padding_right: 0,
            padding_top: 0,
            padding_bottom: 0,
            title_position: TitlePosition::Top,
            title_alignment: "left".into(),
        }
    }

    /// Set the top title.  Returns `self` for chaining.
    pub fn title(&self, title: &str) -> Block {
        let mut b = self.clone();
        b.titles.push((None, title.to_string()));
        b
    }

    /// Add a title explicitly rendered on the top border.
    ///
    /// Mirrors upstream `Block::title_top`. Alignment still comes from
    /// [`title_alignment`](Block.title_alignment) unless a title-specific
    /// alignment is used.
    ///
    /// ```python
    /// from pytatui import Block
    ///
    /// Block().bordered().title_top("left").title_top("right")
    /// ```
    pub fn title_top(&self, title: &str) -> Block {
        let mut b = self.clone();
        b.titles.push((Some(TitlePosition::Top), title.to_string()));
        b
    }

    /// Set a title at the bottom of the block.
    pub fn title_bottom(&self, title: &str) -> Block {
        let mut b = self.clone();
        b.titles
            .push((Some(TitlePosition::Bottom), title.to_string()));
        b
    }

    /// Set the default position for titles added with [`title`](Block.title):
    /// `TitlePosition.Top` (default) or `TitlePosition.Bottom`.
    ///
    /// Titles added with [`title_top`](Block.title_top) /
    /// [`title_bottom`](Block.title_bottom) keep their explicit position.
    ///
    /// ```python
    /// from pytatui import Block, TitlePosition
    ///
    /// Block().bordered().title_position(TitlePosition.Bottom).title("status")
    /// ```
    pub fn title_position(&self, position: &TitlePosition) -> Block {
        let mut b = self.clone();
        b.title_position = *position;
        b
    }

    /// Enable all four borders.
    pub fn bordered(&self) -> Block {
        let mut b = self.clone();
        b.borders = 0b1111;
        b
    }

    /// Enable specific borders.
    #[pyo3(signature = (top=true, right=true, bottom=true, left=true))]
    pub fn borders(&self, top: bool, right: bool, bottom: bool, left: bool) -> Block {
        let mut b = self.clone();
        b.borders =
            (top as u8) | ((right as u8) << 1) | ((bottom as u8) << 2) | ((left as u8) << 3);
        b
    }

    /// Object-based companion to [`borders`](Block.borders): set the visible
    /// borders from a [`Borders`] bitmask.
    ///
    /// ```python
    /// from pytatui import Block, Borders
    ///
    /// Block().borders_mask(Borders.TOP | Borders.LEFT)
    /// ```
    pub fn borders_mask(&self, flags: &Borders) -> Block {
        let mut b = self.clone();
        b.borders = flags.inner.bits();
        b
    }

    /// Set the border visual type.
    pub fn border_type(&self, bt: &BorderType) -> Block {
        let mut b = self.clone();
        b.border_type = bt.clone();
        b
    }

    /// Set custom border symbols from a [`BorderSet`](crate::symbols::BorderSet).
    ///
    /// Overrides any previously set [`border_type`](Block.border_type), like
    /// upstream `Block::border_set`.
    ///
    /// ```python
    /// from pytatui import Block, BorderSet
    ///
    /// ascii = BorderSet(top_left="+", top_right="+", bottom_left="+",
    ///                   bottom_right="+", horizontal_top="-", horizontal_bottom="-")
    /// Block().bordered().border_set(ascii)
    /// ```
    pub fn border_set(&self, border_set: &BorderSet) -> Block {
        let mut b = self.clone();
        b.border_set = Some(intern_border_set(border_set));
        b
    }

    /// Set the border merging strategy used when borders overlap.
    ///
    /// `MergeStrategy.Replace` (default) overwrites existing cells;
    /// `MergeStrategy.Exact` / `MergeStrategy.Fuzzy` merge box-drawing symbols
    /// so adjacent blocks collapse their shared borders.
    pub fn merge_borders(&self, strategy: &MergeStrategy) -> Block {
        let mut b = self.clone();
        b.merge_borders = strategy.clone();
        b
    }

    /// Render a soft shadow behind the block (see [`Shadow`]).
    ///
    /// ```python
    /// from pytatui import Block, Offset, Shadow
    ///
    /// Block().bordered().shadow(Shadow.dark_shade().offset(Offset(2, 1)))
    /// ```
    pub fn shadow(&self, shadow: &Shadow) -> Block {
        let mut b = self.clone();
        b.shadow = Some(shadow.clone());
        b
    }

    /// Set the block background / text style.
    pub fn style(&self, style: &Style) -> Block {
        let mut b = self.clone();
        b.style = Some(style.clone());
        b
    }

    /// Style applied to the title text.
    pub fn title_style(&self, style: &Style) -> Block {
        let mut b = self.clone();
        b.title_style = Some(style.clone());
        b
    }

    /// Style applied to the border characters.
    pub fn border_style(&self, style: &Style) -> Block {
        let mut b = self.clone();
        b.border_style = Some(style.clone());
        b
    }

    /// Set inner padding.
    #[pyo3(signature = (left=0, right=0, top=0, bottom=0))]
    pub fn padding(&self, left: u16, right: u16, top: u16, bottom: u16) -> Block {
        let mut b = self.clone();
        b.padding_left = left;
        b.padding_right = right;
        b.padding_top = top;
        b.padding_bottom = bottom;
        b
    }

    /// Object-based companion to [`padding`](Block.padding): set the inner
    /// padding from a [`Padding`] value.
    ///
    /// ```python
    /// from pytatui import Block, Padding
    ///
    /// Block().bordered().with_padding(Padding.horizontal(2))
    /// ```
    pub fn with_padding(&self, padding: &Padding) -> Block {
        let mut b = self.clone();
        b.padding_left = padding.inner.left;
        b.padding_right = padding.inner.right;
        b.padding_top = padding.inner.top;
        b.padding_bottom = padding.inner.bottom;
        b
    }

    /// Set the horizontal alignment of the title ("left", "center", "right").
    pub fn title_alignment(&self, alignment: &str) -> Block {
        let mut b = self.clone();
        b.title_alignment = alignment.to_string();
        b
    }

    /// Return the inner area of the block for a given outer `area`.
    ///
    /// This subtracts the borders and padding to give the area available
    /// for content rendered inside the block.
    ///
    /// ```python
    /// block = Block().bordered().title("Example")
    /// inner = block.inner(frame.area)
    /// frame.render_widget(block, frame.area)
    /// frame.render_widget(content, inner)
    /// ```
    pub fn inner(&self, area: &Rect) -> Rect {
        let rblock = self.to_ratatui();
        Rect {
            inner: rblock.inner(area.inner),
        }
    }

    /// Space taken up on the left and right by borders and padding,
    /// as a `(left, right)` tuple.
    ///
    /// Mirrors upstream `Block::horizontal_space` (a `pub(crate)` helper in
    /// ratatui-widgets, recomputed here from the bound fields).
    pub fn horizontal_space(&self) -> (u16, u16) {
        let left = self
            .padding_left
            .saturating_add(u16::from(self.borders & 0b1000 != 0));
        let right = self
            .padding_right
            .saturating_add(u16::from(self.borders & 0b0010 != 0));
        (left, right)
    }

    /// Space taken up on the top and bottom by borders, titles and padding,
    /// as a `(top, bottom)` tuple.
    ///
    /// Mirrors upstream `Block::vertical_space` (a `pub(crate)` helper in
    /// ratatui-widgets, recomputed here from the bound fields).
    pub fn vertical_space(&self) -> (u16, u16) {
        let has_top = self.borders & 0b0001 != 0 || self.has_title_at_position(TitlePosition::Top);
        let has_bottom =
            self.borders & 0b0100 != 0 || self.has_title_at_position(TitlePosition::Bottom);
        let top = self.padding_top.saturating_add(u16::from(has_top));
        let bottom = self.padding_bottom.saturating_add(u16::from(has_bottom));
        (top, bottom)
    }

    fn __repr__(&self) -> String {
        let title = self.titles.first().map(|(_, text)| text.as_str());
        format!("Block(title={title:?}, borders=0b{:04b})", self.borders)
    }
}

/// Intern a [`BorderSet`] once so it can be borrowed as `'static` by the
/// upstream `Block<'static>` built in [`Block::to_ratatui`].
///
/// `ratatui::widgets::Block<'a>` stores borrows of its custom border strings,
/// while this Python wrapper owns them. Distinct sets are leaked once and
/// reused, so repeated `border_set()` calls do not grow memory.
fn intern_border_set(border_set: &BorderSet) -> &'static BorderSet {
    static CACHE: OnceLock<Mutex<Vec<&'static BorderSet>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(Vec::new()));
    let mut guard = cache
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    for cached in guard.iter().copied() {
        if *cached == *border_set {
            return cached;
        }
    }
    let leaked: &'static BorderSet = Box::leak(Box::new(border_set.clone()));
    guard.push(leaked);
    leaked
}

pub fn register_block(_py: Python<'_>, m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<Block>()?;
    m.add_class::<BorderType>()?;
    Ok(())
}
