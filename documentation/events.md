# Events and input

[Index](README.md) · [Behavior and limits](behavior.md)

## Module functions

- `poll(timeout_ms: int=0) -> bool` — Return `True` if an event is available within `timeout_ms` milliseconds.
- `read() -> Event` — Block until the next terminal event arrives and return it.
- `supports_keyboard_enhancement() -> bool` — Whether the terminal supports the keyboard enhancement (kitty) protocol.

## `KeyEvent`

A keyboard event from `Terminal.poll_event` or an `Event`'s key accessors.

**Behavior:** `code` is a string, not a `KeyCode` instance.

- `code: str` — read-only property. Key code as a string (e.g. `"a"`, `"Enter"`, `"Esc"`, `"Up"`, `"F1"`).
- `ctrl: bool` — read-only property. Whether Ctrl was held.
- `alt: bool` — read-only property. Whether Alt (Option on macOS) was held.
- `shift: bool` — read-only property. Whether Shift was held.
- `KeyEvent(code: KeyCode, modifiers: KeyModifiers | None=None)` — constructor
- `new_with_kind(code: KeyCode, modifiers: KeyModifiers, kind: KeyEventKind) -> KeyEvent` — static; Create a key event with an explicit kind (press/repeat/release).
- `new_with_kind_and_state(code: KeyCode, modifiers: KeyModifiers, kind: KeyEventKind, state: KeyEventState) -> KeyEvent` — static; Create a key event with an explicit kind and kitty-protocol state.
- `kind: str` — read-only property. The event kind as `"press"`, `"repeat"` or `"release"`.
- `kind_enum: KeyEventKind` — read-only property. The event kind as a `KeyEventKind`, alongside the legacy `kind` string.
- `state: KeyEventState` — read-only property. Extra kitty keyboard-protocol state flags.
- `key_code: KeyCode` — read-only property. The complete Crossterm key code, including media and modifier keys.
- `modifiers: KeyModifiers` — read-only property. All modifier flags, including Super, Hyper and Meta.
- `is_press() -> bool` — `True` for a key-press event.
- `is_release() -> bool` — `True` for a key-release event.
- `is_repeat() -> bool` — `True` for a key-repeat event.

## `Event`

A terminal event: focus change, key, mouse, paste or resize.

- `focus_gained() -> Event` — static; The terminal gained focus.
- `focus_lost() -> Event` — static; The terminal lost focus.
- `key(code: KeyCode, modifiers: KeyModifiers | None=None, kind: KeyEventKind | None=None, state: KeyEventState | None=None) -> Event` — static; A key event with the given code, modifiers, kind and state.
- `from_key_event(event: KeyEvent) -> Event` — static; Wrap an existing key event without losing its kind, state, or modifiers.
- `mouse(event: MouseEvent) -> Event` — static; A mouse event.
- `paste(text: str) -> Event` — static; A bracketed-paste event carrying the pasted text.
- `resize(columns: int, rows: int) -> Event` — static; A terminal resize event (`columns`, `rows`).
- `name: str` — read-only property. Stable snake_case variant name (`"focus_gained"`, `"key"`, …).
- `is_key_press() -> bool` — `True` for a key-press event (release/repeat and non-key events are `False`).
- `is_key_release() -> bool` — `True` for a key-release event.
- `is_key_repeat() -> bool` — `True` for a key-repeat event.
- `as_key_event() -> KeyEvent | None` — The `KeyEvent` when this is a key event, else `None`.
- `as_key_press_event() -> KeyEvent | None` — The `KeyEvent` when this is a key-press event, else `None`.
- `as_key_release_event() -> KeyEvent | None` — The `KeyEvent` when this is a key-release event, else `None`.
- `as_key_repeat_event() -> KeyEvent | None` — The `KeyEvent` when this is a key-repeat event, else `None`.
- `as_mouse_event() -> MouseEvent | None` — The `MouseEvent` when this is a mouse event, else `None`.
- `as_paste_event() -> str | None` — The pasted text when this is a paste event, else `None`.
- `as_resize_event() -> tuple[int, int] | None` — The `(columns, rows)` pair when this is a resize event, else `None`.

## `KeyCode`

A key code.

