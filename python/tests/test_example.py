"""The Python example prints the documented block, equal to the C example block."""

import os
import re
import subprocess
import sys
from pathlib import Path

import ricemath_helmholtz as helm

ROOT = Path(__file__).resolve().parents[2]


def block(path: str, marker: str) -> str:
    """Return the text block that follows the marker comment in a document."""
    text = (ROOT / path).read_text()
    found = re.search(re.escape(marker) + r"\n```text\n(.*?)```", text, re.DOTALL)
    assert found, f"{path} has no block after {marker}"
    return found.group(1)


def test_example_output_matches_documents() -> None:
    """Given the example, when run, then its output equals both document blocks."""
    environment = dict(os.environ, PYTHONPATH=str(ROOT / "python"))
    run = subprocess.run(
        [sys.executable, "python/examples/example.py"],
        capture_output=True,
        text=True,
        check=True,
        cwd=ROOT,
        env=environment,
    )
    documented = block("docs/python.md", "<!-- expected output of python/examples/example.py -->")
    assert documented.strip()
    assert run.stdout == documented
    assert documented == block(
        "docs/c-api.md", "<!-- expected output of capi/examples/example.c -->"
    )


def test_api_table_names_every_export() -> None:
    """Given docs/python.md, then its API table names every name of __all__."""
    lines = (ROOT / "docs" / "python.md").read_text().splitlines()
    table = [line for line in lines if line.startswith("| `")]
    missing = [name for name in helm.__all__ if not any(f"`{name}`" in row for row in table)]
    assert not missing, missing
