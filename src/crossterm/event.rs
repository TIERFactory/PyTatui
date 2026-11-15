//! crossterm event model bindings (Event, KeyCode, MouseEvent, …).
//!
//! Mirrors `crossterm::event` for Python: the `Event` enum (registered from
//! [`PyEvent`]), the keyboard and mouse primitives, the input-mode command
//! classes and the blocking [`read`] / polling [`poll`] helpers.
//!
//! `KeyEvent` itself stays owned by `src/terminal.rs`; this module reuses that
//! Python class for [`PyEvent`]'s key accessors so the two representations
//! never diverge.

// PyO3's `from_py_object` opt-in generates a `clone()` for `#[pyclass]` wrappers;
// clippy 1.99+ flags that generated clone for wrappers that also derive `Copy`.
#![allow(clippy::clone_on_copy)]

use std::io;
use std::time::Duration;

use crossterm::Command;
use crossterm::event::{
    DisableBracketedPaste as CtDisableBracketedPaste, DisableFocusChange as CtDisableFocusChange,
    DisableMouseCapture as CtDisableMouseCapture, EnableBracketedPaste as CtEnableBracketedPaste,
    EnableFocusChange as CtEnableFocusChange, EnableMouseCapture as CtEnableMouseCapture,
    Event as CtEvent, KeyCode as CtKeyCode, KeyEvent as CtKeyEvent, KeyEventKind as CtKeyEventKind,
    KeyEventState as CtKeyEventState, KeyModifiers as CtKeyModifiers,
    KeyboardEnhancementFlags as CtKeyboardEnhancementFlags, MediaKeyCode as CtMediaKeyCode,
    ModifierKeyCode as CtModifierKeyCode, MouseButton as CtMouseButton, MouseEvent as CtMouseEvent,
    MouseEventKind as CtMouseEventKind,
    PopKeyboardEnhancementFlags as CtPopKeyboardEnhancementFlags,
    PushKeyboardEnhancementFlags as CtPushKeyboardEnhancementFlags, poll as ct_poll,
    read as ct_read,
};
use pyo3::exceptions::PyRuntimeError;
use pyo3::prelude::*;

use crate::errors::io_err_to_py;
use crate::terminal::PyKeyEvent;

// ─── Key modifiers ────────────────────────────────────────────────────────────

/// Bitflags describing which modifier keys are held.
///
/// ```python
/// mods = KeyModifiers.control() | KeyModifiers.shift()
/// mods.contains(KeyModifiers.control())  # True
/// ```
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeyModifiers {
    pub(crate) inner: CtKeyModifiers,
}

impl Default for KeyModifiers {
    fn default() -> Self {
        Self {
            inner: CtKeyModifiers::NONE,
        }
    }
}

#[pymethods]
impl KeyModifiers {
    /// No modifier keys held.
    #[new]
    pub fn new() -> Self {
        Self::default()
    }

    /// No modifier keys held.
    #[staticmethod]
    pub fn none() -> Self {
        Self::default()
    }

    /// Create flags from raw bits, returning `None` for unknown bits.
    #[staticmethod]
    pub fn from_bits(bits: u8) -> Option<Self> {
        CtKeyModifiers::from_bits(bits).map(|inner| Self { inner })
    }

    /// Create flags while preserving unknown bits.
    #[staticmethod]
    pub fn from_bits_retain(bits: u8) -> Self {
        Self {
            inner: CtKeyModifiers::from_bits_retain(bits),
        }
    }

    /// Create flags while discarding unknown bits.
    #[staticmethod]
    pub fn from_bits_truncate(bits: u8) -> Self {
        Self {
            inner: CtKeyModifiers::from_bits_truncate(bits),
        }
    }

    /// Shift held.
    #[staticmethod]
    pub fn shift() -> Self {
        Self {
            inner: CtKeyModifiers::SHIFT,
        }
    }

    /// Control (Ctrl) held.
    #[staticmethod]
    pub fn control() -> Self {
        Self {
            inner: CtKeyModifiers::CONTROL,
        }
    }

    /// Alt (Option on macOS) held.
    #[staticmethod]
    pub fn alt() -> Self {
        Self {
            inner: CtKeyModifiers::ALT,
        }
    }

    /// Super (Command on macOS, Windows key on Windows) held.
    #[staticmethod]
    #[pyo3(name = "super")]
    pub fn super_key() -> Self {
        Self {
            inner: CtKeyModifiers::SUPER,
        }
    }

    /// Hyper held (kitty keyboard protocol only).
    #[staticmethod]
    pub fn hyper() -> Self {
        Self {
            inner: CtKeyModifiers::HYPER,
        }
    }

    /// Meta held (kitty keyboard protocol only).
    #[staticmethod]
    pub fn meta() -> Self {
        Self {
            inner: CtKeyModifiers::META,
        }
    }

    /// Test whether every flag set in `other` is also set in `self`.
    pub fn contains(&self, other: &KeyModifiers) -> bool {
        self.inner.contains(other.inner)
    }

    /// Test whether any flag set in `other` is also set in `self`.
    pub fn intersects(&self, other: &KeyModifiers) -> bool {
        self.inner.intersects(other.inner)
    }

    /// `True` when no modifier key is held.
    pub fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }

    /// Raw bit representation (`SHIFT = 1`, `CONTROL = 2`, `ALT = 4`, …).
    pub fn bits(&self) -> u8 {
        self.inner.bits()
    }

    /// Union of two modifier sets.
    pub fn __or__(&self, other: &KeyModifiers) -> KeyModifiers {
        KeyModifiers {
            inner: self.inner | other.inner,
        }
    }

    /// Intersection of two modifier sets.
    pub fn __and__(&self, other: &KeyModifiers) -> KeyModifiers {
        KeyModifiers {
            inner: self.inner & other.inner,
        }
    }

    /// Symmetric difference of two modifier sets.
    pub fn __xor__(&self, other: &KeyModifiers) -> KeyModifiers {
        KeyModifiers {
            inner: self.inner ^ other.inner,
        }
    }

    pub fn __invert__(&self) -> KeyModifiers {
        KeyModifiers { inner: !self.inner }
    }

    pub fn __sub__(&self, other: &KeyModifiers) -> KeyModifiers {
        KeyModifiers {
            inner: self.inner - other.inner,
        }
    }

    fn __eq__(&self, other: &KeyModifiers) -> bool {
        self.inner == other.inner
    }

    fn __repr__(&self) -> String {
        if self.inner.is_empty() {
            "KeyModifiers(NONE)".to_string()
        } else {
            format!("{:?}", self.inner)
        }
    }
}

// ─── Key event state ──────────────────────────────────────────────────────────

/// Extra state carried by a key event.
///
/// Only populated when the terminal supports the kitty keyboard protocol
/// (see `PushKeyboardEnhancementFlags`).
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeyEventState {
    pub(crate) inner: CtKeyEventState,
}

impl Default for KeyEventState {
    fn default() -> Self {
        Self {
            inner: CtKeyEventState::NONE,
        }
    }
}

#[pymethods]
impl KeyEventState {
    /// No extra key state.
    #[new]
    pub fn new() -> Self {
        Self::default()
    }

    /// No extra key state.
    #[staticmethod]
    pub fn none() -> Self {
        Self::default()
    }

    /// Create flags from raw bits, returning `None` for unknown bits.
    #[staticmethod]
    pub fn from_bits(bits: u8) -> Option<Self> {
        CtKeyEventState::from_bits(bits).map(|inner| Self { inner })
    }

