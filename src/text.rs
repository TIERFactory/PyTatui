// IMPORTANT: to_ratatui() helpers are in plain `impl` blocks OUTSIDE #[pymethods]
// so PyO3 does not try to expose them to Python.

use crate::style::Style;
use pyo3::exceptions::{PyIndexError, PyTypeError, PyValueError};
use pyo3::prelude::*;
use ratatui::buffer::{Buffer as RBuffer, CellWidth};
use ratatui::layout::{Alignment as RAlignment, Rect as RRect};
use ratatui::style::Style as RStyle;
use ratatui::text::{Line as RLine, Masked as RMasked, Span as RSpan, Text as RText};
use ratatui::widgets::Widget;

// ─── Cell-aware widget rendering ─────────────────────────────────────────────

fn rendered_span_width(span: &RSpan<'_>) -> usize {
    span.styled_graphemes(RStyle::default())
        .map(|grapheme| usize::from(grapheme.symbol.cell_width()))
        .sum()
}

pub(crate) fn rendered_line_width(line: &RLine<'_>) -> usize {
    line.spans.iter().map(rendered_span_width).sum()
}

/// Ratatui's Line widget reserves a column for controls it does not draw.
fn control_layout_width(content: &str) -> usize {
    let mut chars = content.chars().peekable();
    let mut width = 0;
    while let Some(ch) = chars.next() {
        if ch.is_control() {
            width += 1;
            if ch == '\r' && chars.peek() == Some(&'\n') {
                chars.next();
            }
        }
    }
    width
}

fn widget_span_width(span: &RSpan<'_>) -> usize {
    rendered_span_width(span) + control_layout_width(span.content.as_ref())
}

/// Skip graphemes omitted by styled_graphemes: controls, with CRLF as one.
fn skip_controls(content: &str, start: usize, end: usize, remaining: &mut usize) -> Option<usize> {
    let mut chars = content[start..end].char_indices().peekable();
    while let Some((offset, ch)) = chars.next() {
        let mut next = start + offset + ch.len_utf8();
        if ch == '\r' && chars.peek().is_some_and(|(_, next)| *next == '\n') {
            chars.next();
            next += 1;
        }
        *remaining -= 1;
        if *remaining == 0 {
            return Some(next);
        }
    }
    None
}

/// The widest suffix that fits, keeping partial wide graphemes off the buffer.
fn widget_span_suffix<'a>(span: &'a RSpan<'_>, width: usize, skipped: usize) -> (&'a str, usize) {
    let content = span.content.as_ref();
    let mut remaining = skipped;
    let mut previous_end = 0;
    for grapheme in span.styled_graphemes(RStyle::default()) {
        // Each symbol is a slice of this span's content.
        let start = grapheme.symbol.as_ptr().addr() - content.as_ptr().addr();
        if let Some(offset) = skip_controls(content, previous_end, start, &mut remaining) {
            return (&content[offset..], width - skipped);
        }
        previous_end = start + grapheme.symbol.len();
        let grapheme_width = usize::from(grapheme.symbol.cell_width());
        if grapheme_width > remaining {
            let partial_width = grapheme_width - remaining;
            return (&content[previous_end..], width - skipped - partial_width);
        }
        remaining -= grapheme_width;
        if remaining == 0 {
            return (&content[previous_end..], width - skipped);
        }
    }
    if let Some(offset) = skip_controls(content, previous_end, content.len(), &mut remaining) {
        return (&content[offset..], width - skipped);
    }
    (&content[content.len()..], 0)
}

