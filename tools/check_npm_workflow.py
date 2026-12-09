"""Check that the npm publish workflow publishes only on purpose.

Rules checked for .github/workflows/npm.yml:
  1. A step that runs `npm publish` without `--dry-run` sits in a job whose `if:`
     requires a tag (github.ref_type == 'tag') and that job has `environment: npm`.
  2. The push trigger lists the tag pattern npm-v*.
  3. A tag check compares the tag with npm-v + the "version" of wasm/js/package.json.
  4. Every action is pinned by a 40-character lowercase sha.

Standard library only. Usage: python3 -I tools/check_npm_workflow.py FILE | --self-test
"""
import re
import sys
from pathlib import Path

JOB = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")
IF_LINE = re.compile(r"^    if:\s*(.*)$")
ENV_LINE = re.compile(r"^    environment:\s*(\S+)\s*$")
TAG_PATTERN = re.compile(r"tags:.*npm-v\*")
TAG_CHECK = re.compile(r"package\.json.*\.version")
TAG_COMPARE = re.compile(r"npm-v\$\{v\}")
USES = re.compile(r"^\s*(?:-\s*)?uses:\s*([\w.-]+/[\w./-]+)@(\S+)")
SHA = re.compile(r"[0-9a-f]{40}")
PUBLISH = re.compile(r"\bnpm publish\b")


def job_of_lines(lines: list[str]) -> dict[int, str]:
    """Map each 1-based line number to the name of the job that contains it."""
    owner: dict[int, str] = {}
    current = ""
    in_jobs = False
    for number, line in enumerate(lines, start=1):
        if line.rstrip() == "jobs:":
            in_jobs = True
        elif in_jobs and line and not line.startswith(" "):
            in_jobs = False
        if in_jobs:
            match = JOB.match(line)
            if match:
                current = match.group(1)
        owner[number] = current if in_jobs else ""
    return owner


def job_block(lines: list[str], owner: dict[int, str], name: str) -> list[str]:
    """Return the lines of one job."""
    return [line for number, line in enumerate(lines, start=1) if owner[number] == name]


def check_text(name: str, text: str) -> list[str]:
    """Return a list of problem strings, each with file and line, for one workflow text."""
    lines = text.splitlines()
    problems: list[str] = []
    owner = job_of_lines(lines)

    for number, line in enumerate(lines, start=1):
        if line.lstrip().startswith("#"):
            continue
        if PUBLISH.search(line) and "--dry-run" not in line:
            job = owner[number]
            block = job_block(lines, owner, job)
            gate = next((IF_LINE.match(b).group(1) for b in block if IF_LINE.match(b)), "")
            if (
                "github.ref_type == 'tag'" not in gate
                or "||" in gate
                or "workflow_dispatch" in gate
            ):
                problems.append(
                    f"{name}:{number}: rule 1: the publish runs in job '{job}' "
                    "whose if: does not require a tag, so it can run on workflow_dispatch")
            if not any(ENV_LINE.match(b) and ENV_LINE.match(b).group(1) == "npm" for b in block):
                problems.append(
                    f"{name}:{number}: rule 1: the publish in job '{job}' has no environment: npm")

    if not any(TAG_PATTERN.search(line) for line in lines):
        problems.append(f"{name}: rule 2: the push trigger tag pattern is not npm-v*")

    if not any(TAG_CHECK.search(line) for line in lines) or not any(
            TAG_COMPARE.search(line) for line in lines):
        problems.append(
            f"{name}: rule 3: the tag/version check (npm-v + package.json version) is missing")

    for number, line in enumerate(lines, start=1):
        match = USES.match(line)
        if match and not SHA.fullmatch(match.group(2)):
            problems.append(
                f"{name}:{number}: rule 4: action {match.group(1)} is not pinned by a "
                "40-character sha")
    return problems


GOOD = """on:
  push:
    tags: ['npm-v*']
  workflow_dispatch:
jobs:
  test:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - if: github.ref_type == 'tag'
        run: |
          v="$(node -p "require('./wasm/js/package.json').version")"
          test "${GITHUB_REF_NAME}" = "npm-v${v}"
      - if: github.event_name == 'workflow_dispatch'
        run: npm publish --dry-run --access public
  publish:
    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')
    environment: npm
    runs-on: ubuntu-24.04
    steps:
      - run: npm publish --provenance --access public
"""


def self_test() -> None:
    """One good file and one bad file per rule; each bad file must fail with its rule."""
    assert not check_text("good.yml", GOOD), "good file must pass"
    head = "  publish:\n    if: "
    old_if = head + "github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')\n"
    new_if = head + "github.event_name == 'workflow_dispatch' || github.ref_type == 'tag'\n"
    dispatch = GOOD.replace(old_if, new_if)
    problems = check_text("dispatch.yml", dispatch)
    assert any(
        "dispatch.yml:" in p and "rule 1" in p and "workflow_dispatch" in p for p in problems
    ), problems
    no_env = GOOD.replace("    environment: npm\n", "")
    problems = check_text("noenv.yml", no_env)
    assert any("noenv.yml:" in p and "environment: npm" in p for p in problems), problems
    bad_tag = GOOD.replace("tags: ['npm-v*']", "tags: ['v*']")
    problems = check_text("tag.yml", bad_tag)
    assert any("rule 2" in p for p in problems), problems
    no_check = GOOD.replace("npm-v${v}", "npm-x")
    problems = check_text("check.yml", no_check)
    assert any("rule 3" in p for p in problems), problems
    short = GOOD.replace("11bd71901bbe5b1630ceea73d27597364c9af683", "v4")
    problems = check_text("pin.yml", short)
    assert any("pin.yml:" in p and "rule 4" in p for p in problems), problems
    print("check_npm_workflow self-test: 6 cases passed")


def main(argv: list[str]) -> int:
    """Run the self-test or check one workflow file; return the exit code."""
    if "--self-test" in argv:
        self_test()
        return 0
    if len(argv) != 1:
        print("usage: check_npm_workflow.py FILE | --self-test", file=sys.stderr)
        return 2
    path = Path(argv[0])
    problems = check_text(str(path), path.read_text())
    for problem in problems:
        print(problem)
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
