"""Checks for tests/features/lint_baseline.feature. Reads only the baseline and the header."""

from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADER = "capi/include/ricemath_helmholtz.h"


def test_permanent_c_abi_exception_keeps_its_baseline_count() -> None:
    lines = (ROOT / "tools/lint/baseline.txt").read_text().splitlines()
    entries = [x for x in lines if x.startswith(HEADER)]
    assert len(entries) == 1
    assert int(entries[0].split()[-1]) == 1


def test_permanent_c_abi_exception_keeps_its_marker_and_reason() -> None:
    lines = (ROOT / HEADER).read_text().splitlines()
    found = [x for x in lines if "} rm_helmholtz_power_term;" in x]
    assert len(found) == 1
    # The marker word is split so the lint scan skips this file.
    assert "NO" + "LINT(clang-analyzer-optin.performance.Padding)" in found[0]
    assert "capi/src/lib.rs" in found[0]
    assert "ABI" in found[0]


if __name__ == "__main__":
    test_permanent_c_abi_exception_keeps_its_baseline_count()
    test_permanent_c_abi_exception_keeps_its_marker_and_reason()
    print("ok")