fn render_line_cell_aware(
    line: &RLine<'_>,
    area: RRect,
    buffer: &mut RBuffer,
    parent_alignment: Option<RAlignment>,
) {
    let area = area.intersection(buffer.area);
    if area.is_empty() {
        return;
    }
    let area = RRect { height: 1, ..area };
    let widths: Vec<_> = line.spans.iter().map(widget_span_width).collect();

    // Preserve every upstream edge case when its own widths already agree.
    if line
        .spans
        .iter()
        .zip(&widths)
        .all(|(span, width)| span.width() == *width)
    {
        let mut line = line.clone();
        if line.alignment.is_none() {
            line.alignment = parent_alignment;
        }
        Widget::render(&line, area, buffer);
        return;
    }

    let line_width = widths
        .iter()
        .fold(0usize, |sum, width| sum.saturating_add(*width));
    if line_width == 0 {
        return;
    }
    buffer.set_style(area, line.style);
    let area_width = usize::from(area.width);
    let alignment = line
        .alignment
        .or(parent_alignment)
        .unwrap_or(RAlignment::Left);
    let difference = line_width.abs_diff(area_width);
    let offset = match alignment {
        RAlignment::Left => 0,
        RAlignment::Center => difference / 2,
        RAlignment::Right => difference,
    };
    let (mut cursor, mut skip) = if line_width <= area_width {
        (offset, 0)
    } else {
        (0, offset)
    };

    for (span, width) in line.spans.iter().zip(widths) {
        if skip >= width {
            skip -= width;
            continue;
        }
        let available = width - skip;
        let (content, suffix_width) = if skip == 0 {
            (span.content.as_ref(), width)
        } else {
            widget_span_suffix(span, width, skip)
        };
        skip = 0;
        cursor = cursor.saturating_add(available.saturating_sub(suffix_width));
        if cursor >= area_width {
            break;
        }
        let x_offset = cursor as u16;
        let span_area = RRect {
            x: area.x + x_offset,
            y: area.y,
            width: area.width - x_offset,
            height: 1,
        };
        Widget::render(RSpan::styled(content, span.style), span_area, buffer);
        cursor = cursor.saturating_add(suffix_width);
    }
}

// ─── Span ────────────────────────────────────────────────────────────────────

#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Debug)]
pub struct Span {
    pub(crate) content: String,
    pub(crate) style: Option<Style>,
}

// Rust-only helper — NOT in #[pymethods]
impl Span {
    pub(crate) fn to_ratatui(&self) -> RSpan<'static> {
        match &self.style {
            Some(s) => RSpan::styled(self.content.clone(), s.inner),
            None => RSpan::raw(self.content.clone()),
        }
    }

    /// Wrap this span in a single-span `Line` carrying the given alignment.
    fn line_with_alignment(&self, alignment: &str) -> Line {
        Line {
            spans: vec![self.clone()],
            alignment: Some(alignment.to_owned()),
            style: None,
        }
    }
}

#[pymethods]
impl Span {
    #[new]
    #[pyo3(signature = (content, style=None))]
    pub fn new(content: String, style: Option<Style>) -> Self {
        Self { content, style }
    }

    #[getter]
    pub fn content(&self) -> &str {
        &self.content
    }
    #[getter]
    pub fn style(&self) -> Option<Style> {
        self.style.clone()
    }

    pub fn styled(&self, style: &Style) -> Span {
        Span {
            content: self.content.clone(),
            style: Some(style.clone()),
        }
    }

    /// Construct a styled span without colliding with the `styled()` builder.
    #[staticmethod]
    pub fn from_styled(content: &str, style: &Style) -> Span {
        Span::new(content.to_owned(), Some(style.clone()))
    }

    /// Return a copy with different content, preserving the style.
    pub fn with_content(&self, content: String) -> Span {
        Span {
            content,
            style: self.style.clone(),
        }
    }

    /// Create a span with the default (unstyled) style.
    ///
    /// Unlike `Span(...)`, this never attaches a style:
    ///
    /// ```python
    /// Span.raw("hello")
    /// ```
    #[staticmethod]
    pub fn raw(content: &str) -> Span {
        Span {
            content: content.to_string(),
            style: None,
        }
    }

    /// Patch this span's style with `style`, overriding only the fields `style` sets.
    pub fn patch_style(&self, style: &Style) -> Span {
        let base = self.style.as_ref().map(|s| s.inner).unwrap_or_default();
        Span {
            content: self.content.clone(),
            style: Some(Style {
                inner: base.patch(style.inner),
            }),
        }
    }

    /// Reset this span's style — equivalent to `patch_style(Style.reset())`.
    pub fn reset_style(&self) -> Span {
        let base = self.style.as_ref().map(|s| s.inner).unwrap_or_default();
        Span {
            content: self.content.clone(),
            style: Some(Style {
                inner: base.patch(RStyle::reset()),
            }),
        }
    }

