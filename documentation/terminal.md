# Terminal and backends

[Index](README.md) · [Behavior and limits](behavior.md)

## Module functions

- `init() -> Terminal` — Initialize a terminal with raw mode and the alternate screen.
- `init_with_options(options: TerminalOptions) -> Terminal` — Initialize a terminal with explicit `TerminalOptions`.
- `try_init() -> Terminal` — Error-checked variant of `init` (upstream `ratatui::try_init`).
- `try_init_with_options(options: TerminalOptions) -> Terminal` — Error-checked variant of `init_with_options` (upstream `ratatui::try_init_with_options`).
- `restore() -> None` — Restore the terminal to its original state.
- `try_restore() -> None` — Restore the terminal to its original state, raising on failure.
- `run(app: Callable[[Terminal], object]) -> object` — Initialize a terminal, run `app(terminal)`, then restore the terminal.
- `run_app(ui_fn: Callable[[Frame], None], *, fps: float=30.0, on_key: Callable[[KeyEvent], bool] | None=None, on_event: Callable[[Event], bool] | None=None) -> None` — `ui_fn` renders each frame. `on_key` receives key presses; `on_event` receives all events. Return `True` from a handler to stop. `fps=0` raises `ZeroDivisionError`.
- `async run_app_async(ui_fn: Callable[[Frame], None], *, fps: float=30.0, on_key: Callable[[KeyEvent], bool] | None=None, on_event: Callable[[Event], bool] | None=None) -> None` — Async counterpart of `run_app`; handlers return `True` to stop. `ui_fn` is synchronous and runs on the event-loop thread.
- `managed_input_modes(*, mouse: bool=False, bracketed_paste: bool=False, focus: bool=False, keyboard_flags: KeyboardEnhancementFlags | None=None) -> Iterator[None]` — Returns a context manager, despite the generator annotation. Use inside an active terminal; it disables the modes it enabled on exit. Do not overlap guards.
- `cursor_position() -> tuple[int, int]` — Query the cursor position as a `(column, row)` tuple.
- `terminal_size() -> tuple[int, int]` — Return the terminal size as a `(columns, rows)` tuple.
- `window_size() -> tuple[int, int, int, int]` — Return the window size as `(columns, rows, width_px, height_px)`.
- `enable_raw_mode() -> None` — Enable raw mode on the terminal.
- `disable_raw_mode() -> None` — Disable raw mode on the terminal.
- `is_raw_mode_enabled() -> bool` — Whether the terminal is currently in raw mode.
- `is_tty() -> bool` — Whether stdout is attached to a terminal.

## `Terminal`

The terminal driver.

**Behavior:** Thread-affine: create and use on the same thread. A real terminal needs a TTY. `with_backend` copies the supplied `TestBackend`; inspect or edit the terminal's own backend. `draw` can flush partial output when a callback fails; `try_draw` discards failed callback buffer edits.