    /// Create flags while preserving unknown bits.
    #[staticmethod]
    pub fn from_bits_retain(bits: u8) -> Self {
        Self {
            inner: CtKeyEventState::from_bits_retain(bits),
        }
    }

    /// Create flags while discarding unknown bits.
    #[staticmethod]
    pub fn from_bits_truncate(bits: u8) -> Self {
        Self {
            inner: CtKeyEventState::from_bits_truncate(bits),
        }
    }

    /// The key event originates from the keypad.
    #[staticmethod]
    pub fn keypad() -> Self {
        Self {
            inner: CtKeyEventState::KEYPAD,
        }
    }

    /// Caps Lock was enabled for this key event.
    #[staticmethod]
    pub fn caps_lock() -> Self {
        Self {
            inner: CtKeyEventState::CAPS_LOCK,
        }
    }

    /// Num Lock was enabled for this key event.
    #[staticmethod]
    pub fn num_lock() -> Self {
        Self {
            inner: CtKeyEventState::NUM_LOCK,
        }
    }

    /// Test whether every flag set in `other` is also set in `self`.
    pub fn contains(&self, other: &KeyEventState) -> bool {
        self.inner.contains(other.inner)
    }

    /// Test whether any flag set in `other` is also set in `self`.
    pub fn intersects(&self, other: &KeyEventState) -> bool {
        self.inner.intersects(other.inner)
    }

    /// `True` when no extra state flag is set.
    pub fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }

    /// Raw bit representation (`KEYPAD = 1`, `CAPS_LOCK = 2`, `NUM_LOCK = 4`).
    pub fn bits(&self) -> u8 {
        self.inner.bits()
    }

    /// Union of two state sets.
    pub fn __or__(&self, other: &KeyEventState) -> KeyEventState {
        KeyEventState {
            inner: self.inner | other.inner,
        }
    }

    /// Intersection of two state sets.
    pub fn __and__(&self, other: &KeyEventState) -> KeyEventState {
        KeyEventState {
            inner: self.inner & other.inner,
        }
    }

    /// Symmetric difference of two state sets.
    pub fn __xor__(&self, other: &KeyEventState) -> KeyEventState {
        KeyEventState {
            inner: self.inner ^ other.inner,
        }
    }

    pub fn __invert__(&self) -> KeyEventState {
        KeyEventState { inner: !self.inner }
    }

    pub fn __sub__(&self, other: &KeyEventState) -> KeyEventState {
        KeyEventState {
            inner: self.inner - other.inner,
        }
    }

    fn __eq__(&self, other: &KeyEventState) -> bool {
        self.inner == other.inner
    }

    fn __repr__(&self) -> String {
        if self.inner.is_empty() {
            "KeyEventState(NONE)".to_string()
        } else {
            format!("{:?}", self.inner)
        }
    }
}

// ─── Media key codes ──────────────────────────────────────────────────────────

/// A media key, carried by `KeyCode.media`.
#[pyclass(module = "pytatui", eq, eq_int, from_py_object)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MediaKeyCode {
    /// Play.
    Play,
    /// Pause.
    Pause,
    /// Play/Pause toggle.
    PlayPause,
    /// Reverse.
    Reverse,
    /// Stop.
    Stop,
    /// Fast forward.
    FastForward,
    /// Rewind.
    Rewind,
    /// Next track.
    TrackNext,
    /// Previous track.
    TrackPrevious,
    /// Record.
    Record,
    /// Lower the volume.
    LowerVolume,
    /// Raise the volume.
    RaiseVolume,
    /// Mute the volume.
    MuteVolume,
}

impl MediaKeyCode {
    fn to_crossterm(self) -> CtMediaKeyCode {
        match self {
            MediaKeyCode::Play => CtMediaKeyCode::Play,
            MediaKeyCode::Pause => CtMediaKeyCode::Pause,
            MediaKeyCode::PlayPause => CtMediaKeyCode::PlayPause,
            MediaKeyCode::Reverse => CtMediaKeyCode::Reverse,
            MediaKeyCode::Stop => CtMediaKeyCode::Stop,
            MediaKeyCode::FastForward => CtMediaKeyCode::FastForward,
            MediaKeyCode::Rewind => CtMediaKeyCode::Rewind,
            MediaKeyCode::TrackNext => CtMediaKeyCode::TrackNext,
            MediaKeyCode::TrackPrevious => CtMediaKeyCode::TrackPrevious,
            MediaKeyCode::Record => CtMediaKeyCode::Record,
            MediaKeyCode::LowerVolume => CtMediaKeyCode::LowerVolume,
            MediaKeyCode::RaiseVolume => CtMediaKeyCode::RaiseVolume,
            MediaKeyCode::MuteVolume => CtMediaKeyCode::MuteVolume,
        }
    }

    fn from_crossterm(code: CtMediaKeyCode) -> Self {
        match code {
            CtMediaKeyCode::Play => MediaKeyCode::Play,
            CtMediaKeyCode::Pause => MediaKeyCode::Pause,
            CtMediaKeyCode::PlayPause => MediaKeyCode::PlayPause,
            CtMediaKeyCode::Reverse => MediaKeyCode::Reverse,
            CtMediaKeyCode::Stop => MediaKeyCode::Stop,
            CtMediaKeyCode::FastForward => MediaKeyCode::FastForward,
            CtMediaKeyCode::Rewind => MediaKeyCode::Rewind,
            CtMediaKeyCode::TrackNext => MediaKeyCode::TrackNext,
            CtMediaKeyCode::TrackPrevious => MediaKeyCode::TrackPrevious,
            CtMediaKeyCode::Record => MediaKeyCode::Record,
            CtMediaKeyCode::LowerVolume => MediaKeyCode::LowerVolume,
            CtMediaKeyCode::RaiseVolume => MediaKeyCode::RaiseVolume,
            CtMediaKeyCode::MuteVolume => MediaKeyCode::MuteVolume,
        }
    }
}

// ─── Modifier key codes ───────────────────────────────────────────────────────

/// A modifier key, carried by `KeyCode.modifier`.
///
/// Only reported when the terminal supports the kitty keyboard protocol.
#[pyclass(module = "pytatui", eq, eq_int, from_py_object)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModifierKeyCode {
    /// Left Shift.
    LeftShift,
    /// Left Control.
    LeftControl,
    /// Left Alt (Option on macOS).
    LeftAlt,
    /// Left Super (Command on macOS, Windows key on Windows).
    LeftSuper,
    /// Left Hyper.
    LeftHyper,
    /// Left Meta.
    LeftMeta,
    /// Right Shift.
    RightShift,
    /// Right Control.
    RightControl,
    /// Right Alt (Option on macOS).
    RightAlt,
    /// Right Super (Command on macOS, Windows key on Windows).
    RightSuper,
    /// Right Hyper.
    RightHyper,
    /// Right Meta.
    RightMeta,
    /// ISO Level 3 Shift.
    IsoLevel3Shift,
    /// ISO Level 5 Shift.
    IsoLevel5Shift,
}