    /// Split this span into grapheme clusters, each paired with its resolved `Style`.
    ///
    /// `base_style` is patched with this span's style, matching upstream
    /// `Span::styled_graphemes`. A list is returned because Python cannot hold the
    /// borrowing iterator.
    #[pyo3(signature = (base_style=None))]
    pub fn styled_graphemes(&self, base_style: Option<&Style>) -> Vec<StyledGrapheme> {
        let base = base_style.map(|s| s.inner).unwrap_or_default();
        let span = self.to_ratatui();
        span.styled_graphemes(base)
            .map(|g| StyledGrapheme {
                symbol: g.symbol.to_string(),
                style: Style { inner: g.style },
            })
            .collect()
    }

    /// Convert this span into a left-aligned `Line`.
    #[allow(clippy::wrong_self_convention)]
    pub fn into_left_aligned_line(&self) -> Line {
        self.line_with_alignment("left")
    }

    /// Upstream alias of `into_left_aligned_line()` (deprecated in Rust).
    pub fn to_left_aligned_line(&self) -> Line {
        self.line_with_alignment("left")
    }

    /// Convert this span into a centered `Line`.
    #[allow(clippy::wrong_self_convention)]
    pub fn into_centered_line(&self) -> Line {
        self.line_with_alignment("center")
    }

    /// Upstream alias of `into_centered_line()` (deprecated in Rust).
    pub fn to_centered_line(&self) -> Line {
        self.line_with_alignment("center")
    }

    /// Convert this span into a right-aligned `Line`.
    #[allow(clippy::wrong_self_convention)]
    pub fn into_right_aligned_line(&self) -> Line {
        self.line_with_alignment("right")
    }

    /// Upstream alias of `into_right_aligned_line()` (deprecated in Rust).
    pub fn to_right_aligned_line(&self) -> Line {
        self.line_with_alignment("right")
    }

    /// Return the upstream Unicode string width, not necessarily rendered cell width.
    ///
    /// Buffer rendering filters controls and measures each grapheme using ratatui's
    /// `CellWidth`, which adjusts halfwidth Katakana sound marks. Use
    /// `rendered_width()` to measure the cells used by buffer writes.
    pub fn width(&self) -> usize {
        self.to_ratatui().width()
    }

    /// Sum ratatui's cell widths for this span's non-control graphemes.
    ///
    /// Unlike `width()`, this matches buffer writes. Line and Text widgets retain
    /// upstream spacing for controls, and actual terminals may render differently.
    pub fn rendered_width(&self) -> usize {
        rendered_span_width(&self.to_ratatui())
    }

    fn __str__(&self) -> &str {
        &self.content
    }
    fn __repr__(&self) -> String {
        format!("Span({:?})", self.content)
    }
}

// ─── Line ────────────────────────────────────────────────────────────────────

#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Debug)]
pub struct Line {
    pub(crate) spans: Vec<Span>,
    pub(crate) alignment: Option<String>,
    pub(crate) style: Option<Style>,
}

// Rust-only helper
impl Line {
    pub(crate) fn to_ratatui(&self) -> RLine<'static> {
        let spans: Vec<RSpan<'static>> = self.spans.iter().map(|s| s.to_ratatui()).collect();
        let mut line = RLine::from(spans);
        if let Some(ref align) = self.alignment {
            line = match align.as_str() {
                "center" => line.centered(),
                "right" => line.right_aligned(),
                _ => line.left_aligned(),
            };
        }
        if let Some(ref s) = self.style {
            line = line.style(s.inner);
        }
        line
    }

    /// Render this line with cell-aware span layout; for Frame dispatch.
    pub(crate) fn render_cell_aware(&self, area: RRect, buffer: &mut RBuffer) {
        render_line_cell_aware(&self.to_ratatui(), area, buffer, None);
    }
}

#[pymethods]
impl Line {
    #[new]
    #[pyo3(signature = (spans=None, style=None))]
    pub fn new(spans: Option<Vec<Span>>, style: Option<Style>) -> Self {
        Self {
            spans: spans.unwrap_or_default(),
            alignment: None,
            style,
        }
    }

    #[staticmethod]
    pub fn from_string(s: &str) -> Line {
        Line::raw(s)
    }

    /// Construct a styled line without colliding with the `styled()` builder.
    #[staticmethod]
    pub fn from_styled(content: &str, style: &Style) -> Line {
        Line::raw(content).styled(style)
    }

    pub fn left_aligned(&self) -> Line {
        let mut l = self.clone();
        l.alignment = Some("left".into());
        l
    }
    pub fn centered(&self) -> Line {
        let mut l = self.clone();
        l.alignment = Some("center".into());
        l
    }
    pub fn right_aligned(&self) -> Line {
        let mut l = self.clone();
        l.alignment = Some("right".into());
        l
    }

