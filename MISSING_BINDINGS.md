# PyTatui binding status

This is the current status of the bindings in this working tree, not a claim
that every upstream Rust item has a one-to-one Python equivalent. PyTatui
targets Ratatui **0.30.2** and Crossterm **0.29** with Python 3.10 or newer.
The old inventory mixed an obsolete “362 missing” count with a contradictory
“everything implemented” claim; neither should be used as a coverage metric.

See `python/pytatui/_pytatui.pyi` for Python signatures, `Docs.md` for usage,
and `tests/python/` for executable examples. This ledger records the meaningful
remaining gaps and adaptations found during integration; it is not an
exhaustive per-method proof of upstream parity.

## Available functionality

| Area | Python-facing coverage |
| --- | --- |
| Widgets | Ratatui's main widgets and states, including blocks, lists, tables, charts, gauges, tabs, sparklines, scrollbars, logos, shadows, and calendars. Many labels and titles accept styled `Span`, `Line`, or `Text`, subject to the restrictions below. |
| Canvas and charts | Built-in shapes, composable maps, rich labels, chart axes/datasets, and Python canvas-shape/paint callbacks. |
| Calendar | Date validation, editable and enumerable event stores, live store-backed calendars, and callable or `get_style(date)` stylers. A store is snapshotted once per render. |
| Layout and text | Rectangles, constraints, layouts, margins, signed spacing, lazy row/column/position iterators, styled text and editing helpers. |
| Buffers and styles | Buffer and cell access, detached-cell editing, diffs, modifiers, colors, palettes, symbols, and underline color. |
| Terminal and backend | Crossterm terminal operations, frame and buffer editing, direct text rendering, Python widget protocols, `CompletedFrame`, and headless rendering through `TestBackend`. |
| Crossterm | Key, mouse, resize, focus and paste events; terminal/cursor/style/input-mode commands; ANSI serialization and writer helpers; OSC 52 clipboard commands; sync and asyncio event adapters. |
| Application helpers | Synchronous and asyncio app loops, prompts, and bootstrap helpers. Existing key-only event helpers remain available; full-event alternatives are also exposed. |

For persistent headless rendering, `Terminal.with_backend(TestBackend(w, h))`
owns a **copy** of the supplied backend. Inspect it with `terminal.backend()`
or edit it with `terminal.edit_backend(...)`. `TestBackend.draw(...)` is a
convenient single-frame operation; use the persistent terminal when frame
counts, diffs, or viewport state must persist across draws.

## Remaining gaps and limitations

| Area | Current limitation |
| --- | --- |
| Custom shadows | `Shadow.custom()` / `Shadow.new()` accept the built-in `Dimmed` effect, not arbitrary Python `CellEffect` callbacks. Preset shadows and `Shadow.symbol()` work. |
| Custom backends | `Terminal.with_backend` accepts `TestBackend`, not an arbitrary Python backend. The real terminal uses Crossterm; `CrosstermBackend` writes to stdout and does not expose Rust writer borrow handles. |
| Buffer and frame borrowing | `Frame.buffer_mut()`, `Terminal.current_buffer_mut()`, backend snapshots, and `Buffer.cell_mut()` / `get_mut()` return detached copies. Commit changes with the corresponding `set_*` or `edit_*` method. These copies add overhead. A `Frame` expires at the end of its callback. |
| Rich text | `Gauge.label()` and `Tabs.divider()` accept at most one styled span. Other one-line widget fields reject multi-line `Text`; `Table.highlight_symbol()` also supports multi-line `Text`. Canvas/chart labels currently accept `str`, `Span`, or `Line`, not multi-line `Text`. |
| Callback lifetimes | Canvas and calendar callbacks are held strongly, and their references are visible to Python's cycle collector. Callback exceptions propagate; `Terminal.draw()` can still flush a partially rendered frame. Use `try_draw()` when failed callback buffer edits should be discarded. Python widget state mutations are not rolled back. |
| Input and async | `EventStream` and `AsyncTerminal` async methods poll without blocking the event-loop thread; they are not Crossterm's native `event-stream` feature. Use only one event reader at a time, as required by Crossterm. The legacy `poll_event()` and `events()` helpers return key presses only; use `poll_events()`, `read_event()`, `event_stream()`, or `on_event` for all event types. Headless terminals do not read terminal input. |
| Unicode width | `Span.width()`, `Line.width()`, and `Text.width()` retain upstream Unicode string-width semantics; `rendered_width()` measures non-control buffer cells. Auto-sized `Buffer.with_lines()` and `TestBackend.with_lines()` use rendered cells. Direct `Line`/`Text` widget rendering uses cell-aware layout, but built-in widget titles and labels may still use Ratatui's upstream line layout; control characters and actual terminal glyph widths need extra care. |
| Platform capabilities | Real terminal, mouse, clipboard, keyboard enhancements, ANSI sequences, and pixel dimensions depend on the host terminal and OS. OSC 52 copy commands are requests, not confirmation that a clipboard changed. Python-writer `queue()` / `execute()` emit ANSI; they do not provide the Windows legacy-console command fallback. |
| Static declarations | Strict mypy, allowlisted `stubtest`, and runtime export/signature checks cover the declarations. The allowlist accounts for PyO3 class and constructor metadata and is not a proof of every type or behavior. |

