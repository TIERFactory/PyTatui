// IMPORTANT: to_ratatui() helpers are in plain `impl` blocks OUTSIDE #[pymethods]
// so PyO3 does not try to expose them to Python.

use crate::style::Style;
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use ratatui::style::Style as RStyle;
use ratatui::text::{Line as RLine, Masked as RMasked, Span as RSpan, Text as RText};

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

    pub fn width(&self) -> usize {
        self.to_ratatui().width()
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
        Line {
            spans: vec![Span::new(s.to_string(), None)],
            alignment: None,
            style: None,
        }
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
            let span_style = span.style.as_ref().map(|s| s.inner).unwrap_or_default();
            let rspan = span.to_ratatui();
            out.extend(
                rspan
                    .styled_graphemes(base.patch(span_style))
                    .map(|g| StyledGrapheme {
                        symbol: g.symbol.to_string(),
                        style: Style { inner: g.style },
                    }),
            );
        }
        out
    }

    pub fn push_span(&mut self, span: Span) {
        self.spans.push(span);
    }

    #[getter]
    pub fn spans(&self) -> Vec<Span> {
        self.spans.clone()
    }
    pub fn width(&self) -> usize {
        self.spans.iter().map(|s| s.width()).sum()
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
        Text {
            lines: if s.is_empty() {
                vec![Line::from_string("")]
            } else {
                s.lines().map(Line::from_string).collect()
            },
            alignment: None,
            style: None,
        }
    }

    pub fn push_line(&mut self, line: Line) {
        self.lines.push(line);
    }
    pub fn push_str(&mut self, s: &str) {
        self.lines.push(Line::from_string(s));
    }

    /// Append `span` to the last line, creating a line when the text is empty.
    pub fn push_span(&mut self, span: Span) {
        if let Some(last) = self.lines.last_mut() {
            last.spans.push(span);
        } else {
            self.lines.push(Line {
                spans: vec![span],
                alignment: None,
                style: None,
            });
        }
    }

    #[getter]
    pub fn height(&self) -> usize {
        self.lines.len()
    }
    pub fn width(&self) -> usize {
        self.lines.iter().map(|l| l.width()).max().unwrap_or(0)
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

    #[getter]
    pub fn lines(&self) -> Vec<Line> {
        self.lines.clone()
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

    fn __str__(&self) -> String {
        self.value()
    }

    fn __repr__(&self) -> String {
        format!("Masked({:?})", self.value())
    }
}

// ─── Helpers ─────────────────────────────────────────────────────────────────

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
