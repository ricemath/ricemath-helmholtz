"""Fail when a workflow's before-script-linux changes directory outside a subshell.

The Linux wheel jobs run before-script-linux and then maturin in one shell, so a bare
`cd` in the script leaves maturin in the wrong folder. A `cd` inside ( ... ) is fine.
Standard library only.
Usage: python3 -I tools/check_linux_before_script.py [--root DIR] | --self-test
"""

import re
import sys
from pathlib import Path

KEY = re.compile(r"^(\s*)(?:-\s*)?before-script-linux:\s*[|>]?[-+]?\s*$")
CD = re.compile(r"(?:^|[;&|(\s])cd(?:\s|$)")
MSG = (
    "{name}:{number}: before-script-linux changes directory with cd "
    "outside a subshell; wrap the commands in ( ... )"
)


def script_lines(text: str) -> list[tuple[int, str]]:
    """Return (line number, stripped text) for each line of each before-script-linux block."""
    out: list[tuple[int, str]] = []
    lines = text.splitlines()
    i = 0
    while i < len(lines):
        match = KEY.match(lines[i])
        if not match:
            i += 1
            continue
        key_indent = len(match.group(1))
        i += 1
        while i < len(lines):
            line = lines[i]
            if line.strip() == "":
                i += 1
                continue
            if len(line) - len(line.lstrip()) <= key_indent:
                break
            out.append((i + 1, line.strip()))
            i += 1
        out.append((0, ""))  # block boundary: a subshell cannot span two blocks
    return out


def check_text(name: str, text: str) -> list[str]:
    """Return problem strings for each bare cd in a before-script-linux value.

    Paren depth carries from line to line, so a multi-line ( ... ) subshell counts.
    """
    problems: list[str] = []
    depth = 0
    for number, line in script_lines(text):
        if number == 0:
            depth = 0
            continue
        code = line.split("#", 1)[0]
        for pos, char in enumerate(code):
            if char == "(":
                depth += 1
            elif char == ")":
                depth = max(0, depth - 1)
            elif depth == 0 and CD.match(code[max(0, pos - 1) : pos + 3]):
                problems.append(MSG.format(name=name, number=number))
                break
    return problems


def check_root(root: str) -> list[str]:
    """Check every workflow file under root/.github/workflows."""
    problems: list[str] = []
    for path in sorted((Path(root) / ".github" / "workflows").glob("*.yml")):
        problems += check_text(str(path), path.read_text())
    return problems


def self_test() -> None:
    """Three cases: bare cd fails, cd in a one-line subshell passes, multi-line subshell passes."""
    bare = "        before-script-linux: |\n          cd ..\n          make\n"
    sub = "        before-script-linux: |\n          ( cd .. && make )\n"
    block = (
        "        before-script-linux: |\n"
        "          (\n"
        "            cd ..\n"
        "            make\n"
        "          )\n"
    )
    assert check_text("bare.yml", bare), "bare cd must fail"
    assert not check_text("sub.yml", sub), "cd in a subshell must pass"
    assert not check_text("block.yml", block), "cd in a multi-line subshell must pass"
    print("check_linux_before_script self-test: 3 cases passed")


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
    print("before-script-linux: no workflow changes directory outside a subshell")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
