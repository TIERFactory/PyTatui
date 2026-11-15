//! `Terminal`, `Frame`, and key events.
//!
//! `Terminal` owns the crossterm backend and drives the render loop.
//! Each `draw` call hands the callback a short-lived `Frame`.
//!
//! This module also binds the ratatui bootstrap helpers (`init`, `restore`,
//! `run`, …) and the supporting `TerminalOptions` / `Viewport` /
//! `CompletedFrame` types.

// Python-facing constructors deliberately mirror upstream variant names
// (`Viewport.Inline`, `Viewport.Fixed`, …), which are not snake_case.
#![allow(non_snake_case)]

use std::io::{self, Stdout};
use std::time::Duration;

use pyo3::exceptions::{PyAttributeError, PyRuntimeError, PyValueError};
use pyo3::prelude::*;

use crossterm::{
    event::{
        self, Event, KeyCode as CtKeyCode, KeyEvent as CtKeyEvent, KeyEventKind as CtKeyEventKind,
        KeyEventState as CtKeyEventState, KeyModifiers,
    },
    execute,
    terminal::{
        EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
        is_raw_mode_enabled,
    },
};
use ratatui::{
    CompletedFrame as RCompletedFrame, Frame as RFrame, Terminal as RTerminal,
    TerminalOptions as RTerminalOptions, Viewport as RViewport,
    backend::{
        Backend, ClearType as RClearType, CrosstermBackend, TestBackend as RTestBackend,
        WindowSize as RWindowSize,
    },
    buffer::{Buffer as RBuffer, Cell as RCell},
    layout::{Position as RPosition, Rect as RRect, Size as RSize},
};

use crate::backend::{TestBackend, WindowSize};
use crate::buffer::Buffer;
use crate::calendar::Monthly;
use crate::canvas::{Canvas, Map};
use crate::chart::Chart;
use crate::crossterm::event::{
    KeyCode as PyKeyCode, KeyEventKind as PyKeyEventKind, KeyEventState as PyKeyEventState,
    KeyModifiers as PyKeyModifiers, PyEvent,
};
use crate::errors::{io_err_to_py, render_err_to_py};
use crate::layout::{Position, Rect, Size};
use crate::prompts::{PasswordPrompt, TextPrompt, TextState};
use crate::text::{Line, Span, Text};
use crate::widgets::{
    BarChart, Block, Clear, Fill, Gauge, LineGauge, List, ListState, Paragraph, RatatuiLogo,
    RatatuiMascot, Scrollbar, ScrollbarState, Sparkline, Table, TableState, Tabs,
};

// ─── Key events ───────────────────────────────────────────────────────────────

/// A keyboard event from `Terminal.poll_event` or an `Event`'s key accessors.
///
/// `code` is the key name: a printable character (`"a"`, `"Z"`, `"5"`),
/// or one of `Enter`, `Esc`, `Backspace`, `Delete`, `Tab`, `BackTab`,
/// `Up`, `Down`, `Left`, `Right`, `Home`, `End`, `PageUp`, `PageDown`,
/// `Insert`, `F1`–`F12` or `Null`. Extended keys use their Rust variant name.
/// The `key_code` and `modifiers` properties preserve the complete event;
/// `ctrl`/`alt`/`shift` are convenience flags.
///
/// `kind` is `"press"`, `"repeat"` or `"release"` and `state` carries the
/// kitty keyboard-protocol state flags.
///
/// ```python
/// from pytatui import KeyCode, KeyEvent, KeyEventKind, KeyModifiers
///
/// ev = KeyEvent.new_with_kind(KeyCode.char("q"), KeyModifiers.control(), KeyEventKind.Press)
/// ev.is_press()   # True
/// ev.kind         # "press"
/// ```
#[pyclass(module = "pytatui", name = "KeyEvent", from_py_object)]
#[derive(Clone, Debug)]
pub struct PyKeyEvent {
    /// Key code as a string (e.g. `"a"`, `"Enter"`, `"Esc"`, `"Up"`, `"F1"`).
    #[pyo3(get)]
    pub code: String,
    /// Whether Ctrl was held.
    #[pyo3(get)]
    pub ctrl: bool,
    /// Whether Alt (Option on macOS) was held.
    #[pyo3(get)]
    pub alt: bool,
    /// Whether Shift was held.
    #[pyo3(get)]
    pub shift: bool,
    /// The event kind as `"press"`, `"repeat"` or `"release"`.
    #[pyo3(get)]
    pub kind: String,
    /// Extra kitty keyboard-protocol state (see the `state` property).
    pub(crate) state: CtKeyEventState,
    raw_code: CtKeyCode,
    raw_kind: CtKeyEventKind,
    modifiers: KeyModifiers,
}

/// Stable snake_case name for a crossterm key-event kind.
fn key_kind_str(kind: CtKeyEventKind) -> String {
    match kind {
        CtKeyEventKind::Press => "press",
        CtKeyEventKind::Repeat => "repeat",
        CtKeyEventKind::Release => "release",
    }
    .to_string()
}

/// Convert a Python `KeyEventKind` enum value into crossterm's kind.
fn key_kind_to_crossterm(kind: &PyKeyEventKind) -> CtKeyEventKind {
    match kind {
        PyKeyEventKind::Press => CtKeyEventKind::Press,
        PyKeyEventKind::Repeat => CtKeyEventKind::Repeat,
        PyKeyEventKind::Release => CtKeyEventKind::Release,
    }
}

pub(crate) fn key_code_str(kc: &CtKeyCode) -> String {
    match kc {
        CtKeyCode::Char(c) => c.to_string(),
        CtKeyCode::Enter => "Enter".into(),
        CtKeyCode::Esc => "Esc".into(),
        CtKeyCode::Backspace => "Backspace".into(),
        CtKeyCode::Delete => "Delete".into(),
        CtKeyCode::Tab => "Tab".into(),
        CtKeyCode::BackTab => "BackTab".into(),
        CtKeyCode::Up => "Up".into(),
        CtKeyCode::Down => "Down".into(),
        CtKeyCode::Left => "Left".into(),
        CtKeyCode::Right => "Right".into(),
        CtKeyCode::Home => "Home".into(),
        CtKeyCode::End => "End".into(),
        CtKeyCode::PageUp => "PageUp".into(),
        CtKeyCode::PageDown => "PageDown".into(),
        CtKeyCode::Insert => "Insert".into(),
        CtKeyCode::F(n) => format!("F{n}"),
        CtKeyCode::Null => "Null".into(),
        _ => format!("{kc:?}"),
    }
}

impl PyKeyEvent {
    /// Build a Python key event from a crossterm key event.
    pub(crate) fn from_crossterm(key: CtKeyEvent) -> Self {
        Self {
            code: key_code_str(&key.code),
            ctrl: key.modifiers.contains(KeyModifiers::CONTROL),
            alt: key.modifiers.contains(KeyModifiers::ALT),
            shift: key.modifiers.contains(KeyModifiers::SHIFT),
            kind: key_kind_str(key.kind),
            state: key.state,
            raw_code: key.code,
            raw_kind: key.kind,
            modifiers: key.modifiers,
        }
    }
}

#[pymethods]
impl PyKeyEvent {
    /// Create a key-press event from a `KeyCode` and optional modifiers.
    ///
    /// Mirrors upstream `KeyEvent::new`, which always produces a press event.
    #[new]
    #[pyo3(signature = (code, modifiers=None))]
    pub fn new(code: &PyKeyCode, modifiers: Option<&PyKeyModifiers>) -> Self {
        let modifiers = modifiers.map_or(KeyModifiers::NONE, |m| m.inner);
        Self::from_crossterm(CtKeyEvent::new(code.inner, modifiers))
    }

