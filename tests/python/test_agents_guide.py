"""Guard the AGENTS.md guide: every python snippet must compile and runnable ones must run.

This keeps the single-file AI-agent guide honest as the API evolves: snippets are
extracted from the markdown, compiled, and the ones marked ``# runnable`` are
executed in isolation (all of them are terminal-free by design).
"""

from __future__ import annotations

import io
import re
from contextlib import redirect_stdout
from pathlib import Path

GUIDE = Path(__file__).resolve().parents[2] / "AGENTS.md"
FENCE = re.compile(r"```python\n(.*?)```", re.S)


def _snippets() -> list[tuple[int, str]]:
    text = GUIDE.read_text(encoding="utf-8")
    return [(text[: match.start()].count("\n") + 1, match.group(1)) for match in FENCE.finditer(text)]


def test_guide_exists_and_is_substantial() -> None:
    assert GUIDE.is_file(), f"missing usage guide: {GUIDE}"
    text = GUIDE.read_text(encoding="utf-8")
    assert len(text) > 50_000, "AGENTS.md looks truncated"
    assert "## Complete API reference" in text
    assert "## 7. Pitfalls" in text


def test_every_python_snippet_compiles() -> None:
    snippets = _snippets()
    assert len(snippets) >= 20, f"expected the guide to contain many snippets, found {len(snippets)}"
    for line, code in snippets:
        compile(code, f"AGENTS.md:{line}", "exec")


def test_runnable_snippets_execute() -> None:
    snippets = [(line, code) for line, code in _snippets() if "# runnable" in code]
    assert len(snippets) >= 10, f"expected at least 10 runnable snippets, found {len(snippets)}"
    for line, code in snippets:
        namespace: dict[str, object] = {"__name__": "__main__"}
        with redirect_stdout(io.StringIO()):
            exec(compile(code, f"AGENTS.md:{line}", "exec"), namespace)  # noqa: S102 - our own docs