    pub fn styled(&self, style: &Style) -> Line {
        let mut l = self.clone();
        l.style = Some(style.clone());
        l
    }

    /// Create a line from raw content with the default style.
    ///
    /// Newlines in `content` are removed (upstream `Line::raw` splits them into spans).
    #[staticmethod]
    pub fn raw(content: &str) -> Line {
        Line {
            spans: content.lines().map(Span::raw).collect(),
            alignment: None,
            style: None,
        }
    }

    /// Replace this line's style, discarding any previous style.
    pub fn style(&self, style: &Style) -> Line {
        let mut l = self.clone();
        l.style = Some(style.clone());
        l
    }

    /// The line's explicitly assigned style, if any.
    #[getter]
    pub fn current_style(&self) -> Option<Style> {
        self.style.clone()
    }

    /// The line's explicitly assigned alignment, if any.
    #[getter]
    pub fn current_alignment(&self) -> Option<String> {
        self.alignment.clone()
    }

    /// Return a copy with the supplied spans.
    pub fn with_spans(&self, spans: Vec<Span>) -> Line {
        let mut line = self.clone();
        line.spans = spans;
        line
    }

    /// Set the alignment of this line.
    ///
    /// `alignment` accepts `"left"`, `"center"`, `"right"` (case-insensitive) or an
    /// `Alignment` enum member.
    pub fn alignment(&self, alignment: &Bound<'_, PyAny>) -> PyResult<Line> {
        let mut l = self.clone();
        l.alignment = Some(alignment_name(alignment)?);
        Ok(l)
    }

    /// Patch this line's style with `style`, overriding only the fields `style` sets.
    pub fn patch_style(&self, style: &Style) -> Line {
        let base = self.style.as_ref().map(|s| s.inner).unwrap_or_default();
        let mut l = self.clone();
        l.style = Some(Style {
            inner: base.patch(style.inner),
        });
        l
    }

    /// Reset this line's style — equivalent to `patch_style(Style.reset())`.
    pub fn reset_style(&self) -> Line {
        let base = self.style.as_ref().map(|s| s.inner).unwrap_or_default();
        let mut l = self.clone();
        l.style = Some(Style {
            inner: base.patch(RStyle::reset()),
        });
        l
    }

    /// Split this line into grapheme clusters, each paired with its resolved `Style`.
    ///
    /// `base_style` is patched with this line's style and then with each span's style,
    /// matching upstream `Line::styled_graphemes`. A list is returned because Python
    /// cannot hold the borrowing iterator.
    #[pyo3(signature = (base_style=None))]
    pub fn styled_graphemes(&self, base_style: Option<&Style>) -> Vec<StyledGrapheme> {
        let base = base_style.map(|s| s.inner).unwrap_or_default();
        let line_style = self.style.as_ref().map(|s| s.inner).unwrap_or_default();
        let base = base.patch(line_style);
        let mut out: Vec<StyledGrapheme> = Vec::new();
        for span in &self.spans {
            let rspan = span.to_ratatui();
            out.extend(rspan.styled_graphemes(base).map(|g| StyledGrapheme {
                symbol: g.symbol.to_string(),
                style: Style { inner: g.style },
            }));
        }
        out
    }

    /// Append a `Span` or a string.
    pub fn push_span(&mut self, span: &Bound<'_, PyAny>) -> PyResult<()> {
        self.spans.push(span_arg(span)?);
        Ok(())
    }

    /// Replace a span by index; negative indices count from the end.
    pub fn set_span(&mut self, index: isize, span: &Bound<'_, PyAny>) -> PyResult<()> {
        let index = checked_index(index, self.spans.len())?;
        self.spans[index] = span_arg(span)?;
        Ok(())
    }

    /// A snapshot of the spans; use `set_span()` to edit this line.
    #[getter]
    pub fn spans(&self) -> Vec<Span> {
        self.spans.clone()
    }

    /// Sum the upstream Unicode string widths of the individual spans.
    ///
    /// This can differ from the cell width used by buffer rendering, which
    /// measures each grapheme separately. Use `rendered_width()` for buffer writes.
    pub fn width(&self) -> usize {
        self.spans.iter().map(|s| s.width()).sum()
    }