impl ModifierKeyCode {
    fn to_crossterm(self) -> CtModifierKeyCode {
        match self {
            ModifierKeyCode::LeftShift => CtModifierKeyCode::LeftShift,
            ModifierKeyCode::LeftControl => CtModifierKeyCode::LeftControl,
            ModifierKeyCode::LeftAlt => CtModifierKeyCode::LeftAlt,
            ModifierKeyCode::LeftSuper => CtModifierKeyCode::LeftSuper,
            ModifierKeyCode::LeftHyper => CtModifierKeyCode::LeftHyper,
            ModifierKeyCode::LeftMeta => CtModifierKeyCode::LeftMeta,
            ModifierKeyCode::RightShift => CtModifierKeyCode::RightShift,
            ModifierKeyCode::RightControl => CtModifierKeyCode::RightControl,
            ModifierKeyCode::RightAlt => CtModifierKeyCode::RightAlt,
            ModifierKeyCode::RightSuper => CtModifierKeyCode::RightSuper,
            ModifierKeyCode::RightHyper => CtModifierKeyCode::RightHyper,
            ModifierKeyCode::RightMeta => CtModifierKeyCode::RightMeta,
            ModifierKeyCode::IsoLevel3Shift => CtModifierKeyCode::IsoLevel3Shift,
            ModifierKeyCode::IsoLevel5Shift => CtModifierKeyCode::IsoLevel5Shift,
        }
    }

    fn from_crossterm(code: CtModifierKeyCode) -> Self {
        match code {
            CtModifierKeyCode::LeftShift => ModifierKeyCode::LeftShift,
            CtModifierKeyCode::LeftControl => ModifierKeyCode::LeftControl,
            CtModifierKeyCode::LeftAlt => ModifierKeyCode::LeftAlt,
            CtModifierKeyCode::LeftSuper => ModifierKeyCode::LeftSuper,
            CtModifierKeyCode::LeftHyper => ModifierKeyCode::LeftHyper,
            CtModifierKeyCode::LeftMeta => ModifierKeyCode::LeftMeta,
            CtModifierKeyCode::RightShift => ModifierKeyCode::RightShift,
            CtModifierKeyCode::RightControl => ModifierKeyCode::RightControl,
            CtModifierKeyCode::RightAlt => ModifierKeyCode::RightAlt,
            CtModifierKeyCode::RightSuper => ModifierKeyCode::RightSuper,
            CtModifierKeyCode::RightHyper => ModifierKeyCode::RightHyper,
            CtModifierKeyCode::RightMeta => ModifierKeyCode::RightMeta,
            CtModifierKeyCode::IsoLevel3Shift => ModifierKeyCode::IsoLevel3Shift,
            CtModifierKeyCode::IsoLevel5Shift => ModifierKeyCode::IsoLevel5Shift,
        }
    }
}

// ─── Key codes ────────────────────────────────────────────────────────────────

/// A key code.
///
/// Build one with the static constructors and inspect it with `name`, `label`,
/// `as_char`, `function_key`, `media_key` and `modifier_key`:
///
/// ```python
/// key = KeyCode.char("q")
/// key.is_char("q")        # True
/// KeyCode.enter().name    # "enter"
/// ```
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeyCode {
    pub(crate) inner: CtKeyCode,
}

#[pymethods]
impl KeyCode {
    /// Backspace key.
    #[staticmethod]
    pub fn backspace() -> Self {
        Self {
            inner: CtKeyCode::Backspace,
        }
    }

    /// Enter (Return) key.
    #[staticmethod]
    pub fn enter() -> Self {
        Self {
            inner: CtKeyCode::Enter,
        }
    }

    /// Left arrow key.
    #[staticmethod]
    pub fn left() -> Self {
        Self {
            inner: CtKeyCode::Left,
        }
    }

    /// Right arrow key.
    #[staticmethod]
    pub fn right() -> Self {
        Self {
            inner: CtKeyCode::Right,
        }
    }

    /// Up arrow key.
    #[staticmethod]
    pub fn up() -> Self {
        Self {
            inner: CtKeyCode::Up,
        }
    }

    /// Down arrow key.
    #[staticmethod]
    pub fn down() -> Self {
        Self {
            inner: CtKeyCode::Down,
        }
    }

    /// Home key.
    #[staticmethod]
    pub fn home() -> Self {
        Self {
            inner: CtKeyCode::Home,
        }
    }

    /// End key.
    #[staticmethod]
    pub fn end() -> Self {
        Self {
            inner: CtKeyCode::End,
        }
    }

    /// Page Up key.
    #[staticmethod]
    pub fn page_up() -> Self {
        Self {
            inner: CtKeyCode::PageUp,
        }
    }

    /// Page Down key.
    #[staticmethod]
    pub fn page_down() -> Self {
        Self {
            inner: CtKeyCode::PageDown,
        }
    }

    /// Tab key.
    #[staticmethod]
    pub fn tab() -> Self {
        Self {
            inner: CtKeyCode::Tab,
        }
    }

    /// Shift+Tab key.
    #[staticmethod]
    pub fn back_tab() -> Self {
        Self {
            inner: CtKeyCode::BackTab,
        }
    }

    /// Delete (forward delete) key.
    #[staticmethod]
    pub fn delete() -> Self {
        Self {
            inner: CtKeyCode::Delete,
        }
    }

    /// Insert key.
    #[staticmethod]
    pub fn insert() -> Self {
        Self {
            inner: CtKeyCode::Insert,
        }
    }

    /// Function key `n`, e.g. `KeyCode.f(1)` is F1.
    #[staticmethod]
    pub fn f(n: u8) -> Self {
        Self {
            inner: CtKeyCode::F(n),
        }
    }

    /// A character key.
    #[staticmethod]
    #[pyo3(name = "char")]
    pub fn char_key(c: char) -> Self {
        Self {
            inner: CtKeyCode::Char(c),
        }
    }

    /// Null key.
    #[staticmethod]
    pub fn null() -> Self {
        Self {
            inner: CtKeyCode::Null,
        }
    }

    /// Escape key.
    #[staticmethod]
    pub fn esc() -> Self {
        Self {
            inner: CtKeyCode::Esc,
        }
    }

    /// Caps Lock key (kitty keyboard protocol only).
    #[staticmethod]
    pub fn caps_lock() -> Self {
        Self {
            inner: CtKeyCode::CapsLock,
        }
    }

    /// Scroll Lock key (kitty keyboard protocol only).
    #[staticmethod]
    pub fn scroll_lock() -> Self {
        Self {
            inner: CtKeyCode::ScrollLock,
        }
    }

    /// Num Lock key (kitty keyboard protocol only).
    #[staticmethod]
    pub fn num_lock() -> Self {
        Self {
            inner: CtKeyCode::NumLock,
        }
    }

    /// Print Screen key (kitty keyboard protocol only).
    #[staticmethod]
    pub fn print_screen() -> Self {
        Self {
            inner: CtKeyCode::PrintScreen,
        }
    }

    /// Pause key (kitty keyboard protocol only).
    #[staticmethod]
    pub fn pause() -> Self {
        Self {
            inner: CtKeyCode::Pause,
        }
    }

    /// Menu key (kitty keyboard protocol only).
    #[staticmethod]
    pub fn menu() -> Self {
        Self {
            inner: CtKeyCode::Menu,
        }
    }

    /// Keypad "Begin" key (kitty keyboard protocol only).
    #[staticmethod]
    pub fn keypad_begin() -> Self {
        Self {
            inner: CtKeyCode::KeypadBegin,
        }
    }

    /// A media key (kitty keyboard protocol only).
    #[staticmethod]
    pub fn media(media: MediaKeyCode) -> Self {
        Self {
            inner: CtKeyCode::Media(media.to_crossterm()),
        }
    }

    /// A modifier key (kitty keyboard protocol only).
    #[staticmethod]
    pub fn modifier(modifier: ModifierKeyCode) -> Self {
        Self {
            inner: CtKeyCode::Modifier(modifier.to_crossterm()),
        }
    }

    /// `True` if this is the function key `n` (`KeyCode.f(1).is_function_key(1)`).
    pub fn is_function_key(&self, n: u8) -> bool {
        self.inner.is_function_key(n)
    }

