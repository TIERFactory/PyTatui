# PyTatui compact reference

Reference for **PyTatui 1.0.0**, **Ratatui 0.30.2**, and **Python 3.10+**.
Public names are imported from `pytatui`; Rust APIs and third-party Ratatui
widgets are not automatically part of this Python API.

## Find an API

| Topic | Reference |
| --- | --- |
| Terminal lifecycle, application loops, async, backends | [terminal.md](terminal.md) |
| Key, mouse, resize, focus, and paste events | [events.md](events.md) |
| Terminal commands, ANSI, and clipboard | [commands.md](commands.md) |
| Text, colors, and styles | [text-style.md](text-style.md) |
| Layout, coordinates, cells, and buffers | [layout-buffer.md](layout-buffer.md) |
| Built-in widgets and their states | [widgets.md](widgets.md) |
| Charts, canvas, shapes, and calendar | [graphics-calendar.md](graphics-calendar.md) |
| Symbol sets, glyphs, and palettes | [symbols-palettes.md](symbols-palettes.md) |
| Prompts and exception types | [prompts-errors.md](prompts-errors.md) |

Read [behavior.md](behavior.md) for lifecycle, mutation, error handling, input,
Unicode, and platform constraints that apply across the reference.

## Reading the reference

- A constructor is written as `ClassName(parameters)`. An instance method omits
  `self`; a `static` method is called on the class. Properties identify
  whether they are read-only or read/write.
- Parameter types, return types, positional-only `/`, keyword-only `*`, and
  defaults follow the Python API. `None` is distinct from an omitted required
  argument. `async` marks an asynchronous method or async iterator.
- `object` indicates that the declared API permits more than one runtime type;
  consult the accompanying behavior and the implementation for its constraints.
- `pytatui.__version__` is `"1.0.0"`; `pytatui.__ratatui_version__` is
  `"0.30.2"`.
- `_CanvasShape` in annotations means a callable accepting a `Painter`, or an
  object with `draw(painter)`. `_DateStyler` means an object with
  `get_style(date) -> Style | None`. These are structural protocols, not public
  classes to instantiate.

## Scope and maintenance

The topic files list every package export in `pytatui.__all__`, including
constants, public class members, aliases, and Python-side helpers. Signatures
come from [`_pytatui.pyi`](../python/pytatui/_pytatui.pyi) and the Python
helper source; omitted stub defaults are resolved from the installed native
extension. Descriptions combine runtime docstrings with reviewed behavior notes.

With this checkout's Python package and native extension installed, regenerate
or check the reference:

```text
python documentation/build_reference.py
python documentation/build_reference.py --check
python -m pytest -q tests/python/test_documentation.py
```

The generator checks the installed version number, but cannot prove that an
extension with the same version was built from this checkout. The coverage
checks catch missing or stale declarations; they do **not** prove every behavior,
accepted value, platform, or upstream API has been tested.
For version-specific limitations, see
[`MISSING_BINDINGS.md`](../MISSING_BINDINGS.md). For recipes, see
[`Docs.md`](../Docs.md).