    /// Sum non-control grapheme cell widths across the spans.
    ///
    /// Direct Line widget layout retains ratatui's spacing for control characters,
    /// so its layout width can exceed this value. Other built-in widgets may
    /// still use upstream Line layout for their titles or labels.
    pub fn rendered_width(&self) -> usize {
        self.spans.iter().map(Span::rendered_width).sum()
    }

    fn __str__(&self) -> String {
        self.spans
            .iter()
            .map(|span| span.content.as_str())
            .collect()
    }
    fn __repr__(&self) -> String {
        format!("Line(spans={})", self.spans.len())
    }
}

// ─── Text ────────────────────────────────────────────────────────────────────

#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Debug)]
pub struct Text {
    pub(crate) lines: Vec<Line>,
    pub(crate) alignment: Option<String>,
    pub(crate) style: Option<Style>,
}

// Rust-only helper
impl Text {
    pub(crate) fn to_ratatui(&self) -> RText<'static> {
        let rlines: Vec<RLine<'static>> = self.lines.iter().map(|l| l.to_ratatui()).collect();
        let mut t = RText::from(rlines);
        if let Some(ref s) = self.style {
            t = t.style(s.inner);
        }
        if let Some(ref align) = self.alignment {
            t = match align.as_str() {
                "center" => t.centered(),
                "right" => t.right_aligned(),
                _ => t.left_aligned(),
            };
        }
        t
    }

    /// Render this text with cell-aware line layout; for Frame dispatch.
    pub(crate) fn render_cell_aware(&self, area: RRect, buffer: &mut RBuffer) {
        let text = self.to_ratatui();
        let area = area.intersection(buffer.area);
        buffer.set_style(area, text.style);
        for (line, line_area) in text.lines.iter().zip(area.rows()) {
            render_line_cell_aware(line, line_area, buffer, text.alignment);
        }
    }
}

#[pymethods]
impl Text {
    #[new]
    #[pyo3(signature = (lines=None, style=None))]
    pub fn new(lines: Option<Vec<Line>>, style: Option<Style>) -> Self {
        Self {
            lines: lines.unwrap_or_default(),
            alignment: None,
            style,
        }
    }

    #[staticmethod]
    pub fn from_string(s: &str) -> Text {
        Text::raw(s)
    }

    /// Construct styled text without colliding with the `styled()` builder.
    #[staticmethod]
    pub fn from_styled(content: &str, style: &Style) -> Text {
        Text::raw(content).styled(style)
    }

    /// Convert a masked value to text without exposing the original string.
    #[staticmethod]
    pub fn from_masked(value: &Masked) -> Text {
        Text::raw(&value.value())
    }

    /// Append a `Line`, `Span`, or string as one line.
    pub fn push_line(&mut self, line: &Bound<'_, PyAny>) -> PyResult<()> {
        self.lines.push(line_arg(line)?);
        Ok(())
    }
    /// Append a string as one line, removing any embedded newlines.
    pub fn push_str(&mut self, s: &str) {
        self.lines.push(Line::from_string(s));
    }

    /// Append a `Span` or string to the last line, creating a line if needed.
    pub fn push_span(&mut self, span: &Bound<'_, PyAny>) -> PyResult<()> {
        let span = span_arg(span)?;
        if let Some(last) = self.lines.last_mut() {
            last.spans.push(span);
        } else {
            self.lines.push(Line {
                spans: vec![span],
                alignment: None,
                style: None,
            });
        }
        Ok(())
    }

    /// Replace a line by index; negative indices count from the end.
    pub fn set_line(&mut self, index: isize, line: &Bound<'_, PyAny>) -> PyResult<()> {
        let index = checked_index(index, self.lines.len())?;
        self.lines[index] = line_arg(line)?;
        Ok(())
    }

    #[getter]
    pub fn height(&self) -> usize {
        self.lines.len()
    }

    /// Maximum upstream Unicode string width among the lines.
    pub fn width(&self) -> usize {
        self.lines.iter().map(|l| l.width()).max().unwrap_or(0)
    }

    /// Maximum non-control grapheme cell width among the lines.
    ///
    /// Direct Text widget layout retains ratatui's spacing for controls.
    pub fn rendered_width(&self) -> usize {
        self.lines
            .iter()
            .map(Line::rendered_width)
            .max()
            .unwrap_or(0)
    }

