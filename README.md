![PyTatui banner](assets/banner.png)

# PyTatui

**Build terminal user interfaces in Python, powered by Ratatui.**

`Python 3.10+` · `Ratatui 0.30.2` · `Linux, macOS & Windows`

[Quick start](#quick-start) · [Headless testing](#test-without-a-terminal) · [Examples](#examples) · [Documentation](#documentation) · [Development](#development)

PyTatui brings Ratatui's widgets, layout, styling, and terminal events to
Python through Rust and [PyO3](https://pyo3.rs). Build interactive dashboards,
command-line tools, and other terminal applications with the cross-platform
Crossterm backend.

## Highlights

- **Compose interfaces** with blocks, lists, tables, gauges, charts, canvases,
  calendars, and more.
- **Arrange and style content** with constraints, layouts, colors, and rich text.
- **Handle input** with synchronous and asyncio helpers for keys, mouse, paste,
  resize, and focus events.
- **Test without a terminal** using the in-memory `TestBackend`.
- **Explore with confidence** through type annotations, examples, and a
  complete usage guide.

## Quick start

### Install

Once the first release is available on PyPI:

```bash
python -m pip install pytatui
```

Python 3.10 or newer is required. To build from the current source instead,
see [Development](#development).

### Your first app

Save this as `app.py`, run `python app.py`, and press **q** to quit:

```python
from pytatui import Block, Color, Frame, Paragraph, Style, run_app


def draw(frame: Frame) -> None:
    greeting = (
        Paragraph.from_string("Hello, PyTatui! Press q to quit.")
        .block(Block().bordered().title("Welcome"))
        .style(Style().fg(Color.cyan()))
    )
    frame.render_widget(greeting, frame.area)


run_app(draw, on_key=lambda event: event.code == "q")
```

`run_app` manages the terminal and redraws the UI. For more control, use
`Terminal` directly; for asyncio applications, use `AsyncTerminal` or
`run_app_async`.

## Test without a terminal

`TestBackend` renders into memory, so you can inspect and assert on a frame in
ordinary Python tests:

```python
from pytatui import Paragraph, TestBackend

backend = TestBackend(10, 1)
backend.draw(lambda frame: frame.render_widget(Paragraph.from_string("hello"), frame.area))

backend.assert_buffer_lines(["hello     "])
print(backend.to_string())
```

For applications that need to retain frame state across draws, create a
`Terminal` with `Terminal.with_backend(TestBackend(width, height))`.

## Explore the API

| Area | Start with |
| --- | --- |
| Layout | `Rect`, `Layout`, `Constraint`, `Direction` |
| Text and styling | `Span`, `Line`, `Text`, `Style`, `Color`, `Modifier` |
| Widgets | `Block`, `Paragraph`, `List`, `Table`, `Gauge`, `Tabs`, `Scrollbar` |
| Visualizations | `Chart`, `Canvas`, `Map`, `Sparkline`, `Monthly` |
| Terminal and events | `Terminal`, `AsyncTerminal`, `Frame`, `Event`, `EventStream` |
| Testing | `TestBackend`, `Buffer`, `CompletedFrame` |

These names are available from the top-level `pytatui` package. The shipped
type declarations cover the public API.

### Input modes and cleanup

Enable optional input modes inside an active terminal:

```python
from pytatui import Terminal, managed_input_modes

with Terminal() as terminal, managed_input_modes(mouse=True, bracketed_paste=True):
    events = terminal.poll_events(100)
```

The guard disables the modes it enabled on exit. It cannot detect modes enabled
elsewhere, so avoid overlapping guards or manual commands for the same mode.
Terminal capabilities vary by host; clipboard commands, for example, send
OSC 52 requests and do not guarantee a clipboard update.

## Examples

| Example | What it shows |
| --- | --- |
| [`hello_world.py`](examples/hello_world.py) | A minimal interactive app |
| [`dashboard.py`](examples/dashboard.py) | A multi-widget dashboard |
| [`async_app.py`](examples/async_app.py) | Asyncio terminal handling |
| [`headless_api_tour.py`](examples/headless_api_tour.py) | An API tour that runs without a TTY |
| [`agent_quickstart.py`](examples/agent_quickstart.py) | A compact starting point for agents |

Run an example from the project root:

```bash
python examples/hello_world.py
```

## Documentation

- **[Compact API reference](documentation/README.md)** — signatures, defaults,
  behavior, and limitations for AI agents and other API users.
- **[Usage guide and recipes](Docs.md)** — concepts, runnable examples, and
  pitfalls. Its older API index is a historical snapshot.
- **[Binding status and limitations](MISSING_BINDINGS.md)** — supported
  features, adaptations, and remaining upstream differences.
- **[Contributing guide](CONTRIBUTING.md)** — setup, checks, and project
  conventions.

PyTatui uses Crossterm; Termion, Termwiz, and Termina backends are not
supported. A `Frame` is valid only during its draw callback. See the binding
status for Unicode and platform-specific limitations.

## Development

Building from source requires Rust 1.88 or newer and a Python virtual
environment. From the project root:

```bash
python -m venv .venv
```

Activate it with `source .venv/bin/activate` on Linux or macOS, or
`.\.venv\Scripts\Activate.ps1` in Windows PowerShell. Then install the tools
and build the extension:

```bash
python -m pip install "maturin>=1.7,<2.0" pytest ruff mypy
maturin develop --locked
```

On Windows, install `pywinpty` to run the ConPTY integration tests:
`python -m pip install pywinpty`.

Run the main checks:

```bash
python -m pytest -q
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
cargo fmt --all -- --check
ruff check .
python -m mypy python/pytatui tests/typing_examples.py
```

The repository-wide `ruff format --check .` currently reports existing
formatting and line-ending differences; Ruff lint is enforced in CI.

### Releases

The release workflow publishes only a pushed tag matching the project version,
after all required checks pass. Duplicate PyPI artifacts fail the upload. If an
upload is partial, verify existing file hashes against the original artifacts
before retrying the missing files, or use a new version.

## License and credits

PyTatui is available under the [MIT License](LICENSE). It is built on
[Ratatui](https://ratatui.rs); thanks to its contributors and to designer
Pavel Fomchenkov for the Ratatui logo.
