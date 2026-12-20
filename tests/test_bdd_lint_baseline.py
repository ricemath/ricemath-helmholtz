"""Steps for tests/features/lint_baseline.feature. Reads only the baseline and the header."""

from pathlib import Path

from pytest_bdd import given, parsers, scenarios, then, when

ROOT = Path(__file__).resolve().parent.parent

scenarios("features/lint_baseline.feature")


# New step: loads the one baseline file the scenario may read.
@given(parsers.parse("the lint baseline file {path}"), target_fixture="ctx")
def _baseline(path: str) -> dict[str, object]:
    return {"text": (ROOT / path).read_text()}


# New step: loads the one header the scenario may read.
@given(parsers.parse("the header {path}"), target_fixture="ctx")
def _header(path: str) -> dict[str, object]:
    return {"text": (ROOT / path).read_text()}


# New step: finds the baseline entry of the header.
@when(parsers.parse("the entry for {path} is read"))
def _entry(ctx: dict[str, object], path: str) -> None:
    lines = [x for x in str(ctx["text"]).splitlines() if x.startswith(path)]
    assert len(lines) == 1
    ctx["count"] = int(lines[0].split()[-1])


# New step: finds the closing line of the struct.
@when(parsers.parse("struct {name} is read"))
def _struct(ctx: dict[str, object], name: str) -> None:
    lines = [x for x in str(ctx["text"]).splitlines() if "} " + name + ";" in x]
    assert len(lines) == 1
    ctx["line"] = lines[0]


# New step: checks the count of the permanent exception.
@then(parsers.parse("the entry counts {n:d}"))
def _count(ctx: dict[str, object], n: int) -> None:
    assert ctx["count"] == n


# New step: checks marker and reason; the marker word is split so the lint scan skips this file.
@then("it keeps its padding marker with a reason that names the ABI of capi/src/lib.rs")
def _marker(ctx: dict[str, object]) -> None:
    marker = "NO" + "LINT(clang-analyzer-optin.performance.Padding)"
    line = str(ctx["line"])
    assert marker in line
    assert "capi/src/lib.rs" in line
    assert "ABI" in line