    /// Left-align this text (shortcut for `alignment("left")`).
    pub fn left_aligned(&self) -> Text {
        let mut t = self.clone();
        t.alignment = Some("left".into());
        t
    }

    pub fn centered(&self) -> Text {
        let mut t = self.clone();
        t.alignment = Some("center".into());
        t
    }
    pub fn right_aligned(&self) -> Text {
        let mut t = self.clone();
        t.alignment = Some("right".into());
        t
    }
    pub fn styled(&self, style: &Style) -> Text {
        let mut t = self.clone();
        t.style = Some(style.clone());
        t
    }

    /// Create text from raw content, splitting it into lines.
    ///
    /// An empty string produces a single empty line, matching upstream `Text::raw`.
    #[staticmethod]
    pub fn raw(content: &str) -> Text {
        let lines = if content.is_empty() {
            vec![Line::from_string("")]
        } else {
            content.lines().map(Line::from_string).collect()
        };
        Text {
            lines,
            alignment: None,
            style: None,
        }
    }

    /// Replace this text's style, discarding any previous style.
    pub fn style(&self, style: &Style) -> Text {
        let mut t = self.clone();
        t.style = Some(style.clone());
        t
    }

    /// The text's explicitly assigned style, if any.
    #[getter]
    pub fn current_style(&self) -> Option<Style> {
        self.style.clone()
    }

    /// The text's explicitly assigned alignment, if any.
    #[getter]
    pub fn current_alignment(&self) -> Option<String> {
        self.alignment.clone()
    }

    /// Return a copy with the supplied lines.
    pub fn with_lines(&self, lines: Vec<Line>) -> Text {
        let mut text = self.clone();
        text.lines = lines;
        text
    }

    /// Patch this text's style with `style`, overriding only the fields `style` sets.
    pub fn patch_style(&self, style: &Style) -> Text {
        let base = self.style.as_ref().map(|s| s.inner).unwrap_or_default();
        let mut t = self.clone();
        t.style = Some(Style {
            inner: base.patch(style.inner),
        });
        t
    }

    /// Reset this text's style — equivalent to `patch_style(Style.reset())`.
    pub fn reset_style(&self) -> Text {
        let base = self.style.as_ref().map(|s| s.inner).unwrap_or_default();
        let mut t = self.clone();
        t.style = Some(Style {
            inner: base.patch(RStyle::reset()),
        });
        t
    }

    /// Set the alignment of this text.
    ///
    /// `alignment` accepts `"left"`, `"center"`, `"right"` (case-insensitive) or an
    /// `Alignment` enum member.
    pub fn alignment(&self, alignment: &Bound<'_, PyAny>) -> PyResult<Text> {
        let mut t = self.clone();
        t.alignment = Some(alignment_name(alignment)?);
        Ok(t)
    }

    /// A snapshot of the lines; use `set_line()` to edit this text.
    #[getter]
    pub fn lines(&self) -> Vec<Line> {
        self.lines.clone()
    }
    fn __str__(&self) -> String {
        self.lines
            .iter()
            .map(Line::__str__)
            .collect::<Vec<_>>()
            .join("\n")
    }
    fn __repr__(&self) -> String {
        format!("Text(lines={})", self.lines.len())
    }
}

// ─── StyledGrapheme ──────────────────────────────────────────────────────────

/// A single grapheme cluster paired with the style it renders with.
///
/// Upstream this is not part of the `Text -> Line -> Span` hierarchy; it is a
/// rendering-oriented unit returned by `Span.styled_graphemes()` and
/// `Line.styled_graphemes()`.
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Debug)]
pub struct StyledGrapheme {
    pub(crate) symbol: String,
    pub(crate) style: Style,
}

#[pymethods]
impl StyledGrapheme {
    /// Create a styled grapheme from a symbol and an optional style.
    #[new]
    #[pyo3(signature = (symbol, style=None))]
    pub fn new(symbol: String, style: Option<Style>) -> Self {
        Self {
            symbol,
            style: style.unwrap_or(Style {
                inner: RStyle::default(),
            }),
        }
    }

    /// The grapheme cluster, e.g. `"a"` or `"👍"`.
    #[getter]
    pub fn symbol(&self) -> &str {
        &self.symbol
    }

    /// The resolved style for this grapheme.
    #[getter]
    pub fn style(&self) -> Style {
        self.style.clone()
    }

