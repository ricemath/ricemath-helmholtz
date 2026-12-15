"""The PyPI readme runs as written and holds no repository-work text."""

import doctest
import re
import textwrap
import tomllib
from pathlib import Path

import pyrmathhelmholtz as helm

ROOT = Path(__file__).resolve().parents[2]
README = ROOT / "python" / "README.md"
FENCE = re.compile(r"^([ ]*)```(\w+)\n(.*?)^\1```$", re.DOTALL | re.MULTILINE)
SECTIONS = (
    "## Install",
    "## Quick start",
    "## Functions",
    "## Errors",
    "## Number types",
    "## Accuracy",
    "## Release notes",
    "## Help",
)


def blocks() -> list[tuple[str, str]]:
    """Return each fenced block of the page as (language, dedented text), in page order."""
    return [
        (found.group(2), textwrap.dedent(found.group(3)))
        for found in FENCE.finditer(README.read_text())
    ]


def test_readme_examples_print_documented_output() -> None:
    """Given Python blocks run in order, then each prints its documented output."""
    items = blocks()
    examples = []
    checked = 0
    for position, (language, code) in enumerate(items):
        if language != "python":
            continue
        following = items[position + 1] if position + 1 < len(items) else ("", "")
        expected = following[1] if following[0] == "text" else ""
        examples.append(doctest.Example("if True:\n" + textwrap.indent(code, "    "), expected))
        if following[0] == "text":
            checked += 1
    session = doctest.DocTest(examples, {}, "README", str(README), 0, None)
    flags = doctest.DONT_ACCEPT_TRUE_FOR_1 | doctest.DONT_ACCEPT_BLANKLINE
    assert doctest.DocTestRunner(optionflags=flags).run(session).failed == 0
    assert checked >= 40


def test_pyproject_uses_readme_file() -> None:
    """Given pyproject.toml, then the readme is the file and the urls are set."""
    project = tomllib.loads((ROOT / "python" / "pyproject.toml").read_text())["project"]
    assert project["readme"] == "README.md"
    assert len(project["description"]) <= 120
    assert project["keywords"]
    assert {"Homepage", "Documentation", "Repository", "Issues", "Changelog"} <= set(
        project["urls"]
    )


def test_readme_sections_and_links() -> None:
    """Given the readme, then the sections are in order and every link is absolute or in-page."""
    text = README.read_text()
    lines = text.splitlines()
    assert lines[0] == "# pyrmathhelmholtz"
    positions = [lines.index(heading) for heading in SECTIONS]
    assert positions == sorted(positions)
    assert "pip install pyrmathhelmholtz" in text
    links = re.findall(r"\]\(([^)]*)\)", text) + re.findall(r"<(\w+:[^>]*)>", text)
    assert links
    relative = [link for link in links if not link.startswith(("https://", "#"))]
    assert not relative, relative
    anchors = {"#" + h.strip("# `").replace(" ", "-").lower() for h in lines if h.startswith("#")}
    assert not [link for link in links if link.startswith("#") and link not in anchors]


def test_every_function_has_a_complete_section() -> None:
    """Given the package, then each public function has its own section with all labels."""
    text = README.read_text()
    for name in (n for n in helm.__all__ if not n.endswith("_f32")):
        section = text.split(f"\n### `{name}`\n", 1)[1].split("\n### ", 1)[0]
        for label in ("In plain words", "Call", "Inputs", "Result", "Errors", "Example", "Method"):
            assert f"**{label}:**" in section, (name, label)
        assert f"`{name}_f32`" in section


def test_readme_has_no_repository_work_text() -> None:
    """Given the readme, then it names no work state, branch, person or placeholder path."""
    text = README.read_text()
    for word in ("factory-progress", "dev-0", "owner", "path/to/"):
        assert word not in text, word
