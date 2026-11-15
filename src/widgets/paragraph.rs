// src/widgets/paragraph.rs
//! Python binding for the `Paragraph` widget.
//!
//! ratatui 0.30: `Alignment` is now a type alias for `HorizontalAlignment`.
//! Both work via `use ratatui::layout::Alignment as RAlignment`.

use pyo3::prelude::*;
use ratatui::Frame as RFrame;
use ratatui::buffer::CellWidth;
use ratatui::layout::Alignment as RAlignment;
use ratatui::layout::Rect as RRect;
use ratatui::style::Style as RStyle;
use ratatui::text::{Line as RLine, Text as RText};
use ratatui::widgets::{Paragraph as RParagraph, Wrap as RWrap};

use crate::style::Style;
use crate::text::Text;
use crate::widgets::block::Block;
use crate::widgets::misc::Wrap;

/// A widget that renders a block of text with optional wrapping and scrolling.
///
/// ```python
/// from pytatui import Paragraph, Text, Block, Style, Color
///
/// para = (Paragraph(Text.from_string("Hello, World!"))
///     .block(Block().bordered().title("Info"))
///     .style(Style().fg(Color.white()))
///     .wrap(True))
/// ```
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Debug)]
pub struct Paragraph {
    text: Text,
    block: Option<Block>,
    style: Option<Style>,
    wrap: bool,
    trim: bool,
    scroll_x: u16,
    scroll_y: u16,
    alignment: Option<String>,
}

impl Paragraph {
    pub(crate) fn to_ratatui(&self) -> RParagraph<'_> {
        let mut para = RParagraph::new(self.text.to_ratatui());
        if let Some(ref b) = self.block {
            para = para.block(b.to_ratatui());
        }
        if let Some(ref s) = self.style {
            para = para.style(s.inner);
        }
        if self.wrap {
            para = para.wrap(RWrap { trim: self.trim });
        }
        para = para.scroll((self.scroll_y, self.scroll_x));
        if let Some(alignment) = &self.alignment {
            para = para.alignment(match alignment.as_str() {
                "center" => RAlignment::Center,
                "right" => RAlignment::Right,
                _ => RAlignment::Left,
            });
        }
        para
    }

    /// `(left, right, top, bottom)` space taken by the block, if any.
    ///
    /// Upstream `Block::horizontal_space` / `Block::vertical_space` are
    /// `pub(crate)` in ratatui-widgets, so the same numbers are derived from
    /// `Block::inner` on a synthetic area (that method uses identical logic).
    fn block_space(&self) -> (u16, u16, u16, u16) {
        let Some(ref block) = self.block else {
            return (0, 0, 0, 0);
        };
        const SIZE: u16 = u16::MAX / 2;
        let area = RRect::new(0, 0, SIZE, SIZE);
        let inner = block.to_ratatui().inner(area);
        let left = inner.x.saturating_sub(area.x);
        let top = inner.y.saturating_sub(area.y);
        let right = area.width.saturating_sub(inner.width).saturating_sub(left);
        let bottom = area.height.saturating_sub(inner.height).saturating_sub(top);
        (left, right, top, bottom)
    }
}

impl Paragraph {
    pub(crate) fn render_raw(&self, frame: &mut RFrame<'_>, area: RRect) -> PyResult<()> {
        frame.render_widget(self.to_ratatui(), area);
        Ok(())
    }
}

/// Count the wrapped lines of one text line.
///
/// This mirrors the width bookkeeping of `ratatui_widgets::reflow::WordWrapper`
/// (which is private upstream and only reachable through `Paragraph::line_count`
/// behind the `unstable-rendered-line-info` feature, which is not enabled in
/// this crate). Only widths are tracked, not the graphemes themselves, which is
/// all `line_count` needs.
fn wrapped_line_count(line: &RLine<'_>, max_width: u16, trim: bool) -> usize {
    let mut lines = 0usize;

    // Graphemes already packed into the current output line.
    let mut pending_line_len = 0usize;
    let mut line_width = 0u16;
    // Graphemes (and widths) of the word / whitespace run being assembled.
    let mut pending_word_len = 0usize;
    let mut word_width = 0u16;
    let mut pending_whitespace: std::collections::VecDeque<u16> = std::collections::VecDeque::new();
    let mut whitespace_width = 0u16;
    let mut non_whitespace_previous = false;

    for span in &line.spans {
        for grapheme in span.styled_graphemes(RStyle::default()) {
            let is_whitespace = grapheme.is_whitespace();
            let symbol_width = grapheme.symbol.cell_width();

            // Symbols wider than the line limit are ignored upstream.
            if symbol_width > max_width {
                continue;
            }

            let word_found = non_whitespace_previous && is_whitespace;
            let trimmed_overflow =
                pending_line_len == 0 && trim && word_width + symbol_width > max_width;
            let whitespace_overflow =
                pending_line_len == 0 && trim && whitespace_width + symbol_width > max_width;
            let untrimmed_overflow = pending_line_len == 0
                && !trim
                && word_width + whitespace_width + symbol_width > max_width;

            // A finished segment can be appended to the current line.
            if word_found || trimmed_overflow || whitespace_overflow || untrimmed_overflow {
                if pending_line_len != 0 || !trim {
                    pending_line_len += pending_whitespace.len();
                    line_width += whitespace_width;
                }
                pending_line_len += pending_word_len;
                line_width += word_width;
                pending_whitespace.clear();
                whitespace_width = 0;
                word_width = 0;
                pending_word_len = 0;
            }

            let line_full = line_width >= max_width;
            let pending_word_overflow =
                symbol_width > 0 && line_width + whitespace_width + word_width >= max_width;

            // The current line is finished: emit it.
            if line_full || pending_word_overflow {
                let mut remaining_width = max_width.saturating_sub(line_width);
                lines += 1;
                line_width = 0;
                pending_line_len = 0;

                // Whitespace at the end of a line is dropped.
                while let Some(&width) = pending_whitespace.front() {
                    if width > remaining_width {
                        break;
                    }
                    whitespace_width -= width;
                    remaining_width -= width;
                    pending_whitespace.pop_front();
                }

                // Don't count the first whitespace toward the next word.
                if is_whitespace && pending_whitespace.is_empty() {
                    continue;
                }
            }

            if is_whitespace {
                whitespace_width += symbol_width;
                pending_whitespace.push_back(symbol_width);
            } else {
                word_width += symbol_width;
                pending_word_len += 1;
            }
            non_whitespace_previous = !is_whitespace;
        }
    }

    // Flush whatever remains of the input line.
    if pending_line_len == 0 && pending_word_len == 0 && !pending_whitespace.is_empty() && trim {
        lines += 1;
    }
    if pending_line_len != 0 || !trim {
        pending_line_len += pending_whitespace.len();
    }
    pending_line_len += pending_word_len;
    if pending_line_len != 0 {
        lines += 1;
    }
    if lines == 0 {
        lines = 1;
    }
    lines
}

