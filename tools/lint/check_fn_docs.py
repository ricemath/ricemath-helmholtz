"""Gate check of the rustdoc sections: python3 -I tools/lint/check_fn_docs.py [ROOT].

Each `pub fn` item of ROOT/src/**/*.rs (default ROOT: this repository) needs the sections
`# Usage`, `# Examples` and `# See also` in the `///` block above it, and `# Errors` when its
return type names `Result`. A heading inside a code fence does not count. `pub(crate) fn` and
the other restricted forms are not public. Prints `file:line` and the missing sections, and
exits 1 when any section is missing. Standard library only.
"""

import re
import sys
from collections.abc import Iterator
from pathlib import Path

PUB_FN = re.compile(r'\s*pub\s+(?:(?:const|async|unsafe|extern(?:\s+"[^"]*")?)\s+)*fn\s+(\w+)')
SIGNATURE_MARK = re.compile(r"->|[()\[\]<>{};]|\bwhere\b")
STRING = re.compile(r'"(?:\\.|[^"\\])*"')
REQUIRED = ("Usage", "Examples", "See also")


def returns_result(lines: list[str]) -> bool:
    """Tell whether the signature starting at the first line returns a `Result`."""
    text = " ".join(line.split("//", 1)[0] for line in lines)
    depth, start, end = 0, None, len(text)
    for match in SIGNATURE_MARK.finditer(text):
        mark = match.group()
        if depth == 0 and mark in {"{", ";", "where"}:
            end = match.start()
            break
        if depth == 0 and mark == "->":
            start = match.end()
        elif mark in {"(", "[", "<", "{"}:
            depth += 1
        elif mark in {")", "]", ">", "}"}:
            depth -= 1
    return start is not None and re.search(r"\bResult\b", text[start:end]) is not None


def headings(doc: list[str]) -> set[str]:
    """Return the level-one headings of a doc block, outside its code fences."""
    found = set()
    fence = ""
    for line in doc:
        text = line.strip()
        marker = re.match(r"`{3,}|~{3,}", text)
        if fence:
            if marker and marker.group().startswith(fence) and marker.group() == text:
                fence = ""
        elif marker:
            fence = marker.group()
        elif text.startswith("# "):
            found.add(text[2:].strip())
    return found


def public_functions(lines: list[str]) -> Iterator[tuple[int, str, list[str]]]:
    """Yield the line number, name and doc lines of each `pub fn` item."""
    doc: list[str] = []
    depth = 0
    for number, line in enumerate(lines, start=1):
        text = line.strip()
        if depth or text.startswith("#["):
            code = STRING.sub("", text)
            depth += code.count("[") - code.count("]")
        elif text.startswith("///") and not text.startswith("////"):
            doc.append(text[3:])
        elif text and not text.startswith("//"):
            if match := PUB_FN.match(line):
                yield number, match.group(1), doc
            doc = []


def check(root: Path) -> tuple[list[str], int]:
    """Return the faults of a crate and the number of public functions read."""
    faults = []
    count = 0
    for path in sorted((root / "src").rglob("*.rs")):
        # Generated number forms inherit the plain function documentation.
        if "generated" in path.relative_to(Path("src") if path.is_relative_to(Path("src")) else root / "src").parts:
            continue
        lines = path.read_text(encoding="utf-8").splitlines()
        for number, name, doc in public_functions(lines):
            count += 1
            required: list[str] = list(REQUIRED)
            if returns_result(lines[number - 1 :]):
                required.append("Errors")
            found = headings(doc)
            missing = ", ".join(f"# {section}" for section in required if section not in found)
            if missing:
                where = path.relative_to(root).as_posix()
                faults.append(f"{where}:{number}: pub fn {name} is missing {missing}")
    if not count:
        faults.append("src: no public function found")
    return faults, count


def main() -> int:
    """Check the crate; return the exit code."""
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).resolve().parents[2]
    faults, count = check(root)
    for fault in faults:
        print(f"check_fn_docs: {fault}")
    if faults:
        return 1
    print(f"check_fn_docs: {count} public functions, all sections present")
    return 0


if __name__ == "__main__":
    sys.exit(main())