    /// Create a key event with an explicit kind (press/repeat/release).
    ///
    /// Mirrors upstream `KeyEvent::new_with_kind`.
    #[staticmethod]
    pub fn new_with_kind(
        code: &PyKeyCode,
        modifiers: &PyKeyModifiers,
        kind: &PyKeyEventKind,
    ) -> Self {
        Self::from_crossterm(CtKeyEvent::new_with_kind(
            code.inner,
            modifiers.inner,
            key_kind_to_crossterm(kind),
        ))
    }

    /// Create a key event with an explicit kind and kitty-protocol state.
    ///
    /// Mirrors upstream `KeyEvent::new_with_kind_and_state`.
    #[staticmethod]
    pub fn new_with_kind_and_state(
        code: &PyKeyCode,
        modifiers: &PyKeyModifiers,
        kind: &PyKeyEventKind,
        state: &PyKeyEventState,
    ) -> Self {
        Self::from_crossterm(CtKeyEvent::new_with_kind_and_state(
            code.inner,
            modifiers.inner,
            key_kind_to_crossterm(kind),
            state.inner,
        ))
    }

    /// `True` for a key-press event.
    pub fn is_press(&self) -> bool {
        self.kind == "press"
    }

    /// `True` for a key-release event.
    pub fn is_release(&self) -> bool {
        self.kind == "release"
    }

    /// `True` for a key-repeat event.
    pub fn is_repeat(&self) -> bool {
        self.kind == "repeat"
    }

    /// Extra kitty keyboard-protocol state flags.
    #[getter]
    pub fn state(&self) -> PyKeyEventState {
        PyKeyEventState { inner: self.state }
    }

    /// The event kind as a `KeyEventKind`, alongside the legacy `kind` string.
    #[getter]
    pub fn kind_enum(&self) -> PyKeyEventKind {
        match self.raw_kind {
            CtKeyEventKind::Press => PyKeyEventKind::Press,
            CtKeyEventKind::Repeat => PyKeyEventKind::Repeat,
            CtKeyEventKind::Release => PyKeyEventKind::Release,
        }
    }

    /// The complete Crossterm key code, including media and modifier keys.
    #[getter]
    pub fn key_code(&self) -> PyKeyCode {
        PyKeyCode {
            inner: self.raw_code,
        }
    }

    /// All modifier flags, including Super, Hyper and Meta.
    #[getter]
    pub fn modifiers(&self) -> PyKeyModifiers {
        PyKeyModifiers {
            inner: self.modifiers,
        }
    }

    fn __eq__(&self, other: &PyKeyEvent) -> bool {
        CtKeyEvent::new_with_kind_and_state(
            self.raw_code,
            self.modifiers,
            self.raw_kind,
            self.state,
        ) == CtKeyEvent::new_with_kind_and_state(
            other.raw_code,
            other.modifiers,
            other.raw_kind,
            other.state,
        )
    }

    fn __repr__(&self) -> String {
        format!(
            "KeyEvent(code={:?}, ctrl={}, alt={}, shift={}, kind={:?})",
            self.code, self.ctrl, self.alt, self.shift, self.kind
        )
    }
}

// ─── Viewport ─────────────────────────────────────────────────────────────────

/// The area of the terminal that ratatui draws into.
///
/// - `Viewport.Fullscreen`: own the whole terminal (the default).
/// - `Viewport.Inline(height)`: draw a block of `height` lines inline.
/// - `Viewport.Fixed(area)`: draw into one fixed region of the terminal.
///
/// ```python
/// from pytatui import Rect, Viewport
///
/// Viewport.Fullscreen
/// Viewport.Inline(5)
/// Viewport.Fixed(Rect(10, 5, 20, 4))
/// ```
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Debug)]
pub struct Viewport {
    pub(crate) inner: RViewport,
}

impl Viewport {
    pub(crate) fn from_inner(inner: RViewport) -> Self {
        Self { inner }
    }
}

#[pymethods]
impl Viewport {
    /// The fullscreen viewport (the default): ratatui owns the terminal.
    #[classattr]
    pub fn Fullscreen() -> Self {
        Self::from_inner(RViewport::Fullscreen)
    }

    /// An inline viewport `height` lines tall.
    ///
    /// Inline viewports span the full terminal width and are anchored to the
    /// cursor row when the terminal is created.
    #[staticmethod]
    pub fn Inline(height: u16) -> Self {
        Self::from_inner(RViewport::Inline(height))
    }

    /// A fixed viewport covering `area` in terminal coordinates.
    ///
    /// Fixed viewports are not resized automatically; call
    /// `Terminal.resize(area)` when the region changes.
    #[staticmethod]
    pub fn Fixed(area: &Rect) -> Self {
        Self::from_inner(RViewport::Fixed(area.inner))
    }

    /// The fullscreen viewport (snake_case alias of `Viewport.Fullscreen`).
    #[staticmethod]
    pub fn fullscreen() -> Self {
        Self::from_inner(RViewport::Fullscreen)
    }

    /// An inline viewport (snake_case alias of `Viewport.Inline`).
    #[staticmethod]
    pub fn inline(height: u16) -> Self {
        Self::from_inner(RViewport::Inline(height))
    }

    /// A fixed viewport (snake_case alias of `Viewport.Fixed`).
    #[staticmethod]
    pub fn fixed(area: &Rect) -> Self {
        Self::from_inner(RViewport::Fixed(area.inner))
    }

    /// Stable snake_case variant name (`"fullscreen"`, `"inline"` or `"fixed"`).
    #[getter]
    pub fn name(&self) -> &'static str {
        match self.inner {
            RViewport::Fullscreen => "fullscreen",
            RViewport::Inline(_) => "inline",
            RViewport::Fixed(_) => "fixed",
        }
    }

    /// The inline height, or `None` for fullscreen/fixed viewports.
    #[getter]
    pub fn height(&self) -> Option<u16> {
        match self.inner {
            RViewport::Inline(height) => Some(height),
            _ => None,
        }
    }

    /// The fixed area, or `None` for fullscreen/inline viewports.
    #[getter]
    pub fn area(&self) -> Option<Rect> {
        match self.inner {
            RViewport::Fixed(area) => Some(Rect { inner: area }),
            _ => None,
        }
    }

    fn __eq__(&self, other: &Viewport) -> bool {
        self.inner == other.inner
    }

    fn __repr__(&self) -> String {
        format!("Viewport({})", self.inner)
    }
}

// ─── TerminalOptions ─────────────────────────────────────────────────────────

/// Options for `Terminal.with_options`.
///
/// ```python
/// from pytatui import Terminal, TerminalOptions, Viewport
///
/// term = Terminal.with_options(TerminalOptions(Viewport.Inline(5)))
/// ```
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Debug)]
pub struct TerminalOptions {
    pub(crate) inner: RTerminalOptions,
}

#[pymethods]
impl TerminalOptions {
    /// Create options with the given viewport (fullscreen when omitted).
    #[new]
    #[pyo3(signature = (viewport=None))]
    pub fn new(viewport: Option<&Viewport>) -> Self {
        Self {
            inner: RTerminalOptions {
                viewport: viewport
                    .map(|viewport| viewport.inner.clone())
                    .unwrap_or_default(),
            },
        }
    }

    /// The configured viewport.
    #[getter]
    pub fn viewport(&self) -> Viewport {
        Viewport::from_inner(self.inner.viewport.clone())
    }