#[pymethods]
impl Paragraph {
    #[new]
    pub fn new(text: &Text) -> Self {
        Self {
            text: text.clone(),
            block: None,
            style: None,
            wrap: false,
            trim: true,
            scroll_x: 0,
            scroll_y: 0,
            alignment: None,
        }
    }

    #[staticmethod]
    pub fn from_string(s: &str) -> Paragraph {
        Paragraph::new(&Text::from_string(s))
    }

    pub fn block(&self, block: &Block) -> Paragraph {
        let mut p = self.clone();
        p.block = Some(block.clone());
        p
    }
    pub fn style(&self, style: &Style) -> Paragraph {
        let mut p = self.clone();
        p.style = Some(style.clone());
        p
    }
    /// Enable or disable word wrapping, optionally trimming leading whitespace.
    #[pyo3(signature = (wrap=true, trim=true))]
    pub fn wrap(&self, wrap: bool, trim: bool) -> Paragraph {
        let mut p = self.clone();
        p.wrap = wrap;
        p.trim = trim;
        p
    }
    /// Enable wrapping with a [`Wrap`] configuration object.
    pub fn wrapping(&self, wrap: &Wrap) -> Paragraph {
        let mut p = self.clone();
        p.wrap = true;
        p.trim = wrap.trim;
        p
    }
    #[pyo3(signature = (y=0, x=0))]
    pub fn scroll(&self, y: u16, x: u16) -> Paragraph {
        let mut p = self.clone();
        p.scroll_y = y;
        p.scroll_x = x;
        p
    }
    pub fn alignment(&self, alignment: &str) -> Paragraph {
        let mut p = self.clone();
        p.alignment = Some(alignment.to_string());
        p
    }
    pub fn left_aligned(&self) -> Paragraph {
        self.alignment("left")
    }
    pub fn centered(&self) -> Paragraph {
        self.alignment("center")
    }
    pub fn right_aligned(&self) -> Paragraph {
        self.alignment("right")
    }

    /// Number of lines needed to render the paragraph in `width` columns.
    ///
    /// Accounts for wrapping and for the block's borders/padding/titles.
    /// Returns `0` when `width` is `0`.
    pub fn line_count(&self, width: u16) -> usize {
        if width < 1 {
            return 0;
        }
        let (_, _, top, bottom) = self.block_space();
        let count = if self.wrap {
            let text: RText<'static> = self.text.to_ratatui();
            text.lines
                .iter()
                .map(|line| wrapped_line_count(line, width, self.trim))
                .sum()
        } else {
            self.text.lines.len()
        };
        count
            .saturating_add(top as usize)
            .saturating_add(bottom as usize)
    }

    /// Maximum upstream Unicode string width, including block borders/padding.
    ///
    /// This matches ratatui's `Paragraph.line_width`, but may be smaller than
    /// the cell width used for rendering (for example, with halfwidth Katakana
    /// sound marks), so it does not always prevent clipping.
    pub fn line_width(&self) -> usize {
        let text: RText<'static> = self.text.to_ratatui();
        let width = text
            .lines
            .iter()
            .map(|line| line.width())
            .max()
            .unwrap_or_default();
        let (left, right, _, _) = self.block_space();
        width
            .saturating_add(left as usize)
            .saturating_add(right as usize)
    }

    fn __repr__(&self) -> String {
        format!(
            "Paragraph(lines={}, wrap={})",
            self.text.lines.len(),
            self.wrap
        )
    }
}

pub fn register_paragraph(_py: Python<'_>, m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<Paragraph>()?;
    Ok(())
}
