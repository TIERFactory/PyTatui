# Shared behavior and limits

[Index](README.md)

## Rendering and state

- A `Frame` is valid only inside its callback; retaining it after the callback
  raises `RuntimeError` on use. Draw the complete UI each frame.
- Built-in stateful pairs are `List`/`ListState`, `Table`/`TableState`, and
  `Scrollbar`/`ScrollbarState`. Keep state separately across frames.
- Custom widgets implement `render(area, buffer)`; custom stateful widgets
  implement `render(area, buffer, state)`. Their buffer is a detached copy,
  committed only when rendering succeeds and its area is unchanged. Mutations
  to the Python state object are **not** rolled back on failure.
- Many widget and style builders return new objects; do not assume a method
  mutates its receiver. State-navigation methods and explicit buffer edits
  generally mutate. Check the type's behavior and return type.
- `Terminal.draw` propagates callback exceptions after a frame may be flushed.
  `Terminal.try_draw` discards the failing callback's buffer changes. This does
  not roll back arbitrary Python state.
- `Frame.buffer_mut`, `Terminal.current_buffer_mut`, backend snapshots, and
  cells retrieved from a `Buffer` are detached copies. Use the corresponding
  `set_*` or `edit_*` method to commit changes.
- `Terminal.with_backend` owns a copy of the supplied `TestBackend`; inspect
  `terminal.backend()` or update it through `terminal.edit_backend(...)`.
  Headless backends do not read terminal input.

## Terminal and input

- Real terminal operations require an appropriate TTY. `Terminal` is
  thread-affine; create and use it on one thread. `AsyncTerminal` keeps native
  calls on the event-loop thread and must be active for its operations.
- `poll_event` and `events` are legacy **key-press-only** APIs. Use
  `poll_events`, `read_event`, or `event_stream` for all supported event types.
  `KeyEvent.code` is a string. Use only one Crossterm event reader at a time.
- `managed_input_modes` is a context manager nested inside an active terminal.
  It disables the modes it enabled; it cannot detect modes enabled elsewhere.
  Avoid overlapping guards or manual commands for the same mode.
- Command-object `execute()` writes to stdout and flushes; `queue()` writes
  without explicitly flushing. Module-level `execute` and `queue` target a
  supplied Python writer and emit ANSI sequences. Clipboard commands send an
  OSC 52 request; they cannot guarantee the terminal host updates its clipboard.
- Terminal restoration failures propagate when there is no active application
  exception. When an application exception is already active, secondary cleanup
  failures are reported without replacing it.

## Text, widgets, and canvas

- `Span.width`, `Line.width`, and `Text.width` use upstream Unicode
  string-width semantics. `rendered_width` measures non-control buffer cells.
  Actual terminal glyph widths can still vary.
- Most one-line widget fields reject multi-line `Text`. `Gauge.label` and
  `Tabs.divider` accept at most one styled span; `Table.highlight_symbol`
  accepts multi-line `Text`.
- `Shadow.custom` and `Shadow.new` accept the built-in `Dimmed` effect, not an
  arbitrary Python cell-effect callback. Preset and symbol shadows are available.
- Canvas and calendar callbacks run during rendering and their exceptions
  propagate. `Canvas.draw` and its imperative drawing helpers mutate the canvas;
  canvas configuration builders return copies.
- `Color.from_hsl` uses saturation/lightness in 0–1; `Color.from_hsluv` uses
  0–100. Both use degrees for hue, wrap hue, and clamp saturation/lightness.
  `Color.from_str`/`parse` accept named colors, decimal indexes, `#RRGGBB`,
  `#RGB`, `indexed:<n>`, and `rgb:<r>,<g>,<b>`; invalid text raises
  `ParseColorError`.

## Errors and platform scope

- `PytatuiError` is the base for the library's domain-specific exception
  classes. Argument and range validation can also raise built-in exceptions
  such as `TypeError`, `ValueError`, `OverflowError`, and `IndexError`.
  Callback exceptions propagate.
- Python `int` annotations do not imply unlimited native ranges: individual
  Rust bindings may require unsigned or fixed-width values. Invalid dimensions,
  indices, dates, or ratios can fail validation; check the relevant API and
  tests when working at a boundary.
- The real terminal backend is Crossterm. Termion, Termwiz, and Termina
  backends, Rust macros, serde support, and unstable widget-reference APIs are
  not exposed. Terminal capabilities vary by host and OS.
- The 1.0.0 PyPI release includes Windows, macOS, and Linux wheels, but no
  Android/Termux wheel. Android source builds have not been verified here.