    /// Return a copy of these options with the viewport replaced.
    pub fn with_viewport(&self, viewport: &Viewport) -> TerminalOptions {
        TerminalOptions {
            inner: RTerminalOptions {
                viewport: viewport.inner.clone(),
            },
        }
    }

    fn __eq__(&self, other: &TerminalOptions) -> bool {
        self.inner == other.inner
    }

    fn __repr__(&self) -> String {
        format!("TerminalOptions(viewport={})", self.inner.viewport)
    }
}

// ─── CompletedFrame ──────────────────────────────────────────────────────────

/// The state of the terminal after the last successful draw.
///
/// Returned by `Terminal.draw` and `Terminal.try_draw` as a detached snapshot.
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Debug)]
pub struct CompletedFrame {
    pub(crate) area: RRect,
    pub(crate) buffer: RBuffer,
    pub(crate) count: usize,
}

impl CompletedFrame {
    fn from_ratatui(frame: RCompletedFrame<'_>) -> Self {
        Self {
            area: frame.area,
            buffer: frame.buffer.clone(),
            count: frame.count,
        }
    }
}

#[pymethods]
impl CompletedFrame {
    /// The area of the completed frame.
    #[getter]
    pub fn area(&self) -> Rect {
        Rect { inner: self.area }
    }

    /// A copy of the buffer that was rendered.
    #[getter]
    pub fn buffer(&self) -> Buffer {
        Buffer {
            inner: self.buffer.clone(),
        }
    }

    /// The frame's sequence number (zero for the first frame).
    #[getter]
    pub fn count(&self) -> usize {
        self.count
    }

    fn __repr__(&self) -> String {
        format!("CompletedFrame(area={:?}, count={})", self.area, self.count)
    }
}

// ─── Frame ───────────────────────────────────────────────────────────────────

/// A single render frame, valid only inside the `draw` callback.
///
/// ```python
/// def ui(frame):
///     frame.render_widget(Paragraph.from_string("Hello!"), frame.area)
/// ```
#[pyclass(module = "pytatui", unsendable)]
pub struct Frame {
    ptr: std::sync::Arc<std::sync::atomic::AtomicPtr<RFrame<'static>>>,
}

impl Frame {
    fn get(&mut self) -> PyResult<&mut RFrame<'static>> {
        let ptr = self.ptr.load(std::sync::atomic::Ordering::Acquire);
        if ptr.is_null() {
            return Err(PyRuntimeError::new_err("Frame is no longer active"));
        }
        Ok(unsafe { &mut *ptr })
    }
}

/// Build the Python-frame wrapper for a borrowed ratatui frame.
// The second cast only widens the lifetime; clippy sees the same pointee type.
#[allow(clippy::unnecessary_cast)]
fn py_frame(frame: &mut RFrame<'_>) -> Frame {
    // The pointer is widened to 'static so it fits the holder type; the holder
    // never outlives the draw/insert callback it was created in.
    Frame {
        ptr: std::sync::Arc::new(std::sync::atomic::AtomicPtr::new(
            frame as *mut RFrame<'_> as *mut RFrame<'static>,
        )),
    }
}

pub(crate) fn call_with_frame(callback: &Bound<'_, PyAny>, frame: &mut RFrame<'_>) -> PyResult<()> {
    let wrapped = py_frame(frame);
    let ptr = wrapped.ptr.clone();
    Python::attach(|py| {
        let result = Py::new(py, wrapped).and_then(|obj| callback.call1((obj,)).map(|_| ()));
        ptr.store(std::ptr::null_mut(), std::sync::atomic::Ordering::Release);
        result
    })
}

fn replace_buffer(target: &mut RBuffer, replacement: &RBuffer) -> PyResult<()> {
    if target.area != replacement.area {
        return Err(PyValueError::new_err(
            "edited buffer must retain its original area",
        ));
    }
    *target = replacement.clone();
    Ok(())
}

fn edit_buffer(
    target: &mut RBuffer,
    py: Python<'_>,
    callback: impl FnOnce(&Py<Buffer>) -> PyResult<()>,
) -> PyResult<()> {
    let buffer = Py::new(
        py,
        Buffer {
            inner: target.clone(),
        },
    )?;
    callback(&buffer)?;
    let updated = buffer.try_borrow(py)?;
    replace_buffer(target, &updated.inner)
}

fn custom_render_method<'py>(
    widget: &Bound<'py, PyAny>,
    stateful: bool,
) -> PyResult<Bound<'py, PyAny>> {
    match widget.getattr("render") {
        Ok(method) => Ok(method),
        Err(err) if err.is_instance_of::<PyAttributeError>(widget.py()) => {
            let kind = if stateful {
                "stateful widget"
            } else {
                "widget"
            };
            Err(render_err_to_py(format!(
                "Unknown {kind} type: {}",
                widget
                    .get_type()
                    .qualname()
                    .map(|s| s.to_string())
                    .unwrap_or_else(|_| "?".to_string())
            )))
        }
        Err(err) => Err(err),
    }
}

#[pymethods]
impl Frame {
    /// The full terminal area available for this frame.
    #[getter]
    pub fn area(&mut self) -> PyResult<Rect> {
        Ok(Rect {
            inner: self.get()?.area(),
        })
    }

    /// The full terminal area available for this frame.
    ///
    /// Upstream deprecated alias of `area`; kept for API parity.
    pub fn size(&mut self) -> PyResult<Rect> {
        Ok(Rect {
            inner: self.get()?.area(),
        })
    }

    /// The frame count: how many frames have been rendered before this one.
    pub fn count(&mut self) -> PyResult<usize> {
        Ok(self.get()?.count())
    }

    /// Return a detached copy of the current buffer.
    ///
    /// Use `set_buffer` to write the copy back, or `edit_buffer` to edit it in
    /// a callback. The buffer's area cannot be changed.
    pub fn buffer_mut(&mut self) -> PyResult<Buffer> {
        Ok(Buffer {
            inner: self.get()?.buffer_mut().clone(),
        })
    }

    /// Replace the current buffer with a copy having the same area.
    pub fn set_buffer(&mut self, buffer: &Buffer) -> PyResult<()> {
        replace_buffer(self.get()?.buffer_mut(), &buffer.inner)
    }

    /// Call `callback(buffer)` on a copy and commit it only on success.
    ///
    /// Saved buffer objects stay detached; changing their area is an error.
    pub fn edit_buffer(&mut self, callback: &Bound<'_, PyAny>) -> PyResult<()> {
        edit_buffer(self.get()?.buffer_mut(), callback.py(), |buffer| {
            callback.call1((buffer.clone_ref(callback.py()),))?;
            Ok(())
        })
    }