    /// `True` if this is the character `c`.
    pub fn is_char(&self, c: char) -> bool {
        self.inner.is_char(c)
    }

    /// The character, or `None` when this is not a character key.
    pub fn as_char(&self) -> Option<char> {
        self.inner.as_char()
    }

    /// `True` if this is the given media key.
    pub fn is_media_key(&self, media: MediaKeyCode) -> bool {
        self.inner.is_media_key(media.to_crossterm())
    }

    /// `True` if this is the given modifier key.
    pub fn is_modifier(&self, modifier: ModifierKeyCode) -> bool {
        self.inner.is_modifier(modifier.to_crossterm())
    }

    /// Function-key number for F-keys, or `None`.
    #[getter]
    pub fn function_key(&self) -> Option<u8> {
        match self.inner {
            CtKeyCode::F(n) => Some(n),
            _ => None,
        }
    }

    /// Media-key code for media keys, or `None`.
    #[getter]
    pub fn media_key(&self) -> Option<MediaKeyCode> {
        match self.inner {
            CtKeyCode::Media(media) => Some(MediaKeyCode::from_crossterm(media)),
            _ => None,
        }
    }

    /// Modifier-key code for modifier keys, or `None`.
    #[getter]
    pub fn modifier_key(&self) -> Option<ModifierKeyCode> {
        match self.inner {
            CtKeyCode::Modifier(modifier) => Some(ModifierKeyCode::from_crossterm(modifier)),
            _ => None,
        }
    }

    /// Stable snake_case variant name (`"char"`, `"enter"`, `"f"`, …).
    #[getter]
    pub fn name(&self) -> &'static str {
        match self.inner {
            CtKeyCode::Backspace => "backspace",
            CtKeyCode::Enter => "enter",
            CtKeyCode::Left => "left",
            CtKeyCode::Right => "right",
            CtKeyCode::Up => "up",
            CtKeyCode::Down => "down",
            CtKeyCode::Home => "home",
            CtKeyCode::End => "end",
            CtKeyCode::PageUp => "page_up",
            CtKeyCode::PageDown => "page_down",
            CtKeyCode::Tab => "tab",
            CtKeyCode::BackTab => "back_tab",
            CtKeyCode::Delete => "delete",
            CtKeyCode::Insert => "insert",
            CtKeyCode::F(_) => "f",
            CtKeyCode::Char(_) => "char",
            CtKeyCode::Null => "null",
            CtKeyCode::Esc => "esc",
            CtKeyCode::CapsLock => "caps_lock",
            CtKeyCode::ScrollLock => "scroll_lock",
            CtKeyCode::NumLock => "num_lock",
            CtKeyCode::PrintScreen => "print_screen",
            CtKeyCode::Pause => "pause",
            CtKeyCode::Menu => "menu",
            CtKeyCode::KeypadBegin => "keypad_begin",
            CtKeyCode::Media(_) => "media",
            CtKeyCode::Modifier(_) => "modifier",
        }
    }

    /// Human-readable, platform-independent label (`"Enter"`, `"F1"`, `"Left"`, …).
    ///
    /// Unlike `crossterm`'s `Display` implementation this deliberately uses the
    /// same names on every operating system, so Python code does not need to
    /// branch on the host platform (crossterm prints `"Return"`/`"Delete"` for
    /// Enter/Backspace on macOS).
    #[getter]
    pub fn label(&self) -> String {
        match self.inner {
            CtKeyCode::Char(c) => c.to_string(),
            CtKeyCode::Enter => "Enter".into(),
            CtKeyCode::Esc => "Esc".into(),
            CtKeyCode::Backspace => "Backspace".into(),
            CtKeyCode::Delete => "Delete".into(),
            CtKeyCode::Tab => "Tab".into(),
            CtKeyCode::BackTab => "BackTab".into(),
            CtKeyCode::Left => "Left".into(),
            CtKeyCode::Right => "Right".into(),
            CtKeyCode::Up => "Up".into(),
            CtKeyCode::Down => "Down".into(),
            CtKeyCode::Home => "Home".into(),
            CtKeyCode::End => "End".into(),
            CtKeyCode::PageUp => "PageUp".into(),
            CtKeyCode::PageDown => "PageDown".into(),
            CtKeyCode::Insert => "Insert".into(),
            CtKeyCode::Null => "Null".into(),
            CtKeyCode::F(n) => format!("F{n}"),
            CtKeyCode::CapsLock => "CapsLock".into(),
            CtKeyCode::ScrollLock => "ScrollLock".into(),
            CtKeyCode::NumLock => "NumLock".into(),
            CtKeyCode::PrintScreen => "PrintScreen".into(),
            CtKeyCode::Pause => "Pause".into(),
            CtKeyCode::Menu => "Menu".into(),
            CtKeyCode::KeypadBegin => "KeypadBegin".into(),
            CtKeyCode::Media(media) => format!("{media:?}"),
            CtKeyCode::Modifier(modifier) => format!("{modifier:?}"),
        }
    }

    fn __eq__(&self, other: &KeyCode) -> bool {
        self.inner == other.inner
    }

    fn __repr__(&self) -> String {
        format!("KeyCode({:?})", self.inner)
    }
}

// ─── Key event kind ───────────────────────────────────────────────────────────

/// The kind of a key event.
#[pyclass(module = "pytatui", eq, eq_int, from_py_object)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyEventKind {
    /// A key was pressed.
    Press,
    /// A pressed key auto-repeated.
    Repeat,
    /// A key was released.
    Release,
}

impl KeyEventKind {
    fn to_crossterm(self) -> CtKeyEventKind {
        match self {
            KeyEventKind::Press => CtKeyEventKind::Press,
            KeyEventKind::Repeat => CtKeyEventKind::Repeat,
            KeyEventKind::Release => CtKeyEventKind::Release,
        }
    }
}

// ─── Mouse ────────────────────────────────────────────────────────────────────

/// A mouse button.
#[pyclass(module = "pytatui", eq, eq_int, from_py_object)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MouseButton {
    /// Left mouse button.
    Left,
    /// Right mouse button.
    Right,
    /// Middle mouse button.
    Middle,
}

impl MouseButton {
    fn to_crossterm(self) -> CtMouseButton {
        match self {
            MouseButton::Left => CtMouseButton::Left,
            MouseButton::Right => CtMouseButton::Right,
            MouseButton::Middle => CtMouseButton::Middle,
        }
    }

    fn from_crossterm(button: CtMouseButton) -> Self {
        match button {
            CtMouseButton::Left => MouseButton::Left,
            CtMouseButton::Right => MouseButton::Right,
            CtMouseButton::Middle => MouseButton::Middle,
        }
    }
}

/// The kind of a mouse event.
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MouseEventKind {
    pub(crate) inner: CtMouseEventKind,
}

#[pymethods]
impl MouseEventKind {
    /// A mouse button was pressed.
    #[staticmethod]
    pub fn down(button: MouseButton) -> Self {
        Self {
            inner: CtMouseEventKind::Down(button.to_crossterm()),
        }
    }

    /// A mouse button was released.
    #[staticmethod]
    pub fn up(button: MouseButton) -> Self {
        Self {
            inner: CtMouseEventKind::Up(button.to_crossterm()),
        }
    }

    /// The mouse moved while `button` was held.
    #[staticmethod]
    pub fn drag(button: MouseButton) -> Self {
        Self {
            inner: CtMouseEventKind::Drag(button.to_crossterm()),
        }
    }

