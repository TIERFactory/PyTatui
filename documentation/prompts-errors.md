# Prompts and errors

[Index](README.md) · [Behavior and limits](behavior.md)

## Module functions

- `prompt_text(label: str) -> str | None` — Run a blocking text prompt and return the user's input.
- `prompt_password(label: str) -> str | None` — Run a blocking password prompt and return the user's input.

## `TextPrompt`

A single-line text input prompt widget.

- `TextPrompt(label: str, render_style: TextRenderStyle | None=None)` — constructor
- `with_render_style(style: TextRenderStyle) -> TextPrompt` — Return a new `TextPrompt` with the given render style (builder).

## `PasswordPrompt`

A password input prompt — identical to `TextPrompt` but always masks input.

- `PasswordPrompt(label: str)` — constructor

## `TextState`

Mutable state owned by a `TextPrompt` or `PasswordPrompt`.

- `TextState(initial: str='')` — constructor
- `focus() -> None` — Give keyboard focus to this prompt.
- `blur() -> None` — Remove keyboard focus from this prompt.
- `is_focused: bool` — read-only property. Whether this prompt currently holds focus.
- `value() -> str` — Return the current text buffer as a `str`.
- `set_value(v: str) -> None` — Replace the text buffer with `v`; cursor moves to end.
- `clear_input() -> None` — Erase the input buffer and reset cursor to 0.
- `cursor_pos: int` — read-only property. Current cursor position as a 0-based character index.
- `status: PromptStatus` — read-only property. The current `PromptStatus`.
- `is_pending() -> bool` — `True` while the prompt is still waiting for input.
- `is_complete() -> bool` — `True` after the user pressed Enter.
- `is_aborted() -> bool` — `True` after the user pressed Esc or Ctrl+C.
- `reset_status() -> None` — Reset the status to `Pending` without clearing the input buffer.
- `reset() -> None` — Clear the input buffer and reset status to `Pending`.
- `handle_key(ev: object) -> bool` — Handle a key event using readline-style bindings.

## `TextRenderStyle`

Controls how input characters are displayed inside a `TextPrompt`.

- `Normal: TextRenderStyle` — class attribute.
- `Password: TextRenderStyle` — class attribute.
- `Invisible: TextRenderStyle` — class attribute.

## `PromptStatus`

Current lifecycle status of a prompt.

- `Pending: PromptStatus` — class attribute.
- `Complete: PromptStatus` — class attribute.
- `Aborted: PromptStatus` — class attribute.

## `PytatuiError`

Base class for all pytatui errors.

## `BackendError`

Raised when the terminal backend encounters an I/O or init error.

## `LayoutError`

Raised when layout constraints cannot be satisfied.

## `RenderError`

Raised when a render/draw cycle fails.

## `AsyncError`

Raised for async runtime or callback bridging failures.

## `StyleError`

Raised when an invalid style value is provided.

## `ParseColorError`

Raised when a string cannot be parsed as a color.