    /// Render a built-in widget, text value, or Python `render(area, buffer)` widget.
    ///
    /// Python widgets receive a detached buffer copy. Their changes are applied
    /// only if `render` returns normally and preserves the buffer area.
    pub fn render_widget(&mut self, widget: &Bound<'_, PyAny>, area: &Rect) -> PyResult<()> {
        let frame = self.get()?;
        let a = area.inner;

        macro_rules! try_render {
            ($($T:ty),*) => {{
                $(
                    if let Ok(w) = widget.extract::<PyRef<$T>>() {
                        w.render_raw(frame, a)?;
                        return Ok(());
                    }
                )*
            }};
        }

        try_render!(
            Block,
            Paragraph,
            Gauge,
            LineGauge,
            BarChart,
            Sparkline,
            Clear,
            Tabs,
            Monthly,
            RatatuiMascot,
            List,
            Table,
            Canvas,
            Map,
            Chart,
            Fill,
            RatatuiLogo
        );

        if let Ok(text) = widget.extract::<String>() {
            frame.render_widget(text, a);
            return Ok(());
        }
        if let Ok(span) = widget.extract::<PyRef<'_, Span>>() {
            frame.render_widget(span.to_ratatui(), a);
            return Ok(());
        }
        if let Ok(line) = widget.extract::<PyRef<'_, Line>>() {
            line.render_cell_aware(a, frame.buffer_mut());
            return Ok(());
        }
        if let Ok(text) = widget.extract::<PyRef<'_, Text>>() {
            text.render_cell_aware(a, frame.buffer_mut());
            return Ok(());
        }
        // Shadow's wrapper type lives in a private module; infer it from Block.
        if let Ok(shadow) = widget.extract() {
            let _ = Block::new().shadow(&shadow);
            frame.render_widget(&shadow.inner, a);
            return Ok(());
        }

        let render = custom_render_method(widget, false)?;
        edit_buffer(frame.buffer_mut(), widget.py(), |buffer| {
            render.call1((*area, buffer.clone_ref(widget.py())))?;
            Ok(())
        })
    }

    /// Render any of the supported stateful widgets with its state object.
    ///
    /// Built-in pairs are `List`/`ListState`, `Table`/`TableState`, and
    /// `Scrollbar`/`ScrollbarState`. Python widgets implement
    /// `render(area, buffer, state)`; their buffer copy is committed only on
    /// success. Mutations to the Python state object are not rolled back.
    pub fn render_stateful_widget(
        &mut self,
        widget: &Bound<'_, PyAny>,
        area: &Rect,
        state: &Bound<'_, PyAny>,
    ) -> PyResult<()> {
        let frame = self.get()?;
        let a = area.inner;

        if let Ok(w) = widget.extract::<PyRef<'_, List>>() {
            let mut state = state
                .extract::<PyRefMut<'_, ListState>>()
                .map_err(|_| render_err_to_py("List render_stateful_widget expects a ListState"))?;
            frame.render_stateful_widget(w.to_ratatui(), a, &mut state.inner);
            return Ok(());
        }
        if let Ok(w) = widget.extract::<PyRef<'_, Table>>() {
            let mut state = state.extract::<PyRefMut<'_, TableState>>().map_err(|_| {
                render_err_to_py("Table render_stateful_widget expects a TableState")
            })?;
            frame.render_stateful_widget(w.to_ratatui(), a, &mut state.inner);
            return Ok(());
        }
        if let Ok(w) = widget.extract::<PyRef<'_, Scrollbar>>() {
            let mut state = state
                .extract::<PyRefMut<'_, ScrollbarState>>()
                .map_err(|_| {
                    render_err_to_py("Scrollbar render_stateful_widget expects a ScrollbarState")
                })?;
            frame.render_stateful_widget(w.to_ratatui(), a, &mut state.inner);
            return Ok(());
        }

        let render = custom_render_method(widget, true)?;
        edit_buffer(frame.buffer_mut(), widget.py(), |buffer| {
            render.call1((*area, buffer.clone_ref(widget.py()), state.clone().unbind()))?;
            Ok(())
        })
    }

    /// After this frame, show the cursor at `position`.
    pub fn set_cursor_position(&mut self, position: &Position) -> PyResult<()> {
        self.get()?.set_cursor_position(position.inner);
        Ok(())
    }

    /// After this frame, show the cursor at `(x, y)`.
    ///
    /// Upstream deprecated alias of `set_cursor_position`; kept for parity.
    pub fn set_cursor(&mut self, x: u16, y: u16) -> PyResult<()> {
        self.get()?.set_cursor_position(RPosition { x, y });
        Ok(())
    }

    /// Render a `List` with mutable selection state.
    pub fn render_stateful_list(
        &mut self,
        widget: &List,
        area: &Rect,
        state: &mut ListState,
    ) -> PyResult<()> {
        self.get()?
            .render_stateful_widget(widget.to_ratatui(), area.inner, &mut state.inner);
        Ok(())
    }

    /// Render a `Table` with mutable selection state.
    pub fn render_stateful_table(
        &mut self,
        widget: &Table,
        area: &Rect,
        state: &mut TableState,
    ) -> PyResult<()> {
        self.get()?
            .render_stateful_widget(widget.to_ratatui(), area.inner, &mut state.inner);
        Ok(())
    }

    /// Render a `Scrollbar` with its scroll state.
    pub fn render_stateful_scrollbar(
        &mut self,
        widget: &Scrollbar,
        area: &Rect,
        state: &mut ScrollbarState,
    ) -> PyResult<()> {
        self.get()?
            .render_stateful_widget(widget.to_ratatui(), area.inner, &mut state.inner);
        Ok(())
    }

    /// Render a `TextPrompt` with the given `TextState`.
    pub fn render_text_prompt(
        &mut self,
        prompt: &TextPrompt,
        area: &Rect,
        state: &TextState,
    ) -> PyResult<()> {
        prompt.render_raw(self.get()?, area.inner, state);
        Ok(())
    }

    /// Render a `PasswordPrompt` with the given `TextState`.
    pub fn render_password_prompt(
        &mut self,
        prompt: &PasswordPrompt,
        area: &Rect,
        state: &TextState,
    ) -> PyResult<()> {
        prompt.render_raw(self.get()?, area.inner, state);
        Ok(())
    }

    fn __repr__(&self) -> String {
        "Frame(<active>)".to_string()
    }
}

// ─── Terminal ────────────────────────────────────────────────────────────────

/// A fallible adapter lets `try_draw` propagate Python exceptions for either
/// backend; upstream's in-memory backend itself has an `Infallible` error.
enum DriverBackend {
    Crossterm(CrosstermBackend<Stdout>),
    Test(RTestBackend),
}

macro_rules! backend_call {
    ($backend:expr, $method:ident $(, $arg:expr)*) => {
        match $backend {
            DriverBackend::Crossterm(inner) => inner.$method($($arg),*),
            DriverBackend::Test(inner) => inner.$method($($arg),*).map_err(|never| match never {}),
        }
    };
}

impl Backend for DriverBackend {
    type Error = io::Error;