- `Terminal(inline_height: int | None=None)` — constructor
- `__enter__() -> Terminal`
- `__exit__(_exc_type: type[BaseException] | None, _exc_val: BaseException | None, _exc_tb: TracebackType | None) -> bool`
- `restore() -> None` — Restore the terminal, disabling raw mode only if this driver enabled it.
- `draw(draw_fn: Callable[[Frame], object]) -> CompletedFrame` — Render a frame and return its snapshot. A callback error propagates after partially rendered output can be flushed.
- `poll_event(timeout_ms: int=0) -> KeyEvent | None` — Poll for a key press only; other event types are not returned.
- `area() -> Rect` — The current terminal area.
- `clear() -> None` — Clear the terminal display.
- `hide_cursor() -> None` — Hide the terminal cursor.
- `show_cursor() -> None` — Show the terminal cursor.
- `with_options(options: TerminalOptions) -> Terminal` — static; Create a terminal driver with explicit `TerminalOptions`.
- `with_backend(backend: TestBackend, options: TerminalOptions | None=None) -> Terminal` — static; Create an immediately active terminal owning a copy of a `TestBackend`.
- `try_draw(draw_fn: Callable[[Frame], None]) -> CompletedFrame` — Render a frame and return its snapshot; discard callback buffer edits if the callback fails.
- `insert_before(height: int, draw_fn: Callable[[Buffer], None]) -> None` — Insert `height` lines above an inline viewport.
- `backend() -> TestBackend` — Return a detached snapshot of this terminal's `TestBackend`.
- `edit_backend(callback: Callable[[TestBackend], object]) -> None` — Call `callback(backend)` on a test-backend copy, committing on success.
- `get_frame(callback: Callable[[Frame], object]) -> None` — Render into a short-lived manual frame without presenting it.
- `current_buffer_mut() -> Buffer` — Return a detached buffer copy; commit with `set_current_buffer` or `edit_current_buffer`.
- `set_current_buffer(buffer: Buffer) -> None` — Replace the current buffer with a copy of the same area.
- `edit_current_buffer(callback: Callable[[Buffer], object]) -> None` — Edit a detached current-buffer copy, committing only on success.
- `flush() -> None` — Send the current buffer diff to the backend without swapping buffers.
- `swap_buffers() -> None` — Clear the inactive buffer and make it the next current buffer.
- `flush_backend() -> None` — Flush the backend's buffered output (distinct from `Terminal.flush`).
- `apply_buffer() -> CompletedFrame` — Present the current buffer, hiding the cursor and returning a snapshot.
- `apply_buffer_with_cursor(position: Position | None=None) -> CompletedFrame` — Present the current buffer, optionally showing the cursor at `position`.
- `autoresize() -> None` — Recompute fullscreen or inline viewport dimensions if the backend changed.
- `size() -> Size` — The size of the underlying terminal (columns/rows).
- `window_size() -> WindowSize` — The backend window size in cells and pixels.
- `resize(area: Rect) -> None` — Resize ratatui's viewport to `area`.
- `get_cursor_position() -> Position` — Query the current cursor position from the backend.
- `get_cursor() -> tuple[int, int]` — Deprecated tuple-returning alias of `get_cursor_position`.
- `set_cursor_position(position: Position) -> None` — Move the cursor to `position` without changing its visibility.
- `set_cursor(x: int, y: int) -> None` — Deprecated `(x, y)` alias of `set_cursor_position`.
- `poll_events(timeout_ms: int=0) -> list[Event]` — Poll and return all pending event types.
- `read_event() -> Event` — Block until the next terminal event arrives and return it.

## `Frame`

A single render frame, valid only inside the `draw` callback.

**Behavior:** Valid only during its draw callback. Built-in stateful pairs are `List`/`ListState`, `Table`/`TableState`, and `Scrollbar`/`ScrollbarState`. Custom widgets implement `render(area, buffer)` or `render(area, buffer, state)`.

- `area: Rect` — read-only property. The full terminal area available for this frame.
- `buffer_mut() -> Buffer` — Return a detached buffer copy; commit with `set_buffer` or `edit_buffer`.
- `set_buffer(buffer: Buffer) -> None` — Replace the current buffer with a copy having the same area.
- `edit_buffer(callback: Callable[[Buffer], object]) -> None` — Call `callback(buffer)` on a copy and commit it only on success.
- `render_widget(widget: object, area: Rect) -> None` — Render a built-in widget, text value, or Python `render(area, buffer)` widget.
- `render_stateful_list(widget: List, area: Rect, state: ListState) -> None` — Render a `List` with mutable selection state.
- `render_stateful_table(widget: Table, area: Rect, state: TableState) -> None` — Render a `Table` with mutable selection state.
- `render_stateful_scrollbar(widget: Scrollbar, area: Rect, state: ScrollbarState) -> None` — Render a `Scrollbar` with its scroll state.
- `render_text_prompt(prompt: TextPrompt, area: Rect, state: TextState) -> None` — Render a `TextPrompt` with the given `TextState`.
- `render_password_prompt(prompt: PasswordPrompt, area: Rect, state: TextState) -> None` — Render a `PasswordPrompt` with the given `TextState`.
- `size() -> Rect` — The full terminal area available for this frame.
- `count() -> int` — The frame count: how many frames have been rendered before this one.
- `render_stateful_widget(widget: object, area: Rect, state: object) -> None` — Render any of the supported stateful widgets with its state object.
- `set_cursor_position(position: Position) -> None` — After this frame, show the cursor at `position`.
- `set_cursor(x: int, y: int) -> None` — After this frame, show the cursor at `(x, y)`.

## `CompletedFrame`

The state of the terminal after the last successful draw.