- `backspace() -> KeyCode` — static; Backspace key.
- `enter() -> KeyCode` — static; Enter (Return) key.
- `left() -> KeyCode` — static; Left arrow key.
- `right() -> KeyCode` — static; Right arrow key.
- `up() -> KeyCode` — static; Up arrow key.
- `down() -> KeyCode` — static; Down arrow key.
- `home() -> KeyCode` — static; Home key.
- `end() -> KeyCode` — static; End key.
- `page_up() -> KeyCode` — static; Page Up key.
- `page_down() -> KeyCode` — static; Page Down key.
- `tab() -> KeyCode` — static; Tab key.
- `back_tab() -> KeyCode` — static; Shift+Tab key.
- `delete() -> KeyCode` — static; Delete (forward delete) key.
- `insert() -> KeyCode` — static; Insert key.
- `f(n: int) -> KeyCode` — static; Function key `n`, e.g. `KeyCode.f(1)` is F1.
- `char(c: str) -> KeyCode` — static; A character key.
- `null() -> KeyCode` — static; Null key.
- `esc() -> KeyCode` — static; Escape key.
- `caps_lock() -> KeyCode` — static; Caps Lock key (kitty keyboard protocol only).
- `scroll_lock() -> KeyCode` — static; Scroll Lock key (kitty keyboard protocol only).
- `num_lock() -> KeyCode` — static; Num Lock key (kitty keyboard protocol only).
- `print_screen() -> KeyCode` — static; Print Screen key (kitty keyboard protocol only).
- `pause() -> KeyCode` — static; Pause key (kitty keyboard protocol only).
- `menu() -> KeyCode` — static; Menu key (kitty keyboard protocol only).
- `keypad_begin() -> KeyCode` — static; Keypad "Begin" key (kitty keyboard protocol only).
- `media(media: MediaKeyCode) -> KeyCode` — static; A media key (kitty keyboard protocol only).
- `modifier(modifier: ModifierKeyCode) -> KeyCode` — static; A modifier key (kitty keyboard protocol only).
- `is_function_key(n: int) -> bool` — `True` if this is the function key `n` (`KeyCode.f(1).is_function_key(1)`).
- `is_char(c: str) -> bool` — `True` if this is the character `c`.
- `as_char() -> str | None` — The character, or `None` when this is not a character key.
- `is_media_key(media: MediaKeyCode) -> bool` — `True` if this is the given media key.
- `is_modifier(modifier: ModifierKeyCode) -> bool` — `True` if this is the given modifier key.
- `function_key: int | None` — read-only property. Function-key number for F-keys, or `None`.
- `media_key: MediaKeyCode | None` — read-only property. Media-key code for media keys, or `None`.
- `modifier_key: ModifierKeyCode | None` — read-only property. Modifier-key code for modifier keys, or `None`.
- `name: str` — read-only property. Stable snake_case variant name (`"char"`, `"enter"`, `"f"`, …).
- `label: str` — read-only property. Human-readable, platform-independent label (`"Enter"`, `"F1"`, `"Left"`, …).

## `KeyModifiers`

Bitflags describing which modifier keys are held.

- `KeyModifiers()` — constructor
- `none() -> KeyModifiers` — static; No modifier keys held.
- `from_bits(bits: int) -> KeyModifiers | None` — static; Create flags from raw bits, returning `None` for unknown bits.
- `from_bits_retain(bits: int) -> KeyModifiers` — static; Create flags while preserving unknown bits.
- `from_bits_truncate(bits: int) -> KeyModifiers` — static; Create flags while discarding unknown bits.
- `shift() -> KeyModifiers` — static; Shift held.
- `control() -> KeyModifiers` — static; Control (Ctrl) held.
- `alt() -> KeyModifiers` — static; Alt (Option on macOS) held.
- `super() -> KeyModifiers` — static; Super (Command on macOS, Windows key on Windows) held.
- `hyper() -> KeyModifiers` — static; Hyper held (kitty keyboard protocol only).
- `meta() -> KeyModifiers` — static; Meta held (kitty keyboard protocol only).
- `contains(other: KeyModifiers) -> bool` — Test whether every flag set in `other` is also set in `self`.
- `intersects(other: KeyModifiers) -> bool` — Test whether any flag set in `other` is also set in `self`.
- `is_empty() -> bool` — `True` when no modifier key is held.
- `bits() -> int` — Raw bit representation (`SHIFT = 1`, `CONTROL = 2`, `ALT = 4`, …).
- `__or__(other: KeyModifiers, /) -> KeyModifiers` — Return self|value.
- `__and__(other: KeyModifiers, /) -> KeyModifiers` — Return self&value.
- `__xor__(other: KeyModifiers, /) -> KeyModifiers` — Return self^value.
- `__invert__() -> KeyModifiers` — ~self
- `__sub__(other: KeyModifiers, /) -> KeyModifiers` — Return self-value.
- `__ror__(other: KeyModifiers, /) -> KeyModifiers` — Return value|self.
- `__rand__(other: KeyModifiers, /) -> KeyModifiers` — Return value&self.
- `__rxor__(other: KeyModifiers, /) -> KeyModifiers` — Return value^self.
- `__rsub__(other: KeyModifiers, /) -> KeyModifiers` — Return value-self.