    /// The mouse moved with no button held.
    #[staticmethod]
    pub fn moved() -> Self {
        Self {
            inner: CtMouseEventKind::Moved,
        }
    }

    /// The wheel scrolled down (towards the user).
    #[staticmethod]
    pub fn scroll_down() -> Self {
        Self {
            inner: CtMouseEventKind::ScrollDown,
        }
    }

    /// The wheel scrolled up (away from the user).
    #[staticmethod]
    pub fn scroll_up() -> Self {
        Self {
            inner: CtMouseEventKind::ScrollUp,
        }
    }

    /// The wheel scrolled left.
    #[staticmethod]
    pub fn scroll_left() -> Self {
        Self {
            inner: CtMouseEventKind::ScrollLeft,
        }
    }

    /// The wheel scrolled right.
    #[staticmethod]
    pub fn scroll_right() -> Self {
        Self {
            inner: CtMouseEventKind::ScrollRight,
        }
    }

    /// The button for down/up/drag events, or `None` for moves and scrolls.
    #[getter]
    pub fn button(&self) -> Option<MouseButton> {
        match self.inner {
            CtMouseEventKind::Down(button)
            | CtMouseEventKind::Up(button)
            | CtMouseEventKind::Drag(button) => Some(MouseButton::from_crossterm(button)),
            _ => None,
        }
    }

    /// Stable snake_case variant name (`"down"`, `"scroll_up"`, …).
    #[getter]
    pub fn name(&self) -> &'static str {
        match self.inner {
            CtMouseEventKind::Down(_) => "down",
            CtMouseEventKind::Up(_) => "up",
            CtMouseEventKind::Drag(_) => "drag",
            CtMouseEventKind::Moved => "moved",
            CtMouseEventKind::ScrollDown => "scroll_down",
            CtMouseEventKind::ScrollUp => "scroll_up",
            CtMouseEventKind::ScrollLeft => "scroll_left",
            CtMouseEventKind::ScrollRight => "scroll_right",
        }
    }

    fn __eq__(&self, other: &MouseEventKind) -> bool {
        self.inner == other.inner
    }

    fn __repr__(&self) -> String {
        format!("MouseEventKind({:?})", self.inner)
    }
}

/// A mouse event: what happened, where, and which modifiers were held.
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MouseEvent {
    pub(crate) inner: CtMouseEvent,
}

#[pymethods]
impl MouseEvent {
    /// Create a mouse event.
    #[new]
    #[pyo3(signature = (kind, column, row, modifiers=None))]
    pub fn new(
        kind: MouseEventKind,
        column: u16,
        row: u16,
        modifiers: Option<&KeyModifiers>,
    ) -> Self {
        Self {
            inner: CtMouseEvent {
                kind: kind.inner,
                column,
                row,
                modifiers: modifiers.map_or(CtKeyModifiers::NONE, |m| m.inner),
            },
        }
    }

    /// What happened (press, release, drag, move or scroll).
    #[getter]
    pub fn kind(&self) -> MouseEventKind {
        MouseEventKind {
            inner: self.inner.kind,
        }
    }

    /// Zero-based column the event occurred on.
    #[getter]
    pub fn column(&self) -> u16 {
        self.inner.column
    }

    /// Zero-based row the event occurred on.
    #[getter]
    pub fn row(&self) -> u16 {
        self.inner.row
    }

    /// Modifier keys held while the event occurred.
    #[getter]
    pub fn modifiers(&self) -> KeyModifiers {
        KeyModifiers {
            inner: self.inner.modifiers,
        }
    }

    fn __eq__(&self, other: &MouseEvent) -> bool {
        self.inner == other.inner
    }

    fn __repr__(&self) -> String {
        format!("{:?}", self.inner)
    }
}

// ─── Keyboard enhancement flags ───────────────────────────────────────────────

/// Kitty keyboard-protocol enhancement flags.
///
/// See <https://sw.kovidgoyal.net/kitty/keyboard-protocol/>.
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeyboardEnhancementFlags {
    pub(crate) inner: CtKeyboardEnhancementFlags,
}

impl Default for KeyboardEnhancementFlags {
    fn default() -> Self {
        Self {
            inner: CtKeyboardEnhancementFlags::empty(),
        }
    }
}

#[pymethods]
impl KeyboardEnhancementFlags {
    /// No flags.
    #[new]
    pub fn new() -> Self {
        Self::default()
    }

    /// No flags.
    #[staticmethod]
    pub fn none() -> Self {
        Self::default()
    }

    /// Create flags from raw bits, returning `None` for unknown bits.
    #[staticmethod]
    pub fn from_bits(bits: u8) -> Option<Self> {
        CtKeyboardEnhancementFlags::from_bits(bits).map(|inner| Self { inner })
    }

    /// Create flags while preserving unknown bits.
    #[staticmethod]
    pub fn from_bits_retain(bits: u8) -> Self {
        Self {
            inner: CtKeyboardEnhancementFlags::from_bits_retain(bits),
        }
    }

    /// Create flags while discarding unknown bits.
    #[staticmethod]
    pub fn from_bits_truncate(bits: u8) -> Self {
        Self {
            inner: CtKeyboardEnhancementFlags::from_bits_truncate(bits),
        }
    }

    /// Report Escape and modified keys using CSI-u sequences.
    #[staticmethod]
    pub fn disambiguate_escape_codes() -> Self {
        Self {
            inner: CtKeyboardEnhancementFlags::DISAMBIGUATE_ESCAPE_CODES,
        }
    }

    /// Report repeat and release events with their own `KeyEventKind`.
    #[staticmethod]
    pub fn report_event_types() -> Self {
        Self {
            inner: CtKeyboardEnhancementFlags::REPORT_EVENT_TYPES,
        }
    }

    /// Report alternate keycodes in addition to the base keycode.
    #[staticmethod]
    pub fn report_alternate_keys() -> Self {
        Self {
            inner: CtKeyboardEnhancementFlags::REPORT_ALTERNATE_KEYS,
        }
    }

    /// Report every key as a CSI-u sequence (needed for plain-text repeats).
    #[staticmethod]
    pub fn report_all_keys_as_escape_codes() -> Self {
        Self {
            inner: CtKeyboardEnhancementFlags::REPORT_ALL_KEYS_AS_ESCAPE_CODES,
        }
    }

    /// Test whether every flag set in `other` is also set in `self`.
    pub fn contains(&self, other: &KeyboardEnhancementFlags) -> bool {
        self.inner.contains(other.inner)
    }

    /// Test whether any flag in `other` is also set.
    pub fn intersects(&self, other: &KeyboardEnhancementFlags) -> bool {
        self.inner.intersects(other.inner)
    }

    /// `True` when no flag is set.
    pub fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }

    /// Raw bit representation.
    pub fn bits(&self) -> u8 {
        self.inner.bits()
    }

    /// Union of two flag sets.
    pub fn __or__(&self, other: &KeyboardEnhancementFlags) -> KeyboardEnhancementFlags {
        KeyboardEnhancementFlags {
            inner: self.inner | other.inner,
        }
    }

    /// Intersection of two flag sets.
    pub fn __and__(&self, other: &KeyboardEnhancementFlags) -> KeyboardEnhancementFlags {
        KeyboardEnhancementFlags {
            inner: self.inner & other.inner,
        }
    }

    /// Symmetric difference of two flag sets.
    pub fn __xor__(&self, other: &KeyboardEnhancementFlags) -> KeyboardEnhancementFlags {
        KeyboardEnhancementFlags {
            inner: self.inner ^ other.inner,
        }
    }

    pub fn __invert__(&self) -> KeyboardEnhancementFlags {
        KeyboardEnhancementFlags { inner: !self.inner }
    }

    pub fn __sub__(&self, other: &KeyboardEnhancementFlags) -> KeyboardEnhancementFlags {
        KeyboardEnhancementFlags {
            inner: self.inner - other.inner,
        }
    }

    fn __eq__(&self, other: &KeyboardEnhancementFlags) -> bool {
        self.inner == other.inner
    }

    fn __repr__(&self) -> String {
        if self.inner.is_empty() {
            "KeyboardEnhancementFlags(NONE)".to_string()
        } else {
            format!("{:?}", self.inner)
        }
    }
}