    fn draw<'a, I>(&mut self, content: I) -> io::Result<()>
    where
        I: Iterator<Item = (u16, u16, &'a RCell)>,
    {
        match self {
            Self::Crossterm(inner) => inner.draw(content),
            Self::Test(inner) => {
                let cells: Vec<_> = content.collect();
                if cells
                    .iter()
                    .any(|(x, y, _)| !inner.buffer().area.contains(RPosition { x: *x, y: *y }))
                {
                    return Err(io::Error::other("draw lies outside the test backend"));
                }
                inner
                    .draw(cells.into_iter())
                    .map_err(|never| match never {})
            }
        }
    }

    fn append_lines(&mut self, n: u16) -> io::Result<()> {
        if let Self::Test(inner) = &*self
            && (inner.buffer().area.width == 0 || inner.buffer().area.height == 0)
        {
            return Err(io::Error::other("test backend must have a non-empty size"));
        }
        backend_call!(self, append_lines, n)
    }

    fn hide_cursor(&mut self) -> io::Result<()> {
        backend_call!(self, hide_cursor)
    }

    fn show_cursor(&mut self) -> io::Result<()> {
        backend_call!(self, show_cursor)
    }

    fn get_cursor_position(&mut self) -> io::Result<RPosition> {
        backend_call!(self, get_cursor_position)
    }

    fn set_cursor_position<P: Into<RPosition>>(&mut self, position: P) -> io::Result<()> {
        let position = position.into();
        backend_call!(self, set_cursor_position, position)
    }

    fn clear(&mut self) -> io::Result<()> {
        backend_call!(self, clear)
    }

    fn clear_region(&mut self, clear_type: RClearType) -> io::Result<()> {
        if let Self::Test(inner) = &*self
            && clear_type != RClearType::All
            && !inner.buffer().area.contains(inner.cursor_position())
        {
            return Err(io::Error::other("cursor is outside the test backend"));
        }
        backend_call!(self, clear_region, clear_type)
    }

    fn size(&self) -> io::Result<RSize> {
        backend_call!(self, size)
    }

    fn window_size(&mut self) -> io::Result<RWindowSize> {
        backend_call!(self, window_size)
    }

    fn flush(&mut self) -> io::Result<()> {
        backend_call!(self, flush)
    }
}

type RatTerminal = RTerminal<DriverBackend>;

/// The terminal driver.
///
/// Enters the alternate screen and owns the whole terminal by default; pass
/// `inline_height` to draw in a block of that many lines inside the normal
/// buffer instead, leaving scrollback in place.
///
/// `Terminal` must only be used from the thread that created it — async
/// applications should use `AsyncTerminal` (see `pytatui.app`) instead.
///
/// Raw mode already reported as enabled by Crossterm is left enabled on
/// restore. On Unix, Crossterm's query only tracks its own raw-mode calls.
/// This snapshot does not coordinate overlapping or out-of-order terminal
/// contexts, or direct calls to `disable_raw_mode` or module-level `restore`.
///
/// ```python
/// with Terminal() as term:
///     while True:
///         term.draw(ui)
///         ev = term.poll_event(timeout_ms=100)
///         if ev and ev.code == "q":
///             break
/// ```
#[pyclass(module = "pytatui", unsendable)]
pub struct Terminal {
    inner: Option<RatTerminal>,
    entered: bool,
    headless: bool,
    viewport: RViewport,
    use_alt_screen: bool,
    alt_screen: bool,
    owns_raw_mode: bool,
    clear_pending: bool,
    cursor_pending: bool,
}

impl Terminal {
    /// Build a terminal that has not entered raw mode yet.
    fn configured(viewport: RViewport, use_alt_screen: bool) -> Self {
        Self {
            inner: None,
            entered: false,
            headless: false,
            viewport,
            use_alt_screen,
            alt_screen: false,
            owns_raw_mode: false,
            clear_pending: false,
            cursor_pending: false,
        }
    }

    /// Enter raw mode, optionally the alternate screen, and create the driver.
    fn start(&mut self) -> PyResult<()> {
        if !is_raw_mode_enabled().map_err(io_err_to_py)? {
            enable_raw_mode().map_err(io_err_to_py)?;
            self.owns_raw_mode = true;
        }
        let backend = DriverBackend::Crossterm(CrosstermBackend::new(io::stdout()));
        if self.use_alt_screen {
            // A failed write can still have entered the alternate screen.
            self.alt_screen = true;
            if let Err(err) = execute!(io::stdout(), EnterAlternateScreen) {
                return Err(self.start_error(err));
            }
        }
        let options = RTerminalOptions {
            viewport: self.viewport.clone(),
        };
        let terminal = match RTerminal::with_options(backend, options) {
            Ok(terminal) => terminal,
            Err(err) => return Err(self.start_error(err)),
        };
        self.inner = Some(terminal);
        self.clear_pending = !self.use_alt_screen;
        self.cursor_pending = true;
        self.entered = true;
        Ok(())
    }

    fn start_error(&mut self, err: io::Error) -> PyErr {
        match self.restore() {
            Ok(()) => io_err_to_py(err),
            Err(cleanup) => io_err_to_py(io::Error::other(format!(
                "{err}; terminal setup rollback failed: {cleanup}"
            ))),
        }
    }

    fn get(&mut self) -> PyResult<&mut RatTerminal> {
        if !self.entered {
            return Err(PyRuntimeError::new_err(
                "Terminal not initialised — use `with Terminal() as t:`",
            ));
        }
        self.inner.as_mut().ok_or_else(|| {
            PyRuntimeError::new_err("Terminal not initialised — use `with Terminal() as t:`")
        })
    }
}

#[pymethods]
impl Terminal {
    /// Create a terminal driver.
    ///
    /// `inline_height=None` (the default) uses the alternate screen and the
    /// fullscreen viewport; an integer draws an inline viewport of that many
    /// lines in the normal buffer instead.
    #[new]
    #[pyo3(signature = (inline_height=None))]
    pub fn new(inline_height: Option<u16>) -> Self {
        match inline_height {
            Some(height) => Self::configured(RViewport::Inline(height), false),
            None => Self::configured(RViewport::Fullscreen, true),
        }
    }

    /// Create a terminal driver with explicit `TerminalOptions`.
    ///
    /// The fullscreen viewport enters the alternate screen (like `Terminal()`);
    /// inline and fixed viewports draw in the normal buffer.
    #[staticmethod]
    pub fn with_options(options: &TerminalOptions) -> Self {
        let viewport = options.inner.viewport.clone();
        let use_alt_screen = matches!(&viewport, RViewport::Fullscreen);
        Self::configured(viewport, use_alt_screen)
    }

    /// Create an immediately active terminal owning a copy of a `TestBackend`.
    ///
    /// The terminal keeps its buffers and frame count across draws. Use
    /// `backend()` to inspect a snapshot, and `edit_backend` to mutate it.
    /// No raw mode, alternate screen, or real terminal is used.
    #[staticmethod]
    #[pyo3(signature = (backend, options=None))]
    pub fn with_backend(
        backend: &TestBackend,
        options: Option<&TerminalOptions>,
    ) -> PyResult<Self> {
        let area = backend.inner.buffer().area;
        if area.width == 0 || area.height == 0 {
            return Err(PyValueError::new_err(
                "test backend must have a non-empty size",
            ));
        }
        let viewport = options
            .map(|options| options.inner.viewport.clone())
            .unwrap_or_default();
        if let RViewport::Fixed(fixed) = &viewport
            && (fixed.right() > area.right() || fixed.bottom() > area.bottom())
        {
            return Err(PyValueError::new_err(
                "fixed viewport lies outside the test backend",
            ));
        }
        let inner = RTerminal::with_options(
            DriverBackend::Test(backend.inner.clone()),
            RTerminalOptions {
                viewport: viewport.clone(),
            },
        )
        .map_err(io_err_to_py)?;
        Ok(Self {
            inner: Some(inner),
            entered: true,
            headless: true,
            viewport,
            use_alt_screen: false,
            alt_screen: false,
            owns_raw_mode: false,
            clear_pending: false,
            cursor_pending: false,
        })
    }

