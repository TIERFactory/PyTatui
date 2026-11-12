# Contributing

## Setup

```bash
git clone https://github.com/TIERFactory/PyTatui.git
cd pytatui
python -m venv .venv
source .venv/bin/activate
pip install -e ".[dev]"
pip install maturin
maturin develop
```

Rust source lives in `src/`, the Python package in `python/pytatui/`.

## Checks

Run these before opening a pull request:

```bash
pytest
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --all -- --check
ruff check . && ruff format --check .
mypy .
```

After changing Rust code, re-run `maturin develop` before `pytest`.

## Guidelines

* Keep changes focused; PyTatui is a binding library, not a widget
  ecosystem — new third-party integrations belong in separate packages.
* Match the existing style: small functions, direct conversions, comments
  only where something is non-obvious.
* Add tests for new behavior.
* Public API changes also need updates to
  `python/pytatui/_pytatui.pyi` and `python/pytatui/__init__.py`.

## Issues

Include steps to reproduce, expected vs. actual behavior, and your OS,
Python, and Rust versions.