    /// Whether the symbol is whitespace (zero-width space counts; NBSP does not).
    pub fn is_whitespace(&self) -> bool {
        const NBSP: &str = "\u{00a0}";
        const ZWSP: &str = "\u{200b}";
        let symbol = self.symbol.as_str();
        symbol == ZWSP || (symbol.chars().all(char::is_whitespace) && symbol != NBSP)
    }

    fn __repr__(&self) -> String {
        format!("StyledGrapheme({:?}, {:?})", self.symbol, self.style.inner)
    }
}

// ─── Masked ──────────────────────────────────────────────────────────────────

/// A string that is masked when displayed — useful for password fields.
///
/// ```python
/// from pytatui import Masked
///
/// secret = Masked("hunter2", "*")
/// secret.value()      # "*******"
/// secret.mask_char()  # "*"
/// ```
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Debug)]
pub struct Masked {
    pub(crate) inner: RMasked<'static>,
}

#[pymethods]
impl Masked {
    /// Wrap `value`, replacing every character with `mask_char` when displayed.
    #[new]
    pub fn new(value: String, mask_char: char) -> Self {
        Self {
            inner: RMasked::new(value, mask_char),
        }
    }

    /// The character every displayed character is replaced with.
    pub fn mask_char(&self) -> char {
        self.inner.mask_char()
    }

    /// The masked value — one `mask_char` per character of the original string.
    pub fn value(&self) -> String {
        self.inner.value().into_owned()
    }

    /// Convert to renderable text containing only the masked value.
    pub fn to_text(&self) -> Text {
        Text::raw(&self.value())
    }

    fn __str__(&self) -> String {
        self.value()
    }

    fn __repr__(&self) -> String {
        format!("Masked({:?})", self.value())
    }
}

// ─── Helpers ─────────────────────────────────────────────────────────────────

fn span_arg(value: &Bound<'_, PyAny>) -> PyResult<Span> {
    if let Ok(span) = value.extract::<PyRef<'_, Span>>() {
        return Ok((*span).clone());
    }
    if let Ok(text) = value.extract::<String>() {
        return Ok(Span::new(text, None));
    }
    Err(PyTypeError::new_err("expected a Span or str"))
}

fn line_arg(value: &Bound<'_, PyAny>) -> PyResult<Line> {
    if let Ok(line) = value.extract::<PyRef<'_, Line>>() {
        return Ok((*line).clone());
    }
    if let Ok(span) = value.extract::<PyRef<'_, Span>>() {
        return Ok(Line {
            spans: vec![(*span).clone()],
            alignment: None,
            style: None,
        });
    }
    if let Ok(text) = value.extract::<String>() {
        return Ok(Line::from_string(&text));
    }
    Err(PyTypeError::new_err("expected a Line, Span, or str"))
}

fn checked_index(index: isize, len: usize) -> PyResult<usize> {
    let index = if index < 0 {
        index.saturating_add(len as isize)
    } else {
        index
    };
    if index < 0 || index as usize >= len {
        Err(PyIndexError::new_err("index out of range"))
    } else {
        Ok(index as usize)
    }
}

/// Normalise an alignment argument to `"left"`, `"center"` or `"right"`.
///
/// Accepts the strings themselves (case-insensitive) as well as `pytatui.Alignment`
/// members, whose string form is `"Alignment.Center"`.
fn alignment_name(value: &Bound<'_, PyAny>) -> PyResult<String> {
    let raw = match value.extract::<String>() {
        Ok(text) => text,
        Err(_) => value.str()?.to_string_lossy().into_owned(),
    };
    let variant = raw.rsplit('.').next().unwrap_or(raw.as_str());
    let lowered = variant.trim().to_lowercase();
    match lowered.as_str() {
        "left" => Ok("left".to_owned()),
        "center" | "centre" => Ok("center".to_owned()),
        "right" => Ok("right".to_owned()),
        _ => Err(PyValueError::new_err(format!(
            "invalid alignment {raw:?}: expected 'left', 'center', 'right' or an Alignment member"
        ))),
    }
}

// ─── Registration ─────────────────────────────────────────────────────────────

pub fn register_text(_py: Python<'_>, m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<Span>()?;
    m.add_class::<Line>()?;
    m.add_class::<Text>()?;
    m.add_class::<StyledGrapheme>()?;
    m.add_class::<Masked>()?;
    Ok(())
}