    pub fn __enter__(mut slf: PyRefMut<'_, Self>) -> PyResult<PyRefMut<'_, Self>> {
        if !slf.entered {
            if slf.headless {
                return Err(PyRuntimeError::new_err("headless Terminal is closed"));
            }
            if slf.inner.is_some() || slf.owns_raw_mode || slf.alt_screen {
                slf.restore()?;
            }
            slf.start()?;
        }
        Ok(slf)
    }

    pub fn __exit__(
        &mut self,
        _exc_type: &Bound<'_, PyAny>,
        _exc_val: &Bound<'_, PyAny>,
        _exc_tb: &Bound<'_, PyAny>,
    ) -> PyResult<bool> {
        if let Err(err) = self.restore() {
            if _exc_val.is_none() {
                return Err(err);
            }
            report_cleanup_error(&err);
        }
        Ok(false)
    }

    /// Restore the terminal, disabling raw mode only if this driver enabled it.
    ///
    /// All cleanup steps are attempted. Failed steps can be retried by calling
    /// `restore` again on the same terminal.
    pub fn restore(&mut self) -> PyResult<()> {
        if self.headless {
            self.inner = None;
            self.entered = false;
            return Ok(());
        }
        self.entered = false;
        let mut errors = Vec::new();
        if let Some(term) = self.inner.as_mut() {
            if self.clear_pending {
                match term.clear() {
                    Ok(()) => self.clear_pending = false,
                    Err(err) => errors.push(format!("clear viewport: {err}")),
                }
            }
            if self.cursor_pending {
                match term.show_cursor() {
                    Ok(()) => self.cursor_pending = false,
                    Err(err) => errors.push(format!("show cursor: {err}")),
                }
            }
        }
        if self.alt_screen {
            match execute!(io::stdout(), LeaveAlternateScreen) {
                Ok(()) => self.alt_screen = false,
                Err(err) => errors.push(format!("leave alternate screen: {err}")),
            }
        }
        if self.owns_raw_mode {
            match disable_raw_mode() {
                Ok(()) => self.owns_raw_mode = false,
                Err(err) => errors.push(format!("disable raw mode: {err}")),
            }
        }
        if errors.is_empty() {
            self.inner = None;
            Ok(())
        } else {
            Err(io_err_to_py(io::Error::other(errors.join("; "))))
        }
    }

    /// Render one frame with a callback that may raise.
    ///
    /// The callback receives a `Frame`. Like upstream `Terminal::draw`, the
    /// render pass is applied when the callback succeeds. On a callback
    /// exception, its buffer edits are discarded and the exception propagates.
    /// Autoresizing, if needed, occurs before the callback.
    pub fn try_draw(&mut self, draw_fn: &Bound<'_, PyAny>) -> PyResult<CompletedFrame> {
        let term = self.get()?;
        term.autoresize().map_err(io_err_to_py)?;
        let before = term.current_buffer_mut().clone();
        let mut py_err: Option<PyErr> = None;

        let completed = term
            .try_draw(|frame| -> io::Result<()> {
                match call_with_frame(draw_fn, frame) {
                    Ok(()) => Ok(()),
                    Err(err) => {
                        py_err = Some(err);
                        Err(io::Error::other("python draw callback raised"))
                    }
                }
            })
            .map(CompletedFrame::from_ratatui);

        if let Some(err) = py_err {
            *term.current_buffer_mut() = before;
            return Err(err);
        }
        completed.map_err(io_err_to_py)
    }

    /// Render one frame with a callback.
    ///
    /// The callback receives a `Frame` and must render the whole UI. Any
    /// exception it raises is propagated after the frame is flushed.
    pub fn draw(&mut self, draw_fn: &Bound<'_, PyAny>) -> PyResult<CompletedFrame> {
        let term = self.get()?;
        let mut err = None;

        let completed = term
            .draw(|frame| {
                if let Err(e) = call_with_frame(draw_fn, frame) {
                    err = Some(e);
                }
            })
            .map(CompletedFrame::from_ratatui)
            .map_err(io_err_to_py)?;

        if let Some(e) = err {
            Err(e)
        } else {
            Ok(completed)
        }
    }

    /// Insert `height` lines above an inline viewport.
    ///
    /// The callback receives a `Buffer` covering the inserted lines; mutate it
    /// in place. For fullscreen and fixed viewports this is a no-op (matching
    /// upstream `Terminal::insert_before`).
    pub fn insert_before(&mut self, height: u16, draw_fn: &Bound<'_, PyAny>) -> PyResult<()> {
        if !matches!(&self.viewport, RViewport::Inline(_)) {
            self.get()?;
            return Ok(());
        }
        let term = self.get()?;
        let width = term.get_frame().area().width;
        let mut prepared = RBuffer::empty(RRect::new(0, 0, width, height));
        edit_buffer(&mut prepared, draw_fn.py(), |buffer| {
            draw_fn.call1((buffer.clone_ref(draw_fn.py()),))?;
            Ok(())
        })?;
        term.insert_before(height, |buffer| *buffer = prepared)
            .map_err(io_err_to_py)
    }

    /// Poll for a single key-press event.
    ///
    /// Waits up to `timeout_ms` milliseconds (0 polls without blocking) and
    /// returns the `KeyEvent`, or `None` when the timeout expires. Key release
    /// and repeat events are skipped, keeping the legacy semantics intact.
    #[pyo3(signature = (timeout_ms=0))]
    pub fn poll_event(&self, py: Python<'_>, timeout_ms: u64) -> PyResult<Option<PyKeyEvent>> {
        if self.headless {
            return Err(PyRuntimeError::new_err(
                "headless terminals do not read terminal events",
            ));
        }
        let timeout = Duration::from_millis(timeout_ms);
        let next = py
            .detach(|| -> io::Result<Option<Event>> {
                if event::poll(timeout)? {
                    Ok(Some(event::read()?))
                } else {
                    Ok(None)
                }
            })
            .map_err(io_err_to_py)?;
        if let Some(Event::Key(key)) = next
            && key.kind == CtKeyEventKind::Press
        {
            return Ok(Some(PyKeyEvent::from_crossterm(key)));
        }
        Ok(None)
    }

    /// Poll for terminal events.
    ///
    /// Waits up to `timeout_ms` milliseconds for the first event, then also
    /// drains every event that is already pending. Returns a list of `Event`
    /// objects (empty when the timeout expires).
    #[pyo3(signature = (timeout_ms=0))]
    pub fn poll_events(&self, py: Python<'_>, timeout_ms: u64) -> PyResult<Vec<PyEvent>> {
        if self.headless {
            return Err(PyRuntimeError::new_err(
                "headless terminals do not read terminal events",
            ));
        }
        let events = py
            .detach(|| -> io::Result<Vec<Event>> {
                let mut events = Vec::new();
                if event::poll(Duration::from_millis(timeout_ms))? {
                    events.push(event::read()?);
                    while event::poll(Duration::ZERO)? {
                        events.push(event::read()?);
                    }
                }
                Ok(events)
            })
            .map_err(io_err_to_py)?;
        Ok(events.into_iter().map(PyEvent::from_crossterm).collect())
    }

    /// Block until the next terminal event arrives and return it.
    pub fn read_event(&self, py: Python<'_>) -> PyResult<PyEvent> {
        if self.headless {
            return Err(PyRuntimeError::new_err(
                "headless terminals do not read terminal events",
            ));
        }
        Ok(PyEvent::from_crossterm(
            py.detach(event::read).map_err(io_err_to_py)?,
        ))
    }

    /// Return a detached snapshot of this terminal's `TestBackend`.
    ///
    /// Only terminals created with `with_backend` have a test backend.
    pub fn backend(&mut self) -> PyResult<TestBackend> {
        match self.get()?.backend() {
            DriverBackend::Test(inner) => Ok(TestBackend {
                inner: inner.clone(),
            }),
            DriverBackend::Crossterm(_) => Err(PyRuntimeError::new_err(
                "backend snapshots are only available for a test backend",
            )),
        }
    }

    /// Call `callback(backend)` on a test-backend copy, committing on success.
    ///
    /// This permits, for example, resizing the backend before `autoresize`.
    /// Direct screen changes can desynchronize ratatui; call `clear` when
    /// appropriate. A saved callback argument remains detached.
    pub fn edit_backend(&mut self, callback: &Bound<'_, PyAny>) -> PyResult<()> {
        let term = self.get()?;
        let inner = match term.backend_mut() {
            DriverBackend::Test(inner) => inner,
            DriverBackend::Crossterm(_) => {
                return Err(PyRuntimeError::new_err(
                    "backend editing is only available for a test backend",
                ));
            }
        };
        let py = callback.py();
        let copy = Py::new(
            py,
            TestBackend {
                inner: inner.clone(),
            },
        )?;
        callback.call1((copy.clone_ref(py),))?;
        let updated = copy.try_borrow(py)?;
        let area = updated.inner.buffer().area;
        if area.width == 0 || area.height == 0 {
            return Err(PyValueError::new_err(
                "test backend must have a non-empty size",
            ));
        }
        *inner = updated.inner.clone();
        Ok(())
    }

    /// Render into a short-lived manual frame without presenting it.
    ///
    /// The callback's changes are discarded on error. Cursor requests on this
    /// frame are not applied; use `apply_buffer_with_cursor` when presenting.
    pub fn get_frame(&mut self, callback: &Bound<'_, PyAny>) -> PyResult<()> {
        let term = self.get()?;
        let before = term.current_buffer_mut().clone();
        let result = call_with_frame(callback, &mut term.get_frame());
        if result.is_err() {
            *term.current_buffer_mut() = before;
        }
        result
    }

    /// Return a detached copy of the buffer used for the next render pass.
    pub fn current_buffer_mut(&mut self) -> PyResult<Buffer> {
        Ok(Buffer {
            inner: self.get()?.current_buffer_mut().clone(),
        })
    }

    /// Replace the current buffer with a copy of the same area.
    pub fn set_current_buffer(&mut self, buffer: &Buffer) -> PyResult<()> {
        replace_buffer(self.get()?.current_buffer_mut(), &buffer.inner)
    }

    /// Edit a detached current-buffer copy, committing only on success.
    pub fn edit_current_buffer(&mut self, callback: &Bound<'_, PyAny>) -> PyResult<()> {
        edit_buffer(self.get()?.current_buffer_mut(), callback.py(), |buffer| {
            callback.call1((buffer.clone_ref(callback.py()),))?;
            Ok(())
        })
    }

    /// Send the current buffer diff to the backend without swapping buffers.
    pub fn flush(&mut self) -> PyResult<()> {
        self.get()?.flush().map_err(io_err_to_py)
    }

    /// Clear the inactive buffer and make it the next current buffer.
    pub fn swap_buffers(&mut self) -> PyResult<()> {
        self.get()?.swap_buffers();
        Ok(())
    }

    /// Flush the backend's buffered output (distinct from `Terminal.flush`).
    pub fn flush_backend(&mut self) -> PyResult<()> {
        self.get()?.backend_mut().flush().map_err(io_err_to_py)
    }

    /// Present the current buffer, hiding the cursor and returning a snapshot.
    pub fn apply_buffer(&mut self) -> PyResult<CompletedFrame> {
        self.get()?
            .apply_buffer()
            .map(CompletedFrame::from_ratatui)
            .map_err(io_err_to_py)
    }

    /// Present the current buffer, optionally showing the cursor at `position`.
    #[pyo3(signature = (position=None))]
    pub fn apply_buffer_with_cursor(
        &mut self,
        position: Option<&Position>,
    ) -> PyResult<CompletedFrame> {
        self.get()?
            .apply_buffer_with_cursor(position.map(|position| position.inner))
            .map(CompletedFrame::from_ratatui)
            .map_err(io_err_to_py)
    }

    /// Recompute fullscreen or inline viewport dimensions if the backend changed.
    pub fn autoresize(&mut self) -> PyResult<()> {
        self.get()?.autoresize().map_err(io_err_to_py)
    }

    /// The current terminal area.
    pub fn area(&mut self) -> PyResult<Rect> {
        Ok(Rect {
            inner: self.get()?.size().map_err(io_err_to_py)?.into(),
        })
    }

    /// The size of the underlying terminal (columns/rows).
    pub fn size(&mut self) -> PyResult<Size> {
        let size = self.get()?.size().map_err(io_err_to_py)?;
        Ok(Size { inner: size })
    }

    /// The backend window size in cells and pixels.
    pub fn window_size(&mut self) -> PyResult<WindowSize> {
        Ok(WindowSize::from_inner(
            self.get()?
                .backend_mut()
                .window_size()
                .map_err(io_err_to_py)?,
        ))
    }

    /// Resize ratatui's viewport to `area`.
    ///
    /// Mainly useful for fixed viewports, which are not resized automatically.
    pub fn resize(&mut self, area: &Rect) -> PyResult<()> {
        self.get()?.resize(area.inner).map_err(io_err_to_py)
    }

    /// Query the current cursor position from the backend.
    pub fn get_cursor_position(&mut self) -> PyResult<Position> {
        Ok(Position {
            inner: self.get()?.get_cursor_position().map_err(io_err_to_py)?,
        })
    }

    /// Deprecated tuple-returning alias of `get_cursor_position`.
    pub fn get_cursor(&mut self) -> PyResult<(u16, u16)> {
        let position = self.get()?.get_cursor_position().map_err(io_err_to_py)?;
        Ok((position.x, position.y))
    }

    /// Move the cursor to `position` without changing its visibility.
    pub fn set_cursor_position(&mut self, position: &Position) -> PyResult<()> {
        self.get()?
            .set_cursor_position(position.inner)
            .map_err(io_err_to_py)
    }

    /// Deprecated `(x, y)` alias of `set_cursor_position`.
    pub fn set_cursor(&mut self, x: u16, y: u16) -> PyResult<()> {
        self.get()?
            .set_cursor_position(RPosition { x, y })
            .map_err(io_err_to_py)
    }

    pub fn clear(&mut self) -> PyResult<()> {
        self.get()?.clear().map_err(io_err_to_py)
    }

    pub fn hide_cursor(&mut self) -> PyResult<()> {
        self.get()?.hide_cursor().map_err(io_err_to_py)
    }

    pub fn show_cursor(&mut self) -> PyResult<()> {
        self.get()?.show_cursor().map_err(io_err_to_py)
    }

    fn __repr__(&self) -> String {
        format!("Terminal(active={})", self.entered)
    }
}

// ─── Bootstrap helpers ───────────────────────────────────────────────────────

fn report_cleanup_error(error: &PyErr) {
    use std::io::Write;

    // Reporting must not replace an application exception if stderr is broken.
    let _ = writeln!(io::stderr(), "pytatui: terminal cleanup failed: {error}");
}

/// Build and start a terminal for the module-level helpers.
fn started_terminal(viewport: RViewport, use_alt_screen: bool) -> PyResult<Terminal> {
    let mut terminal = Terminal::configured(viewport, use_alt_screen);
    terminal.start()?;
    Ok(terminal)
}

/// Initialize a terminal with raw mode and the alternate screen.
///
/// Equivalent to upstream `ratatui::init`: returns an active `Terminal` using
/// the fullscreen viewport. Call `restore()` (or use the terminal as a context
/// manager) when done.
///
/// Raises `BackendError` if the terminal cannot be initialized.
#[pyfunction]
pub fn init() -> PyResult<Terminal> {
    started_terminal(RViewport::Fullscreen, true)
}

/// Initialize a terminal with explicit `TerminalOptions`.
///
/// Enables raw mode but, like upstream `ratatui::init_with_options`, does not
/// enter the alternate screen.
#[pyfunction]
pub fn init_with_options(options: &TerminalOptions) -> PyResult<Terminal> {
    started_terminal(options.inner.viewport.clone(), false)
}

/// Error-checked variant of `init` (upstream `ratatui::try_init`).
///
/// Both variants raise `BackendError` in Python; this one exists for 1:1 ports
/// of ratatui examples.
#[pyfunction]
pub fn try_init() -> PyResult<Terminal> {
    init()
}

/// Error-checked variant of `init_with_options` (upstream
/// `ratatui::try_init_with_options`).
#[pyfunction]
pub fn try_init_with_options(options: &TerminalOptions) -> PyResult<Terminal> {
    init_with_options(options)
}

fn restore_terminal(owns_raw_mode: bool) -> io::Result<()> {
    let mut errors = Vec::new();
    if let Err(err) = execute!(io::stdout(), LeaveAlternateScreen) {
        errors.push(format!("leave alternate screen: {err}"));
    }
    if owns_raw_mode && let Err(err) = disable_raw_mode() {
        errors.push(format!("disable raw mode: {err}"));
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(io::Error::other(errors.join("; ")))
    }
}

/// Restore the terminal to its original state.
///
/// Disables raw mode and leaves the alternate screen. Failures are reported to
/// stderr and ignored, matching upstream `ratatui::restore`; use `try_restore`
/// to handle them.
#[pyfunction]
pub fn restore() {
    use std::io::Write;

    if let Err(err) = restore_terminal(true) {
        let _ = writeln!(io::stderr(), "Failed to restore terminal: {err}");
    }
}

/// Restore the terminal to its original state, raising on failure.
///
/// Upstream `ratatui::try_restore`.
#[pyfunction]
pub fn try_restore() -> PyResult<()> {
    restore_terminal(true).map_err(io_err_to_py)
}

/// Initialize a terminal, run `app(terminal)`, then restore the terminal.
///
/// Returns whatever `app` returns. The terminal is restored even when `app`
/// raises. A cleanup failure is raised after a successful app or reported to
/// stderr without replacing an app exception.
///
/// ```python
/// def app(term):
///     while True:
///         term.draw(ui)
///         if term.poll_event(100):
///             break
///
/// pytatui.run(app)
/// ```
#[pyfunction]
pub fn run(py: Python<'_>, app: &Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    let terminal = init()?;
    let owns_raw_mode = terminal.owns_raw_mode;
    let py_terminal = match Py::new(py, terminal) {
        Ok(terminal) => terminal,
        Err(err) => {
            if let Err(cleanup) = restore_terminal(owns_raw_mode) {
                report_cleanup_error(&io_err_to_py(cleanup));
            }
            return Err(err);
        }
    };
    let result = app.call1((py_terminal.clone_ref(py),));

    // Restore on the same object (so `Terminal.__repr__` and any user-held
    // reference stay consistent); fall back to the owned modes when the
    // object is borrowed elsewhere.
    let cleanup = match py_terminal.try_borrow_mut(py) {
        Ok(mut terminal) => terminal.restore(),
        Err(_) => restore_terminal(owns_raw_mode).map_err(io_err_to_py),
    };

    match (result, cleanup) {
        (Ok(value), Ok(())) => Ok(value.unbind()),
        (Ok(_), Err(err)) | (Err(err), Ok(())) => Err(err),
        (Err(err), Err(cleanup)) => {
            report_cleanup_error(&cleanup);
            Err(err)
        }
    }
}

pub fn register_terminal(py: Python<'_>, m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<Terminal>()?;
    m.add_class::<Frame>()?;
    m.add_class::<PyKeyEvent>()?;
    m.add_class::<Viewport>()?;
    m.add_class::<TerminalOptions>()?;
    m.add_class::<CompletedFrame>()?;
    // `DefaultTerminal` is upstream's type alias for
    // `Terminal<CrosstermBackend<Stdout>>`; expose it as an alias of the
    // Python `Terminal` class so ported examples can refer to the name.
    m.add("DefaultTerminal", py.get_type::<Terminal>())?;
    m.add_function(wrap_pyfunction!(init, m)?)?;
    m.add_function(wrap_pyfunction!(init_with_options, m)?)?;
    m.add_function(wrap_pyfunction!(try_init, m)?)?;
    m.add_function(wrap_pyfunction!(try_init_with_options, m)?)?;
    m.add_function(wrap_pyfunction!(restore, m)?)?;
    m.add_function(wrap_pyfunction!(try_restore, m)?)?;
    m.add_function(wrap_pyfunction!(run, m)?)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_codes_have_stable_names() {
        let cases = [
            (CtKeyCode::Char('a'), "a"),
            (CtKeyCode::Char('Z'), "Z"),
            (CtKeyCode::Char('5'), "5"),
            (CtKeyCode::Enter, "Enter"),
            (CtKeyCode::Esc, "Esc"),
            (CtKeyCode::Backspace, "Backspace"),
            (CtKeyCode::Delete, "Delete"),
            (CtKeyCode::Tab, "Tab"),
            (CtKeyCode::BackTab, "BackTab"),
            (CtKeyCode::Up, "Up"),
            (CtKeyCode::Down, "Down"),
            (CtKeyCode::Left, "Left"),
            (CtKeyCode::Right, "Right"),
            (CtKeyCode::Home, "Home"),
            (CtKeyCode::End, "End"),
            (CtKeyCode::PageUp, "PageUp"),
            (CtKeyCode::PageDown, "PageDown"),
            (CtKeyCode::Insert, "Insert"),
            (CtKeyCode::F(1), "F1"),
            (CtKeyCode::F(12), "F12"),
            (CtKeyCode::Null, "Null"),
        ];
        for (code, expected) in cases {
            assert_eq!(key_code_str(&code), expected);
        }
    }

    #[test]
    fn key_events_expose_kind_and_state() {
        let press = PyKeyEvent::from_crossterm(CtKeyEvent::new(
            CtKeyCode::Char('q'),
            KeyModifiers::CONTROL,
        ));
        assert_eq!(press.code, "q");
        assert!(press.ctrl);
        assert!(!press.alt);
        assert_eq!(press.kind, "press");
        assert!(press.is_press());
        assert!(!press.is_release());
        assert!(!press.is_repeat());
        assert!(press.state.is_empty());

        let release = PyKeyEvent::from_crossterm(CtKeyEvent::new_with_kind_and_state(
            CtKeyCode::Enter,
            KeyModifiers::SHIFT,
            CtKeyEventKind::Release,
            CtKeyEventState::KEYPAD,
        ));
        assert_eq!(release.code, "Enter");
        assert_eq!(release.kind, "release");
        assert!(release.is_release());
        assert!(release.state.contains(CtKeyEventState::KEYPAD));
    }

    #[test]
    fn viewport_variants_round_trip() {
        assert_eq!(Viewport::Fullscreen().name(), "fullscreen");
        let inline = Viewport::Inline(5);
        assert_eq!(inline.name(), "inline");
        assert_eq!(inline.height(), Some(5));
        assert!(inline.area().is_none());
        let fixed = Viewport::Fixed(&Rect::new(1, 2, 3, 4));
        assert_eq!(fixed.name(), "fixed");
        assert_eq!(fixed.area().map(|r| r.inner), Some(RRect::new(1, 2, 3, 4)));

        let options = TerminalOptions::new(Some(&inline));
        assert_eq!(options.inner.viewport, RViewport::Inline(5));
        assert_eq!(
            TerminalOptions::new(None).inner.viewport,
            RViewport::Fullscreen
        );
    }
}