// ─── Input-mode command classes ───────────────────────────────────────────────

/// Generate a Python class for a crossterm unit-struct command.
macro_rules! simple_command {
    ($name:ident, $inner:ty, $expr:expr, $doc:literal) => {
        #[doc = $doc]
        #[pyclass(module = "pytatui", from_py_object)]
        #[derive(Clone, Copy, Debug)]
        pub struct $name {
            inner: $inner,
        }

        impl Default for $name {
            fn default() -> Self {
                Self { inner: $expr }
            }
        }

        #[pymethods]
        impl $name {
            /// Create the command.
            #[new]
            pub fn new() -> Self {
                Self::default()
            }

            /// Write the command to stdout and flush it immediately.
            pub fn execute(&self) -> PyResult<()> {
                crossterm::execute!(io::stdout(), &self.inner).map_err(io_err_to_py)
            }

            /// Queue the command on stdout; it is written on the next flush.
            pub fn queue(&self) -> PyResult<()> {
                crossterm::queue!(io::stdout(), &self.inner).map_err(io_err_to_py)
            }

            fn __repr__(&self) -> String {
                format!("{}()", stringify!($name))
            }
        }
    };
}

simple_command!(
    EnableMouseCapture,
    CtEnableMouseCapture,
    CtEnableMouseCapture,
    "Command enabling mouse event capture."
);
simple_command!(
    DisableMouseCapture,
    CtDisableMouseCapture,
    CtDisableMouseCapture,
    "Command disabling mouse event capture."
);
simple_command!(
    EnableBracketedPaste,
    CtEnableBracketedPaste,
    CtEnableBracketedPaste,
    "Command enabling bracketed-paste mode."
);
simple_command!(
    DisableBracketedPaste,
    CtDisableBracketedPaste,
    CtDisableBracketedPaste,
    "Command disabling bracketed-paste mode."
);
simple_command!(
    EnableFocusChange,
    CtEnableFocusChange,
    CtEnableFocusChange,
    "Command enabling focus gained/lost events."
);
simple_command!(
    DisableFocusChange,
    CtDisableFocusChange,
    CtDisableFocusChange,
    "Command disabling focus gained/lost events."
);
simple_command!(
    PopKeyboardEnhancementFlags,
    CtPopKeyboardEnhancementFlags,
    CtPopKeyboardEnhancementFlags,
    "Command popping one level of keyboard enhancement flags."
);

/// Command pushing keyboard-protocol enhancement flags.
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Copy, Debug)]
pub struct PushKeyboardEnhancementFlags {
    inner: CtPushKeyboardEnhancementFlags,
}

#[pymethods]
impl PushKeyboardEnhancementFlags {
    /// Create the command with the given enhancement flags.
    #[new]
    pub fn new(flags: &KeyboardEnhancementFlags) -> Self {
        Self {
            inner: CtPushKeyboardEnhancementFlags(flags.inner),
        }
    }

    #[getter]
    pub fn flags(&self) -> KeyboardEnhancementFlags {
        KeyboardEnhancementFlags {
            inner: self.inner.0,
        }
    }

    /// Write the command to stdout and flush it immediately.
    pub fn execute(&self) -> PyResult<()> {
        crossterm::execute!(io::stdout(), &self.inner).map_err(io_err_to_py)
    }

    /// Queue the command on stdout; it is written on the next flush.
    pub fn queue(&self) -> PyResult<()> {
        crossterm::queue!(io::stdout(), &self.inner).map_err(io_err_to_py)
    }

    fn __repr__(&self) -> String {
        format!("{:?}", self.inner)
    }
}

/// Serialize event-mode commands for the shared command writer helpers.
pub(crate) fn event_command_ansi(command: &Bound<'_, PyAny>) -> PyResult<Option<String>> {
    macro_rules! try_commands {
        ($($ty:ty),* $(,)?) => {
            $(
                if let Ok(command) = command.extract::<PyRef<'_, $ty>>() {
                    let mut output = String::new();
                    command.inner.write_ansi(&mut output).map_err(|err| {
                        PyRuntimeError::new_err(format!("failed to format command: {err}"))
                    })?;
                    return Ok(Some(output));
                }
            )*
        };
    }
    try_commands!(
        EnableMouseCapture,
        DisableMouseCapture,
        EnableBracketedPaste,
        DisableBracketedPaste,
        EnableFocusChange,
        DisableFocusChange,
        PopKeyboardEnhancementFlags,
        PushKeyboardEnhancementFlags,
    );
    Ok(None)
}

// ─── Event ────────────────────────────────────────────────────────────────────

/// A terminal event: focus change, key, mouse, paste or resize.
///
/// Obtain events with the module-level `poll()`/`read()` helpers (or from a
/// terminal driver):
///
/// ```python
/// import pytatui
///
/// if pytatui.poll(100):
///     event = pytatui.read()
///     if event.is_key_press() and event.as_key_press_event().code == "q":
///         ...  # quit
/// ```
#[pyclass(module = "pytatui", name = "Event", from_py_object)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PyEvent {
    pub(crate) inner: CtEvent,
}

impl PyEvent {
    /// Wrap a crossterm event.
    pub(crate) fn from_crossterm(event: CtEvent) -> Self {
        Self { inner: event }
    }

    /// Clone the wrapped crossterm event.
    #[allow(dead_code)] // interface consumed by `src/terminal.rs`
    pub(crate) fn inner(&self) -> CtEvent {
        self.inner.clone()
    }
}

/// Convert a crossterm key event into the shared Python `KeyEvent` class
/// (owned by `src/terminal.rs`).
///
/// This module intentionally does not define a second `KeyEvent` class; the
/// conversion lives on `PyKeyEvent::from_crossterm` so new fields only need to
/// be added there.
fn key_event_to_py(event: CtKeyEvent) -> PyKeyEvent {
    PyKeyEvent::from_crossterm(event)
}

#[pymethods]
impl PyEvent {
    /// The terminal gained focus.
    #[staticmethod]
    pub fn focus_gained() -> Self {
        Self {
            inner: CtEvent::FocusGained,
        }
    }

    /// The terminal lost focus.
    #[staticmethod]
    pub fn focus_lost() -> Self {
        Self {
            inner: CtEvent::FocusLost,
        }
    }

    /// A key event with the given code, modifiers, kind and state.
    #[staticmethod]
    #[pyo3(signature = (code, modifiers=None, kind=None, state=None))]
    pub fn key(
        code: &KeyCode,
        modifiers: Option<&KeyModifiers>,
        kind: Option<KeyEventKind>,
        state: Option<&KeyEventState>,
    ) -> Self {
        let modifiers = modifiers.map_or(CtKeyModifiers::NONE, |m| m.inner);
        let kind = kind.map_or(CtKeyEventKind::Press, |k| k.to_crossterm());
        let state = state.map_or(CtKeyEventState::NONE, |s| s.inner);
        Self {
            inner: CtEvent::Key(CtKeyEvent::new_with_kind_and_state(
                code.inner, modifiers, kind, state,
            )),
        }
    }