## `KeyEventKind`

The kind of a key event.

- `Press: KeyEventKind` — class attribute.
- `Repeat: KeyEventKind` — class attribute.
- `Release: KeyEventKind` — class attribute.

## `KeyEventState`

Extra state carried by a key event.

- `KeyEventState()` — constructor
- `none() -> KeyEventState` — static; No extra key state.
- `from_bits(bits: int) -> KeyEventState | None` — static; Create flags from raw bits, returning `None` for unknown bits.
- `from_bits_retain(bits: int) -> KeyEventState` — static; Create flags while preserving unknown bits.
- `from_bits_truncate(bits: int) -> KeyEventState` — static; Create flags while discarding unknown bits.
- `keypad() -> KeyEventState` — static; The key event originates from the keypad.
- `caps_lock() -> KeyEventState` — static; Caps Lock was enabled for this key event.
- `num_lock() -> KeyEventState` — static; Num Lock was enabled for this key event.
- `contains(other: KeyEventState) -> bool` — Test whether every flag set in `other` is also set in `self`.
- `intersects(other: KeyEventState) -> bool` — Test whether any flag set in `other` is also set in `self`.
- `is_empty() -> bool` — `True` when no extra state flag is set.
- `bits() -> int` — Raw bit representation (`KEYPAD = 1`, `CAPS_LOCK = 2`, `NUM_LOCK = 4`).
- `__or__(other: KeyEventState, /) -> KeyEventState` — Return self|value.
- `__and__(other: KeyEventState, /) -> KeyEventState` — Return self&value.
- `__xor__(other: KeyEventState, /) -> KeyEventState` — Return self^value.
- `__invert__() -> KeyEventState` — ~self
- `__sub__(other: KeyEventState, /) -> KeyEventState` — Return self-value.
- `__ror__(other: KeyEventState, /) -> KeyEventState` — Return value|self.
- `__rand__(other: KeyEventState, /) -> KeyEventState` — Return value&self.
- `__rxor__(other: KeyEventState, /) -> KeyEventState` — Return value^self.
- `__rsub__(other: KeyEventState, /) -> KeyEventState` — Return value-self.

## `MediaKeyCode`

A media key, carried by `KeyCode.media`.

- `Play: MediaKeyCode` — class attribute.
- `Pause: MediaKeyCode` — class attribute.
- `PlayPause: MediaKeyCode` — class attribute.
- `Reverse: MediaKeyCode` — class attribute.
- `Stop: MediaKeyCode` — class attribute.
- `FastForward: MediaKeyCode` — class attribute.
- `Rewind: MediaKeyCode` — class attribute.
- `TrackNext: MediaKeyCode` — class attribute.
- `TrackPrevious: MediaKeyCode` — class attribute.
- `Record: MediaKeyCode` — class attribute.
- `LowerVolume: MediaKeyCode` — class attribute.
- `RaiseVolume: MediaKeyCode` — class attribute.
- `MuteVolume: MediaKeyCode` — class attribute.

## `ModifierKeyCode`

A modifier key, carried by `KeyCode.modifier`.

- `LeftShift: ModifierKeyCode` — class attribute.
- `LeftControl: ModifierKeyCode` — class attribute.
- `LeftAlt: ModifierKeyCode` — class attribute.
- `LeftSuper: ModifierKeyCode` — class attribute.
- `LeftHyper: ModifierKeyCode` — class attribute.
- `LeftMeta: ModifierKeyCode` — class attribute.
- `RightShift: ModifierKeyCode` — class attribute.
- `RightControl: ModifierKeyCode` — class attribute.
- `RightAlt: ModifierKeyCode` — class attribute.
- `RightSuper: ModifierKeyCode` — class attribute.
- `RightHyper: ModifierKeyCode` — class attribute.
- `RightMeta: ModifierKeyCode` — class attribute.
- `IsoLevel3Shift: ModifierKeyCode` — class attribute.
- `IsoLevel5Shift: ModifierKeyCode` — class attribute.

## `MouseButton`

A mouse button.

- `Left: MouseButton` — class attribute.
- `Right: MouseButton` — class attribute.
- `Middle: MouseButton` — class attribute.

## `MouseEventKind`