- `area: Rect` — read-only property. The area of the completed frame.
- `buffer: Buffer` — read-only property. A copy of the buffer that was rendered.
- `count: int` — read-only property. The frame's sequence number (zero for the first frame).

## `TerminalOptions`

Options for `Terminal.with_options`.

- `TerminalOptions(viewport: Viewport | None=None)` — constructor
- `viewport: Viewport` — read-only property. The configured viewport.
- `with_viewport(viewport: Viewport) -> TerminalOptions` — Return a copy of these options with the viewport replaced.

## `Viewport`

The area of the terminal that ratatui draws into.

- `Fullscreen: Viewport` — class attribute.
- `Inline(height: int) -> Viewport` — static; An inline viewport `height` lines tall.
- `Fixed(area: Rect) -> Viewport` — static; A fixed viewport covering `area` in terminal coordinates.
- `fullscreen() -> Viewport` — static; The fullscreen viewport (snake_case alias of `Viewport.Fullscreen`).
- `inline(height: int) -> Viewport` — static; An inline viewport (snake_case alias of `Viewport.Inline`).
- `fixed(area: Rect) -> Viewport` — static; A fixed viewport (snake_case alias of `Viewport.Fixed`).
- `name: str` — read-only property. Stable snake_case variant name (`"fullscreen"`, `"inline"` or `"fixed"`).
- `height: int | None` — read-only property. The inline height, or `None` for fullscreen/fixed viewports.
- `area: Rect | None` — read-only property. The fixed area, or `None` for fullscreen/inline viewports.

## `DefaultTerminal`

Alias of `Terminal`.

## `TestBackend`

An in-memory backend for headless rendering assertions.

**Behavior:** In-memory backend; `draw` is a single-frame helper. For persistent frame state, use `Terminal.with_backend` and inspect its own backend copy.

- `TestBackend(width: int, height: int)` — constructor
- `with_lines(lines: object) -> TestBackend` — static; Create a `TestBackend` sized from an iterable of lines.
- `buffer: Buffer` — read-only property. A copy of the backend's screen buffer.
- `scrollback: Buffer` — read-only property. A copy of the backend's scrollback buffer.
- `cursor_visible: bool` — read-only property. Whether the cursor is currently visible.
- `cursor_position: Position` — read-only property. The current cursor position.
- `resize(width: int, height: int) -> None` — Resize the screen buffer to `width` × `height` cells.
- `clear() -> None` — Clear the screen buffer.
- `clear_region(clear_type: BackendClearType) -> None` — Clear a region relative to the current cursor.
- `append_lines(count: int) -> None` — Append line breaks, scrolling into the scrollback when necessary.
- `draw_cells(cells: list[tuple[int, int, BufferCell]]) -> None` — Write a sequence of `(x, y, BufferCell)` updates to the screen.
- `size() -> Size` — The backend size in columns and rows.
- `window_size() -> WindowSize` — The backend window size in cells and simulated pixels.
- `hide_cursor() -> None` — Hide the cursor.
- `show_cursor() -> None` — Show the cursor.
- `query_cursor_position() -> Position` — Query the cursor position.
- `get_cursor() -> tuple[int, int]` — Deprecated tuple-returning alias of `get_cursor_position`.
- `set_cursor_position(position: Position) -> None` — Move the cursor without changing its visibility.
- `set_cursor(x: int, y: int) -> None` — Deprecated `(x, y)` alias of `set_cursor_position`.
- `flush() -> None` — Flush backend output (a no-op for the in-memory backend).
- `draw(draw_fn: Callable[[Frame], None]) -> None` — Render one complete frame in memory using the same callback as Terminal.draw.
- `to_string() -> str` — The screen contents as plain, escape-free text (one line per row).
- `assert_buffer(expected: Buffer) -> None` — Assert that the screen buffer equals `expected`.
- `assert_buffer_lines(lines: object) -> None` — Assert that the screen buffer equals the given lines.
- `assert_scrollback(expected: Buffer) -> None` — Assert that the scrollback buffer equals `expected`.
- `assert_scrollback_lines(lines: object) -> None` — Assert that the scrollback buffer equals the given lines.
- `assert_scrollback_empty() -> None` — Assert that the scrollback buffer is empty.
- `assert_cursor_position(position: Position) -> None` — Assert that the cursor is at `position`.

## `CrosstermBackend`