    /// Wrap an existing key event without losing its kind, state, or modifiers.
    #[staticmethod]
    pub fn from_key_event(event: &PyKeyEvent) -> Self {
        let kind = match event.kind.as_str() {
            "release" => CtKeyEventKind::Release,
            "repeat" => CtKeyEventKind::Repeat,
            _ => CtKeyEventKind::Press,
        };
        Self {
            inner: CtEvent::Key(CtKeyEvent::new_with_kind_and_state(
                event.key_code().inner,
                event.modifiers().inner,
                kind,
                event.state,
            )),
        }
    }

    /// A mouse event.
    #[staticmethod]
    pub fn mouse(event: &MouseEvent) -> Self {
        Self {
            inner: CtEvent::Mouse(event.inner),
        }
    }

    /// A bracketed-paste event carrying the pasted text.
    #[staticmethod]
    pub fn paste(text: &str) -> Self {
        Self {
            inner: CtEvent::Paste(text.to_string()),
        }
    }

    /// A terminal resize event (`columns`, `rows`).
    #[staticmethod]
    pub fn resize(columns: u16, rows: u16) -> Self {
        Self {
            inner: CtEvent::Resize(columns, rows),
        }
    }

    /// Stable snake_case variant name (`"focus_gained"`, `"key"`, …).
    #[getter]
    pub fn name(&self) -> &'static str {
        match self.inner {
            CtEvent::FocusGained => "focus_gained",
            CtEvent::FocusLost => "focus_lost",
            CtEvent::Key(_) => "key",
            CtEvent::Mouse(_) => "mouse",
            CtEvent::Paste(_) => "paste",
            CtEvent::Resize(..) => "resize",
        }
    }

    /// `True` for a key-press event (release/repeat and non-key events are `False`).
    pub fn is_key_press(&self) -> bool {
        self.inner.is_key_press()
    }

    /// `True` for a key-release event.
    pub fn is_key_release(&self) -> bool {
        self.inner.is_key_release()
    }

    /// `True` for a key-repeat event.
    pub fn is_key_repeat(&self) -> bool {
        self.inner.is_key_repeat()
    }

    /// The `KeyEvent` when this is a key event, else `None`.
    pub fn as_key_event(&self) -> Option<PyKeyEvent> {
        self.inner.as_key_event().map(key_event_to_py)
    }

    /// The `KeyEvent` when this is a key-press event, else `None`.
    pub fn as_key_press_event(&self) -> Option<PyKeyEvent> {
        self.inner.as_key_press_event().map(key_event_to_py)
    }

    /// The `KeyEvent` when this is a key-release event, else `None`.
    pub fn as_key_release_event(&self) -> Option<PyKeyEvent> {
        self.inner.as_key_release_event().map(key_event_to_py)
    }

    /// The `KeyEvent` when this is a key-repeat event, else `None`.
    pub fn as_key_repeat_event(&self) -> Option<PyKeyEvent> {
        self.inner.as_key_repeat_event().map(key_event_to_py)
    }

    /// The `MouseEvent` when this is a mouse event, else `None`.
    pub fn as_mouse_event(&self) -> Option<MouseEvent> {
        self.inner
            .as_mouse_event()
            .map(|inner| MouseEvent { inner })
    }

    /// The pasted text when this is a paste event, else `None`.
    pub fn as_paste_event(&self) -> Option<String> {
        self.inner.as_paste_event().map(str::to_owned)
    }

    /// The `(columns, rows)` pair when this is a resize event, else `None`.
    pub fn as_resize_event(&self) -> Option<(u16, u16)> {
        self.inner.as_resize_event()
    }

    fn __eq__(&self, other: &PyEvent) -> bool {
        self.inner == other.inner
    }

    fn __repr__(&self) -> String {
        format!("Event({:?})", self.inner)
    }
}

// ─── Event-loop helpers ───────────────────────────────────────────────────────

/// Return `True` if an event is available within `timeout_ms` milliseconds.
///
/// `timeout_ms=0` polls without blocking:
///
/// ```python
/// if pytatui.poll(0):
///     event = pytatui.read()
/// ```
#[pyfunction]
#[pyo3(signature = (timeout_ms=0))]
pub fn poll(py: Python<'_>, timeout_ms: u64) -> PyResult<bool> {
    py.detach(|| ct_poll(Duration::from_millis(timeout_ms)))
        .map_err(io_err_to_py)
}

/// Block until the next terminal event arrives and return it.
#[pyfunction]
pub fn read(py: Python<'_>) -> PyResult<PyEvent> {
    py.detach(ct_read)
        .map(PyEvent::from_crossterm)
        .map_err(io_err_to_py)
}

// ─── Event stream ────────────────────────────────────────────────────────────

/// A synchronous and asynchronous iterator over terminal events.
///
/// Mirrors crossterm's `EventStream` (which this build cannot expose directly
/// because crossterm's optional `event-stream` feature is not enabled) on top
/// of [`poll`] and [`read`]. Iterate it synchronously with a `for` loop:
///
/// ```python
/// from pytatui import EventStream
///
/// for event in EventStream():
///     if event.is_key_press() and event.as_key_press_event().code == "q":
///         break
/// ```
///
/// `next_event(0)` polls without blocking, while `next_event()` waits for the
/// next event. `async for` uses nonblocking polling on the asyncio thread.
/// As with crossterm, event reads must not be concurrent across threads.
#[pyclass(module = "pytatui", from_py_object)]
#[derive(Clone, Copy, Debug, Default)]
pub struct EventStream;

#[pymethods]
impl EventStream {
    /// Create an event stream iterator.
    #[new]
    pub fn new() -> Self {
        Self
    }

    /// Return the next event, or `None` when `timeout_ms` elapses first.
    ///
    /// With no argument (or `timeout_ms=None`) this blocks until an event
    /// arrives; `timeout_ms=0` polls once and returns immediately.
    #[pyo3(signature = (timeout_ms=None))]
    pub fn next_event(&self, py: Python<'_>, timeout_ms: Option<u64>) -> PyResult<Option<PyEvent>> {
        let event = py
            .detach(|| {
                if let Some(timeout_ms) = timeout_ms
                    && !ct_poll(Duration::from_millis(timeout_ms))?
                {
                    return Ok(None);
                }
                ct_read().map(Some)
            })
            .map_err(io_err_to_py)?;
        Ok(event.map(PyEvent::from_crossterm))
    }

