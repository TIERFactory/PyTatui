![PyTatui banner](https://raw.githubusercontent.com/TIERFactory/PyTatui/main/assets/banner.svg)

# PyTatui

Python bindings for [Ratatui](https://ratatui.rs), implemented in Rust with
[PyO3](https://pyo3.rs).

Version 1.0.0 targets Ratatui 0.30.2 and supports Python 3.10+.

**Backend:** crossterm only — one cross-platform backend for Windows, Linux and macOS
(termion, termwiz and termina are not supported).

**Coverage:** PyTatui exposes Ratatui widgets, layout, text, buffers, symbols,
palettes, terminal events, and Crossterm commands. Some upstream APIs are adapted
for Python or not yet exposed; see [MISSING_BINDINGS.md](MISSING_BINDINGS.md)
for the current status.

**Using it from an AI agent / writing code against it:** read [Docs.md](Docs.md) — a
single-file guide with the mental model, copy-paste recipes, a
pitfalls table and an API reference. Runnable examples live in `examples/`
(`headless_api_tour.py`, `agent_quickstart.py`, `agent_dashboard.py`, `agent_render_capture.py`).

## Installation

Once a release is published to PyPI:

```bash
pip install pytatui
```

To install the current source, use Rust 1.88 or newer and maturin in a virtual
environment:

```bash
pip install maturin
maturin develop --release
```

## Example

```python
from pytatui import Block, Color, Paragraph, Style, run_app


def ui(frame):
    frame.render_widget(
        Paragraph.from_string("Hello! Press q to quit.")
        .block(Block().bordered().title("Hello"))
        .style(Style().fg(Color.cyan())),
        frame.area,
    )


run_app(ui, on_key=lambda ev: ev.code == "q")
```

More examples live in `examples/`. Each one is a small runnable program:

```bash
python examples/hello_world.py
python examples/dashboard.py
```

### Testing without a terminal

`TestBackend.draw()` accepts the same frame callback as `Terminal.draw()` and
renders a complete frame into memory:

```python
from pytatui import Paragraph, TestBackend

backend = TestBackend(10, 1)
backend.draw(lambda frame: frame.render_widget(Paragraph.from_string("hello"), frame.area))
backend.assert_buffer_lines(["hello     "])
```

## Patterns

`term.draw` takes a callback that receives the frame. Snapshot loop state
into default arguments so each frame renders its own tick:

```python
with Terminal() as term:
    while True:
        count = state["count"]
        term.draw(lambda frame, _count=count: render(frame, _count))
        ev = term.poll_event(timeout_ms=100)
        if ev and ev.code == "q":
            break
```

Quitting is always explicit — `run_app` stops when `on_key` returns `True`,
and manual loops break on whatever key they choose.

For mouse, paste, and focus input, use `managed_input_modes()` inside an
active terminal and read `term.poll_events()`; the guard disables its enabled
modes on exit. See [Docs.md](Docs.md) for cleanup and ownership requirements.

## API

The public API is exported from the top-level package:

```python
from pytatui import (
    Terminal,  # terminal driver (also AsyncTerminal, run_app, run_app_async)
    Frame,  # render surface handed to the draw callback
    KeyEvent,  # keyboard events from poll_event
    Layout,
    Constraint,
    Direction,
    Alignment,
    Rect,
    Style,
    Color,
    Modifier,
    Span,
    Line,
    Text,
    Block,
    Paragraph,
    List,
    Table,
    Gauge,
    BarChart,
    Sparkline,
    Scrollbar,
    Tabs,
    Clear,
    Chart,
    Canvas,
    Map,
    Monthly,
    TextPrompt,
    TextState,
    prompt_text,  # input helpers
    Buffer,  # off-screen surface (testing)
)
```

Widgets are Ratatui's built-in set plus thin `Chart`, `Canvas`, `Map`, and
calendar (`Monthly`) bindings. Types carry docstrings, and
`python/pytatui/_pytatui.pyi` ships full type annotations.

## Development

```bash
python -m venv .venv
source .venv/bin/activate
pip install -e ".[dev]"
maturin develop

pytest            # Python tests (includes pty-based terminal tests)
cargo test        # Rust tests
cargo clippy --all-targets -- -D warnings
cargo fmt --all -- --check
ruff check . && ruff format --check .
```

The repository-wide Ruff formatter check currently reports existing formatting
differences; Ruff lint is enforced in CI.

See [CONTRIBUTING.md](https://github.com/TIERFactory/PyTatui/blob/main/CONTRIBUTING.md) for details.

## Releases

The release workflow publishes only a pushed tag matching the project version,
after all required checks pass. Duplicate PyPI artifacts fail the upload. If an
upload is partial, verify the existing files' hashes against the original
artifacts before retrying the missing files, or use a new version.

## Acknowledgements
* Special thanks to the [Ratatui](https://github.com/ratatui/ratatui) project and designer Pavel Fomchenkov for the Ratatui logo.
* Also, thanks to everyone who has contributed to `pytatui`!

## License

MIT — see [LICENSE](https://github.com/TIERFactory/PyTatui/blob/main/LICENSE).
