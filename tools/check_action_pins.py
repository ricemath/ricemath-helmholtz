"""Fail when a GitHub workflow pins a known-bad action commit or a malformed sha.

Standard library only. Usage: python3 -I tools/check_action_pins.py [--root DIR] | --self-test
"""
import re
import sys
from pathlib import Path

BAD_PYPI_PIN = "pypa/gh-action-pypi-publish@aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b"
GOOD_PYPI_PIN = "pypa/gh-action-pypi-publish@7245906fb61fa33a13554f9d5fb856fe61758086"
USES = re.compile(r"^\s*(?:-\s*)?uses:\s*([\w.-]+/[\w./-]+)@(\S+)")
SHA = re.compile(r"[0-9a-f]{40}")


def check_text(name: str, text: str) -> list[str]:
    """Return a list of problem strings for one workflow file's text."""
    problems = []
    for number, line in enumerate(text.splitlines(), start=1):
        if BAD_PYPI_PIN in line:
            problems.append(
                f"{name}:{number}: pins {BAD_PYPI_PIN}, a commit that does not exist")
            continue
        match = USES.match(line)
        if match and not SHA.fullmatch(match.group(2)):
            problems.append(
                f"{name}:{number}: uses {match.group(1)}@{match.group(2)}, "
                "not a 40-character lowercase sha")
    return problems


def check_root(root: str) -> list[str]:
    """Check every workflow file under root/.github/workflows."""
    problems: list[str] = []
    for path in sorted((Path(root) / ".github" / "workflows").glob("*.yml")):
        problems += check_text(str(path), path.read_text())
    return problems


def self_test() -> None:
    """Three cases: the bad pin, a short sha, and a correct file."""
    bad = f"      - uses: {BAD_PYPI_PIN} # v1.14.3\n"
    short = "      - uses: pypa/gh-action-pypi-publish@7245906\n"
    good = f"      - uses: {GOOD_PYPI_PIN} # v1.14.3\n"
    assert check_text("bad.yml", bad), "bad pin must fail"
    assert check_text("short.yml", short), "short sha must fail"
    assert not check_text("good.yml", good), "correct file must pass"
    print("check_action_pins self-test: 3 cases passed")


def main(argv: list[str]) -> int:
    """Run the self-test or check a repository root; return the exit code."""
    if "--self-test" in argv:
        self_test()
        return 0
    root = argv[argv.index("--root") + 1] if "--root" in argv else "."
    problems = check_root(root)
    for problem in problems:
        print(problem)
    if problems:
        return 1
    print("action pins: every workflow pin is a 40-character sha "
          "and none is the known-bad pin")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