    /// Return `self` — the stream is its own iterator.
    fn __iter__(slf: PyRef<'_, Self>) -> PyRef<'_, Self> {
        slf
    }

    fn __aiter__(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        let stream = Py::new(py, *self)?;
        Ok(py
            .import("pytatui.app")?
            .getattr("_AsyncEventStream")?
            .call1((stream,))?
            .unbind())
    }

    /// Block until the next event arrives and return it (iterator protocol).
    fn __next__(&self, py: Python<'_>) -> PyResult<PyEvent> {
        py.detach(ct_read)
            .map(PyEvent::from_crossterm)
            .map_err(io_err_to_py)
    }

    fn __repr__(&self) -> String {
        "EventStream()".to_string()
    }
}

// ─── Module registration ──────────────────────────────────────────────────────

/// Register the event model classes and the `poll`/`read` functions.
pub fn register_events(_py: Python<'_>, m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<PyEvent>()?;
    m.add_class::<KeyCode>()?;
    m.add_class::<KeyModifiers>()?;
    m.add_class::<KeyEventKind>()?;
    m.add_class::<KeyEventState>()?;
    m.add_class::<MediaKeyCode>()?;
    m.add_class::<ModifierKeyCode>()?;
    m.add_class::<MouseButton>()?;
    m.add_class::<MouseEventKind>()?;
    m.add_class::<MouseEvent>()?;
    m.add_class::<KeyboardEnhancementFlags>()?;
    m.add_class::<PushKeyboardEnhancementFlags>()?;
    m.add_class::<PopKeyboardEnhancementFlags>()?;
    m.add_class::<EnableMouseCapture>()?;
    m.add_class::<DisableMouseCapture>()?;
    m.add_class::<EnableBracketedPaste>()?;
    m.add_class::<DisableBracketedPaste>()?;
    m.add_class::<EnableFocusChange>()?;
    m.add_class::<DisableFocusChange>()?;
    m.add_class::<EventStream>()?;
    m.add_function(wrap_pyfunction!(poll, m)?)?;
    m.add_function(wrap_pyfunction!(read, m)?)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_codes_expose_their_variant() {
        let ch = KeyCode::char_key('x');
        assert!(ch.is_char('x'));
        assert_eq!(ch.as_char(), Some('x'));
        assert!(!ch.is_function_key(1));
        assert_eq!(ch.name(), "char");
        assert_eq!(ch.label(), "x");

        let f5 = KeyCode::f(5);
        assert!(f5.is_function_key(5));
        assert!(!f5.is_function_key(4));
        assert_eq!(f5.function_key(), Some(5));
        assert_eq!(f5.name(), "f");
        assert_eq!(f5.label(), "F5");

        let play = KeyCode::media(MediaKeyCode::Play);
        assert!(play.is_media_key(MediaKeyCode::Play));
        assert!(!play.is_media_key(MediaKeyCode::Pause));
        assert_eq!(play.media_key(), Some(MediaKeyCode::Play));
        assert_eq!(play.name(), "media");

        let shift = KeyCode::modifier(ModifierKeyCode::LeftShift);
        assert!(shift.is_modifier(ModifierKeyCode::LeftShift));
        assert!(!shift.is_modifier(ModifierKeyCode::RightShift));
        assert_eq!(shift.modifier_key(), Some(ModifierKeyCode::LeftShift));
        assert_eq!(shift.name(), "modifier");

        assert_eq!(KeyCode::enter().name(), "enter");
        assert_eq!(KeyCode::enter().label(), "Enter");
        assert_eq!(KeyCode::esc().name(), "esc");
        assert_eq!(KeyCode::keypad_begin().name(), "keypad_begin");
        assert_eq!(KeyCode::enter(), KeyCode::enter());
    }

    #[test]
    fn modifier_flags_compose() {
        let shift = KeyModifiers {
            inner: CtKeyModifiers::SHIFT,
        };
        let ctrl = KeyModifiers {
            inner: CtKeyModifiers::CONTROL,
        };
        let both = KeyModifiers {
            inner: CtKeyModifiers::SHIFT | CtKeyModifiers::CONTROL,
        };

        assert_eq!(shift.__or__(&ctrl), both);
        assert!(both.contains(&shift));
        assert!(both.contains(&KeyModifiers::control()));
        assert!(!both.contains(&KeyModifiers::alt()));
        assert_eq!(both.bits(), 0b0000_0011);
        assert!(KeyModifiers::none().is_empty());

        let combined = KeyEventState::caps_lock().__or__(&KeyEventState::keypad());
        assert!(combined.contains(&KeyEventState::keypad()));
        assert!(!combined.contains(&KeyEventState::num_lock()));
        assert_eq!(combined.bits(), 0b0000_0011);

        let flags = KeyboardEnhancementFlags::disambiguate_escape_codes()
            .__or__(&KeyboardEnhancementFlags::report_event_types());
        assert!(flags.contains(&KeyboardEnhancementFlags::report_event_types()));
        assert!(!flags.contains(&KeyboardEnhancementFlags::report_alternate_keys()));
        assert_eq!(flags.bits(), 0b0000_0011);
        assert!(KeyboardEnhancementFlags::new().is_empty());
    }

    #[test]
    fn mouse_kind_carries_its_button() {
        let down = MouseEventKind::down(MouseButton::Left);
        assert_eq!(down.button(), Some(MouseButton::Left));
        assert_eq!(down.name(), "down");
        assert_eq!(MouseEventKind::scroll_up().button(), None);
        assert_eq!(MouseEventKind::scroll_up().name(), "scroll_up");

        let event = MouseEvent::new(down, 7, 9, Some(&KeyModifiers::alt()));
        assert_eq!(event.kind(), down);
        assert_eq!(event.column(), 7);
        assert_eq!(event.row(), 9);
        assert!(event.modifiers().contains(&KeyModifiers::alt()));
    }

    #[test]
    fn event_accessors_report_the_variant() {
        let resize = PyEvent::from_crossterm(CtEvent::Resize(120, 40));
        assert_eq!(resize.name(), "resize");
        assert_eq!(resize.as_resize_event(), Some((120, 40)));
        assert!(resize.as_key_event().is_none());
        assert!(resize.as_mouse_event().is_none());
        assert!(resize.as_paste_event().is_none());
        assert!(!resize.is_key_press());
        assert_eq!(resize.inner(), CtEvent::Resize(120, 40));

        let press = PyEvent::key(&KeyCode::char_key('q'), None, None, None);
        assert!(press.is_key_press());
        assert!(!press.is_key_release());
        assert_eq!(press.name(), "key");
        assert_eq!(press.as_key_press_event().expect("press").code, "q");
        assert!(press.as_key_release_event().is_none());

        let modified = PyEvent::key(
            &KeyCode::enter(),
            Some(&KeyModifiers::control()),
            Some(KeyEventKind::Repeat),
            Some(&KeyEventState::keypad()),
        );
        assert!(modified.is_key_repeat());
        let key = modified.as_key_repeat_event().expect("repeat");
        assert_eq!(key.code, "Enter");
        assert!(key.ctrl);
        assert!(!key.alt);
        assert!(!key.shift);

        let mouse = PyEvent::mouse(&MouseEvent::new(
            MouseEventKind::drag(MouseButton::Right),
            2,
            3,
            None,
        ));
        assert_eq!(mouse.name(), "mouse");
        let inner = mouse.as_mouse_event().expect("mouse");
        assert_eq!(inner.column(), 2);
        assert_eq!(inner.kind(), MouseEventKind::drag(MouseButton::Right));

        let paste = PyEvent::from_crossterm(CtEvent::Paste("hi".to_string()));
        assert_eq!(paste.as_paste_event(), Some("hi".to_string()));
        assert_eq!(paste.name(), "paste");

        assert_eq!(
            PyEvent::from_crossterm(CtEvent::FocusGained).name(),
            "focus_gained"
        );
        assert_eq!(
            PyEvent::from_crossterm(CtEvent::FocusLost).name(),
            "focus_lost"
        );
    }

    #[test]
    fn commands_are_constructible_and_render_reprs() {
        assert_eq!(EnableMouseCapture::new().__repr__(), "EnableMouseCapture()");
        assert_eq!(
            DisableBracketedPaste::new().__repr__(),
            "DisableBracketedPaste()"
        );
        assert_eq!(
            PopKeyboardEnhancementFlags::new().__repr__(),
            "PopKeyboardEnhancementFlags()"
        );

        let push = PushKeyboardEnhancementFlags::new(
            &KeyboardEnhancementFlags::disambiguate_escape_codes(),
        );
        assert!(push.__repr__().starts_with("PushKeyboardEnhancementFlags("));
    }
}