### Date and rendering behavior

* `CalendarDate.today()` and `CalendarEventStore.add_today()` retain their
  existing UTC behavior. `CalendarDate.today_local()` and `add_today_local()`
  use the local date, falling back to UTC if the offset is unavailable.
  `CalendarEventStore.today()` / `today_highlighted()` use the local date as
  upstream does; `today_utc()` is explicit.
* `Terminal.draw()` and `AsyncTerminal.draw()` return a detached
  `CompletedFrame`; they previously returned `None`. `Buffer.set_span()` now
  returns the end coordinate, and `BufferCell.set_*` methods return the cell.
* Empty layouts produce no areas, and `Line.from_string()` normalizes newlines.
  BarChart's default width/group gap and Table's default highlight spacing now
  follow upstream. Gauge ratios remain clamped for compatibility; NaN is rejected.
* Auto-sized test backends and their line assertions use buffer cell widths.
  Unrepresentable dimensions now raise `ValueError` rather than wrapping.
* `managed_input_modes()` is opt-in and must be nested inside an active terminal.
  It does not detect modes enabled elsewhere. Terminal and prompt raw-mode
  ownership is a snapshot of Crossterm's state, not coordination between
  overlapping contexts. On Unix Crossterm tracks only its own raw-mode calls;
  module-level `restore()` remains unconditional.
* Cleanup failures now propagate after successful `run()` and async
  applications; if an application exception is already active, cleanup failures
  are reported without replacing it. Retain the terminal object to retry a
  failed `Terminal.restore()` or `AsyncTerminal.restore()`.

## Deliberate exclusions and Cargo features

* Ratatui is built with `crossterm_0_29`, `widget-calendar`, and
  `underline-color`, with its default features disabled. Palette values and
  color helpers exposed by PyTatui include local Python-oriented adaptations.
* Termion, Termwiz, and Termina backends and their conversion traits are
  intentionally unsupported. The Ratatui Rust macros, serde support, layout
  cache, unstable widget-reference APIs, and scrolling-region features are not
  enabled. Python constructors/builders cover common macro use cases.
* Rust traits, macros, generic conversions, borrowed references, and internal
  rendering machinery are not bound literally. Practical widget, canvas-shape,
  date-styler, buffer, and command behavior is adapted to Python instead.

## Verification

* Windows x86-64: the locked Rust suite passed 45 tests. Installed release
  wheels passed 400 Python tests on each of Python 3.10, 3.12, and 3.14,
  including Windows ConPTY tests; 34 POSIX-only tests were skipped per run.
* Linux x86-64 under WSL, Python 3.12: the installed release wheel passed 423
  tests, including POSIX PTY tests; 11 Windows-only tests were skipped.
* `cargo fmt --all -- --check`, locked Clippy with warnings denied, a locked
  all-targets Rust 1.88 check, full-repository Ruff, strict mypy, allowlisted
  `stubtest`, and actionlint passed. A wheel built from the generated source
  distribution passed a Windows headless, Unicode, callback-GC, and import smoke.
  `ruff format --check .` still reports 15 files in the Windows checkout,
  including pre-existing formatting differences and mixed line endings.
* The first hosted workflow built all eight wheel targets. Linux and Windows
  checks, including ARM64 and musl smoke tests, passed; macOS Python checks
  failed and must pass before release. Other terminals and all possible
  Unicode/widget combinations remain unverified. These results are not a
  security audit or proof of every upstream API.