The crossterm backend writing to stdout.

- `CrosstermBackend()` — constructor
- `size() -> Size` — The terminal size in columns/rows.
- `window_size() -> WindowSize` — The terminal window size in characters and pixels.
- `clear() -> None` — Clear the visible display area.
- `clear_region(clear_type: BackendClearType) -> None` — Clear the region described by `clear_type`.
- `append_lines(count: int) -> None` — Append line breaks at the current cursor position.
- `draw_cells(cells: list[tuple[int, int, BufferCell]]) -> None` — Write a sequence of `(x, y, BufferCell)` updates.
- `hide_cursor() -> None` — Hide the cursor.
- `show_cursor() -> None` — Show the cursor.
- `get_cursor_position() -> Position` — Read the cursor position.
- `get_cursor() -> tuple[int, int]` — Deprecated tuple-returning alias of `get_cursor_position`.
- `set_cursor_position(position: Position) -> None` — Move the cursor to `position`.
- `set_cursor(x: int, y: int) -> None` — Deprecated `(x, y)` alias of `set_cursor_position`.
- `flush() -> None` — Flush buffered backend output.

## `WindowSize`

The terminal window size in characters and pixels.

- `WindowSize(width: int, height: int, pixel_width: int=0, pixel_height: int=0)` — constructor
- `width: int` — read-only property. Width in character columns.
- `height: int` — read-only property. Height in character rows.
- `columns: int` — read-only property. Width in character columns (alias of `width`).
- `rows: int` — read-only property. Height in character rows (alias of `height`).
- `columns_rows: Size` — read-only property. The character-cell size (`Size`).
- `pixels: Size` — read-only property. The pixel size (`Size`); `0×0` when the platform does not report it.

## `BackendClearType`

The region of the terminal display area cleared by a backend.

- `All: BackendClearType` — class attribute.
- `AfterCursor: BackendClearType` — class attribute.
- `BeforeCursor: BackendClearType` — class attribute.
- `CurrentLine: BackendClearType` — class attribute.
- `UntilNewLine: BackendClearType` — class attribute.
- `name: str` — read-only property. The variant name (`"All"`, `"AfterCursor"`, …).

## `AsyncTerminal`

Asyncio-compatible wrapper around `Terminal`.

**Behavior:** Use as an async context manager. Operations require an active terminal and run on the event-loop thread; do not share it between threads. `inline_height` and `options` are mutually exclusive.

- `AsyncTerminal(inline_height: int | None=None, *, options: TerminalOptions | None=None)` — constructor
- `async __aenter__() -> AsyncTerminal`
- `async __aexit__(*args: object) -> bool`
- `restore() -> None` — Restore the driver; a failed restore can be retried.
- `draw(draw_fn: Callable[[Frame], None]) -> CompletedFrame` — Render one frame on the event-loop thread.
- `try_draw(draw_fn: Callable[[Frame], None]) -> CompletedFrame` — Render a frame and return its completed buffer snapshot.
- `insert_before(height: int, draw_fn: Callable[[Buffer], None]) -> None` — Insert lines above an inline viewport.
- `async poll_event(timeout_ms: int=0) -> KeyEvent | None` — Asynchronously poll for a key press only.
- `async poll_events(timeout_ms: int=0) -> list[Event]` — Asynchronously poll all pending event types.
- `async read_event() -> Event` — Wait for one event of any type without blocking the event loop.
- `async event_stream() -> AsyncIterator[Event]` — Yield mouse, focus, paste, resize, and all keyboard events.
- `async events(fps: float=30.0, *, stop_on_quit: bool=False) -> AsyncIterator[KeyEvent | None]` — Yield one tick per frame at the requested rate.
- `area() -> Rect` — Return the current terminal area.
- `size() -> Size` — Return the underlying terminal size.
- `resize(area: Rect) -> None` — Resize the terminal viewport to the specified area.
- `window_size() -> WindowSize` — Return the terminal window size.
- `get_cursor_position() -> Position` — Return the current cursor position.
- `set_cursor_position(position: Position) -> None` — Move the cursor to the specified position.
- `clear() -> None` — Clear the terminal display.
- `hide_cursor() -> None` — Hide the terminal cursor.
- `show_cursor() -> None` — Show the terminal cursor.
- `__repr__() -> str` — Return repr(self).