The kind of a mouse event.

- `down(button: MouseButton) -> MouseEventKind` — static; A mouse button was pressed.
- `up(button: MouseButton) -> MouseEventKind` — static; A mouse button was released.
- `drag(button: MouseButton) -> MouseEventKind` — static; The mouse moved while `button` was held.
- `moved() -> MouseEventKind` — static; The mouse moved with no button held.
- `scroll_down() -> MouseEventKind` — static; The wheel scrolled down (towards the user).
- `scroll_up() -> MouseEventKind` — static; The wheel scrolled up (away from the user).
- `scroll_left() -> MouseEventKind` — static; The wheel scrolled left.
- `scroll_right() -> MouseEventKind` — static; The wheel scrolled right.
- `button: MouseButton | None` — read-only property. The button for down/up/drag events, or `None` for moves and scrolls.
- `name: str` — read-only property. Stable snake_case variant name (`"down"`, `"scroll_up"`, …).

## `MouseEvent`

A mouse event: what happened, where, and which modifiers were held.

- `MouseEvent(kind: MouseEventKind, column: int, row: int, modifiers: KeyModifiers | None=None)` — constructor
- `kind: MouseEventKind` — read-only property. What happened (press, release, drag, move or scroll).
- `column: int` — read-only property. Zero-based column the event occurred on.
- `row: int` — read-only property. Zero-based row the event occurred on.
- `modifiers: KeyModifiers` — read-only property. Modifier keys held while the event occurred.

## `KeyboardEnhancementFlags`

Kitty keyboard-protocol enhancement flags.

- `KeyboardEnhancementFlags()` — constructor
- `none() -> KeyboardEnhancementFlags` — static; No flags.
- `from_bits(bits: int) -> KeyboardEnhancementFlags | None` — static; Create flags from raw bits, returning `None` for unknown bits.
- `from_bits_retain(bits: int) -> KeyboardEnhancementFlags` — static; Create flags while preserving unknown bits.
- `from_bits_truncate(bits: int) -> KeyboardEnhancementFlags` — static; Create flags while discarding unknown bits.
- `disambiguate_escape_codes() -> KeyboardEnhancementFlags` — static; Report Escape and modified keys using CSI-u sequences.
- `report_event_types() -> KeyboardEnhancementFlags` — static; Report repeat and release events with their own `KeyEventKind`.
- `report_alternate_keys() -> KeyboardEnhancementFlags` — static; Report alternate keycodes in addition to the base keycode.
- `report_all_keys_as_escape_codes() -> KeyboardEnhancementFlags` — static; Report every key as a CSI-u sequence (needed for plain-text repeats).
- `contains(other: KeyboardEnhancementFlags) -> bool` — Test whether every flag set in `other` is also set in `self`.
- `intersects(other: KeyboardEnhancementFlags) -> bool` — Test whether any flag in `other` is also set.
- `is_empty() -> bool` — `True` when no flag is set.
- `bits() -> int` — Raw bit representation.
- `__or__(other: KeyboardEnhancementFlags, /) -> KeyboardEnhancementFlags` — Return self|value.
- `__and__(other: KeyboardEnhancementFlags, /) -> KeyboardEnhancementFlags` — Return self&value.
- `__xor__(other: KeyboardEnhancementFlags, /) -> KeyboardEnhancementFlags` — Return self^value.
- `__invert__() -> KeyboardEnhancementFlags` — ~self
- `__sub__(other: KeyboardEnhancementFlags, /) -> KeyboardEnhancementFlags` — Return self-value.
- `__ror__(other: KeyboardEnhancementFlags, /) -> KeyboardEnhancementFlags` — Return value|self.
- `__rand__(other: KeyboardEnhancementFlags, /) -> KeyboardEnhancementFlags` — Return value&self.
- `__rxor__(other: KeyboardEnhancementFlags, /) -> KeyboardEnhancementFlags` — Return value^self.
- `__rsub__(other: KeyboardEnhancementFlags, /) -> KeyboardEnhancementFlags` — Return value-self.

## `EventStream`

A synchronous and asynchronous iterator over terminal events.

**Behavior:** Use only one Crossterm event reader at a time.

- `EventStream()` — constructor
- `next_event(timeout_ms: int | None=None) -> Event | None` — Return the next event, or `None` when `timeout_ms` elapses first.
- `__iter__() -> EventStream` — Implement iter(self).
- `__next__() -> Event` — Implement next(self).
- `__aiter__() -> AsyncIterator[Event]` — Return an awaitable, that resolves in asynchronous iterator.
