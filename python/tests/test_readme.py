"""The PyPI readme runs as written and holds no repository-work text."""

import os
import re
import subprocess
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
README = ROOT / "python" / "README.md"
BLOCKS = re.compile(r"```python\n(.*?)```\s*```text\n(.*?)```", re.DOTALL)


def example() -> tuple[str, str]:
    """Return the first python block of the readme and the output block after it."""
    found = BLOCKS.search(README.read_text())
    assert found, "python/README.md has no python block with an output block after it"
    return found.group(1), found.group(2)


def test_readme_example_prints_documented_output() -> None:
    """Given the readme, when its example runs, then it prints the output block."""
    code, documented = example()
    environment = dict(os.environ, PYTHONPATH=str(ROOT / "python"))
    run = subprocess.run(
        [sys.executable, "-c", code],
        capture_output=True,
        text=True,
        check=True,
        cwd=ROOT,
        env=environment,
    )
    assert documented.strip()
    assert run.stdout == documented


def test_pyproject_uses_readme_file() -> None:
    """Given pyproject.toml, then the readme is the file and the urls are set."""
    project = tomllib.loads((ROOT / "python" / "pyproject.toml").read_text())["project"]
    assert project["readme"] == "README.md"
    assert len(project["description"]) <= 120
    assert {"Homepage", "Documentation", "Repository", "Issues"} <= set(project["urls"])


def test_readme_sections_and_links() -> None:
    """Given the readme, then the sections are present and every link is absolute."""
    text = README.read_text()
    assert text.splitlines()[0] == "# pyrmathhelmholtz"
    for heading in ("## Install", "## Example", "## Rust core", "## Licence"):
        assert f"\n{heading}\n" in text, heading
    assert "pip install pyrmathhelmholtz" in text
    links = re.findall(r"\]\(([^)]*)\)", text) + re.findall(r"<(\w+:[^>]*)>", text)
    assert links
    relative = [link for link in links if not link.startswith("https://")]
    assert not relative, relative


def test_readme_has_no_repository_work_text() -> None:
    """Given the readme, then it names no work state, branch, person or placeholder path."""
    text = README.read_text()
    for word in ("factory-progress", "dev-0", "owner", "path/to/", "pyrmhelmholtz"):
        assert word not in text, word
