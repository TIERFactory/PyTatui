"""Keep the compact reference aligned with the public PyTatui API."""

from __future__ import annotations

import ast
import inspect
import re
import runpy
from pathlib import Path

import pytatui
import pytest

ROOT = Path(__file__).resolve().parents[2]
DOCS = ROOT / "documentation"
STUB = ROOT / "python" / "pytatui" / "_pytatui.pyi"
HEADING = re.compile(r"^## `([^`]+)`\s*$", re.MULTILINE)


def _parse(path: Path) -> ast.Module:
    return ast.parse(path.read_text(encoding="utf-8"), filename=str(path))


def _sections() -> dict[str, str]:
    result: dict[str, str] = {}
    for path in DOCS.glob("*.md"):
        text = path.read_text(encoding="utf-8")
        headings = list(HEADING.finditer(text))
        for index, heading in enumerate(headings):
            name = heading.group(1)
            assert name not in result, f"duplicate reference section for {name}"
            end = headings[index + 1].start() if index + 1 < len(headings) else len(text)
            result[name] = text[heading.end() : end]
    return result


def _is_setter(node: ast.FunctionDef | ast.AsyncFunctionDef) -> bool:
    return any(
        isinstance(item, ast.Attribute) and item.attr == "setter" for item in node.decorator_list
    )


def _class_members(node: ast.ClassDef) -> set[str]:
    names = set()
    for member in node.body:
        if isinstance(member, ast.AnnAssign) and isinstance(member.target, ast.Name):
            if not member.target.id.startswith("_"):
                names.add(member.target.id)
        elif isinstance(member, (ast.FunctionDef, ast.AsyncFunctionDef)) and not _is_setter(member):
            if not member.name.startswith("_") or (
                member.name.startswith("__") and member.name.endswith("__")
            ):
                names.add(node.name if member.name == "__init__" else member.name)
    return names


def test_reference_covers_package_exports_and_class_members() -> None:
    stub = _parse(STUB)
    app = _parse(ROOT / "python" / "pytatui" / "app.py")
    classes = {
        node.name: node
        for node in stub.body
        if isinstance(node, ast.ClassDef) and not node.name.startswith("_")
    }
    classes.update(
        (node.name, node)
        for node in app.body
        if isinstance(node, ast.ClassDef) and node.name == "AsyncTerminal"
    )
    aliases = {"DefaultTerminal", "TerminalClearType"}
    sections = _sections()
    assert set(sections) == set(classes) | aliases

    for name, node in classes.items():
        section = sections[name]
        for member in _class_members(node):
            assert re.search(
                rf"^- `(?:async )?{re.escape(member)}(?:\(|:)",
                section,
                re.MULTILINE,
            ), f"{name}.{member} missing from compact reference"

    module_functions = set()
    for path in DOCS.glob("*.md"):
        text = path.read_text(encoding="utf-8")
        if "## Module functions\n" not in text:
            continue
        function_section = text.split("## Module functions\n", 1)[1].split("\n## ", 1)[0]
        module_functions.update(
            re.findall(r"^- `(?:async )?([A-Za-z][A-Za-z_0-9]*)\(", function_section, re.MULTILINE)
        )
    constants = set(
        re.findall(
            r"^- `([A-Z][A-Z_0-9]*):",
            (DOCS / "symbols-palettes.md").read_text(encoding="utf-8"),
            re.MULTILINE,
        )
    )
    versions = {"__version__", "__ratatui_version__"}
    assert set(sections) | module_functions | constants | versions == set(pytatui.__all__)
    index = (DOCS / "README.md").read_text(encoding="utf-8")
    for version in versions:
        assert f"`pytatui.{version}`" in index


def test_generated_reference_is_current() -> None:
    builder = runpy.run_path(str(DOCS / "build_reference.py"))
    documents = builder["build_reference"]()
    for name, expected in documents.items():
        assert (DOCS / name).read_text(encoding="utf-8") == expected, name
        assert not re.search(r"=\s*\.\.\.", expected), f"unresolved default in {name}"
        assert expected.endswith("\n") and not expected.endswith("\n\n"), name


def test_reference_links_resolve() -> None:
    for path in DOCS.glob("*.md"):
        for target in re.findall(r"(?<!!)\[[^]]+\]\(([^)]+)\)", path.read_text(encoding="utf-8")):
            if target.startswith(("http:", "https:", "#")):
                continue
            assert (path.parent / target.split("#", 1)[0]).exists(), (path, target)


def test_guides_link_to_reference_and_preserve_banner() -> None:
    readme = (ROOT / "README.md").read_text(encoding="utf-8")
    guide = (ROOT / "Docs.md").read_text(encoding="utf-8")
    assert "(documentation/README.md)" in readme
    assert "(documentation/README.md)" in guide
    assert "![PyTatui banner](assets/banner.png)" in readme
    assert (ROOT / "assets" / "banner.png").is_file()


def test_reviewed_paragraph_and_block_contracts() -> None:
    params = inspect.signature(pytatui.Paragraph.wrap).parameters
    assert params["wrap"].default is True
    assert params["trim"].default is True
    original = pytatui.Paragraph.from_string("hello")
    assert original.wrap() is not original
    block = pytatui.Block()
    assert block.title(pytatui.Span("title")) is not block
    with pytest.raises(ValueError, match="single-line"):
        block.title(pytatui.Text.from_string("first\nsecond"))


def test_reviewed_color_ranges() -> None:
    assert pytatui.Color.from_hsl(0.0, 1.0, 0.5).rgb_components == (255, 0, 0)
    assert pytatui.Color.from_hsluv(0.0, 0.0, 50.0).rgb_components == (119, 119, 119)
    color = pytatui.Colored.parse_ansi("38;5;26")
    assert color is not None
    assert color.kind == "foreground"
    assert pytatui.Colored.parse_ansi("not a color") is None


def test_reviewed_layout_and_property_descriptions() -> None:
    assert pytatui.Constraint.max(8).kind == "max"
    assert pytatui.Constraint.ratio(1, 0).apply(10) == 10
    assert pytatui.Constraint.fill(5).apply(10) == 5
    assert pytatui.Span("x").style is None
    sections = _sections()
    assert "Request at most this many cells" in sections["Constraint"]
    assert "A copy of the explicitly assigned style, or `None`" in sections["Span"]


def test_reviewed_canvas_mutation_and_clear() -> None:
    paints = []
    canvas = pytatui.Canvas(4, 3).paint(lambda painter: paints.append(painter.width))
    canvas.draw_line(0, 0, 1, 1)
    canvas.draw_point(1, 1)
    canvas.draw_rect(0, 0, 2, 2)
    canvas.print(0, 0, "label")
    assert canvas.len == 4
    assert canvas.x_bounds((0, 4)) is not canvas
    canvas.clear()
    assert canvas.len == 0
    backend = pytatui.TestBackend(4, 3)
    backend.draw(lambda frame: frame.render_widget(canvas, frame.area))
    assert paints == [4]
