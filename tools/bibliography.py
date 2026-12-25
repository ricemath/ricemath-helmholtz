"""The bibliography register: every public function shows its sources and its method.

Usage: python3 -I tools/bibliography.py --check | --write [--root DIR]

--write makes docs/bibliography/works.bib, docs/pages/bibliography.md, the "# References" part of
the rustdoc of each covered function and the bibliography block of README.md.
--check fails (exit 1) and says what to write when the register is wrong or a written file differs.
Standard library only. The form of the register is in docs/bibliography/README.md.
"""

import re
import sys
import tomllib
from operator import itemgetter
from pathlib import Path
from typing import Any

Entry = dict[str, Any]
Found = dict[str, tuple[Path, int, str | None]]

KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
READS = {"direct", "via", "none"}
READ_ORDER = {"none": 0, "via": 1, "direct": 2}
ROLES = {"formula", "algorithm", "constants", "range", "see-also"}
BIB_TYPE = {"paper": "article", "book": "book", "report": "techreport"}
BIB_KEYS = (
    ("volume", "volume"),
    ("issue", "number"),
    ("pages", "pages"),
    ("publisher", "publisher"),
    ("edition", "edition"),
    ("doi", "doi"),
    ("url", "url"),
)
MARK_A = "<!-- bibliography:start -->"
MARK_B = "<!-- bibliography:end -->"
BASE = "https://github.com/ricemath/ricemath-helmholtz/blob/main/"
FOOTER_AT = "\n---\n**[justanyone.com]"
FN_RE = re.compile(r"^(\s*)pub fn (\w+)")
IMPL_RE = re.compile(r"^impl(?:<[^>]*>)?\s+(?:[\w:]+(?:<[^>]*>)?\s+for\s+)?(\w+)")


class Register:
    """The files of the register, read from a root folder."""

    def __init__(self, root: Path) -> None:
        """Read works.toml, functions.toml, the gap list and the first gap list."""
        reg = root / "docs" / "bibliography"
        self.root = root
        self.works: dict[str, Entry] = tomllib.loads(
            (reg / "works.toml").read_text(encoding="utf-8")
        )
        self.funcs: dict[str, Entry] = tomllib.loads(
            (reg / "functions.toml").read_text(encoding="utf-8")
        )
        modules: Any = self.funcs.pop("modules", [])
        self.modules: list[str] = modules
        self.gaps: dict[str, str] = {}
        path = root / "docs" / "missing-citations.txt"
        if path.exists():
            for line in path.read_text(encoding="utf-8").splitlines():
                name, _, reason = line.partition("\t")
                if name.strip():
                    self.gaps[name.strip()] = reason
        self.first: set[str] = set()
        path = reg / "first-gaps.txt"
        if path.exists():
            self.first = {x.strip() for x in path.read_text(encoding="utf-8").splitlines()}
        self.found = scan(root, self.modules)

    def refs(self, name: str) -> list[dict[str, str]]:
        """Return the refs of an entry."""
        return list(self.funcs[name].get("refs", []))

    def complete(self, name: str, seen: tuple[str, ...] = ()) -> bool:
        """Say whether an entry is complete by the rule of the README."""
        entry = self.funcs.get(name)
        if entry is None or name in seen:
            return False
        kind = entry.get("kind")
        if kind in ("definition", "derived"):
            return True
        if kind == "same-as":
            return self.complete(str(entry.get("of", "")), (*seen, name))
        return any(
            r.get("locator", "") not in ("", "missing") and r.get("read") in ("direct", "via")
            for r in self.refs(name)
        )

    def key_of(self, qname: str, typ: str | None) -> str | None:
        """Return the entry name that covers a function of the code."""
        if qname in self.funcs:
            return qname
        if typ and f"{typ}::*" in self.funcs:
            return f"{typ}::*"
        return None

    def code_names(self) -> set[str]:
        """Return the names of the code, with `Type::*` for each type with methods."""
        names = set(self.found)
        names.update(f"{typ}::*" for (_, _, typ) in self.found.values() if typ)
        return names

    def cite(self, key: str) -> str:
        """Return a short citation of a work: first author, year."""
        work = self.works[key]
        authors = list(work["authors"])
        first = str(authors[0]).split(",")[0]
        return f"{first}{' et al.' if len(authors) > 1 else ''} ({work['year']})"

    def read_words(self, ref: dict[str, str]) -> str:
        """Return the read state of a ref in plain words."""
        if ref["read"] == "direct":
            return f"read directly, at {ref['locator']}"
        if ref["read"] == "via":
            return f"read through {self.cite(ref['via'])}, at {ref['locator']}"
        return "not read; the locator is missing"


def scan(root: Path, modules: list[str]) -> Found:
    """Find the public functions of the covered modules: name to (file, line index, type)."""
    found: Found = {}
    for module in modules:
        path = root / "src" / f"{module}.rs"
        if not path.exists():
            continue
        current = None
        for i, line in enumerate(path.read_text(encoding="utf-8").splitlines()):
            if line.startswith("#[cfg(test)]"):
                break
            impl = IMPL_RE.match(line)
            if impl:
                current = impl.group(1)
            elif line.startswith("}"):
                current = None
            fn = FN_RE.match(line)
            if fn:
                indent, name = fn.groups()
                typ = current if indent else None
                found[f"{typ}::{name}" if typ else name] = (path, i, typ)
    return found


def anchors(root: Path, rel: str) -> set[str]:
    """Return the anchors of the headings of a Markdown file."""
    result: set[str] = set()
    path = root / rel
    if path.exists():
        for line in path.read_text(encoding="utf-8").splitlines():
            head = re.match(r"^#{2,6}\s+(.*?)\s*$", line)
            if head:
                text = re.sub(r"[^a-z0-9_ -]", "", head.group(1).lower().replace("`", ""))
                result.add(text.replace(" ", "-"))
    return result


def ref_errors(reg: Register, name: str) -> list[str]:
    """Check the refs of one entry."""
    errs = []
    for ref in reg.refs(name):
        if ref.get("work") not in reg.works:
            errs.append(
                f"{name}: ref names work '{ref.get('work')}' that is not in works.toml; add it"
            )
        if ref.get("read") not in READS:
            errs.append(f"{name}: ref read must be direct, via or none")
        if ref.get("role") not in ROLES:
            errs.append(f"{name}: ref role must be one of {sorted(ROLES)}")
        if ref.get("read") == "via" and ref.get("via") not in reg.works:
            errs.append(f"{name}: a via ref needs `via` = the key of the work that was read")
        if ref.get("read") in ("direct", "via") and ref.get("locator", "") in ("", "missing"):
            errs.append(f"{name}: a direct or via ref needs a locator (page, equation or section)")
        if ref.get("read") == "none" and ref.get("locator") != "missing":
            errs.append(f'{name}: a ref with read none has locator "missing"')
    return errs


def entry_errors(reg: Register, name: str) -> list[str]:
    """Check one entry of functions.toml."""
    entry = reg.funcs[name]
    errs = []
    if name not in reg.code_names():
        errs.append(f"{name}: no such public function in src/ for the covered modules; remove it")
    kind = entry.get("kind")
    if kind not in KINDS:
        errs.append(f"{name}: kind must be one of {sorted(KINDS)}")
    if kind == "same-as":
        if entry.get("of") not in reg.funcs:
            errs.append(f"{name}: same-as needs `of` = the name of an entry")
        if entry.get("refs"):
            errs.append(f"{name}: a same-as entry has no refs")
    else:
        rel, _, head = str(entry.get("method", "")).partition("#")
        if not rel or not head:
            errs.append(f'{name}: needs method = "docs/methods/<module>.md#<heading>"')
        elif head not in anchors(reg.root, rel):
            errs.append(f"{name}: heading #{head} is missing in {rel}; write a section for it")
    return errs + ref_errors(reg, name)


def gap_errors(reg: Register) -> list[str]:
    """Check the gap list against the entries and the first gap list."""
    errs = []
    for name in sorted(reg.funcs):
        done = reg.complete(name)
        if done and name in reg.gaps:
            errs.append(f"{name}: complete, so remove it from docs/missing-citations.txt")
        if not done and name not in reg.gaps:
            errs.append(
                f"{name}: not complete; add `{name}<TAB>reason` to docs/missing-citations.txt "
                "or give it a ref with a locator and read direct or via"
            )
    for name in sorted(reg.gaps):
        if name not in reg.first:
            errs.append(f"{name}: gap name is not in docs/bibliography/first-gaps.txt")
        if name not in reg.code_names() and name not in reg.funcs:
            errs.append(f"{name}: gap name does not exist in src/; remove it from the gap list")
    return errs


def coverage_errors(reg: Register) -> list[str]:
    """Check that each public function has an entry or is in the gap list."""
    return [
        f'{qname}: public function has no entry; add ["{qname}"] to '
        "docs/bibliography/functions.toml (or a line with the reason to "
        "docs/missing-citations.txt)"
        for qname, (_, _, typ) in sorted(reg.found.items())
        if reg.key_of(qname, typ) is None and qname not in reg.gaps
    ]


def spec_errors(reg: Register) -> list[str]:
    """Check each spec citation with `work:`: the work exists and read is not above the register."""
    errs: list[str] = []
    best: dict[str, int] = {}
    for name in reg.funcs:
        for ref in reg.refs(name):
            order = READ_ORDER.get(ref.get("read", "none"), 0)
            best[ref.get("work", "")] = max(best.get(ref.get("work", ""), 0), order)
    for path in sorted((reg.root / "spec").glob("*.yaml")):
        text = path.read_text(encoding="utf-8")
        for raw in re.split(r"^  - source:", text, flags=re.MULTILINE)[1:]:
            block = raw.split("\nvalidation:")[0]
            work = re.search(r"^\s+work:\s*(\S+)", block, re.MULTILINE)
            read = re.search(r"^\s+read:\s*(\S+)", block, re.MULTILINE)
            if not work:
                continue
            key = work.group(1)
            if key not in reg.works:
                errs.append(f"{path.name}: citation names work '{key}' that is not in works.toml")
            elif READ_ORDER.get(read.group(1) if read else "none", 0) > best.get(key, 0):
                errs.append(f"{path.name}: citation of '{key}' says read more than the register")
    return errs


def references_block(reg: Register, key: str, indent: str) -> list[str]:
    """Return the `# References` lines of the rustdoc of one function."""
    entry = reg.funcs[key]
    lines = ["# References", ""]
    if entry["kind"] == "same-as":
        lines.append(f"Same method as `{entry['of']}`; its entry holds the sources.")
    else:
        done = reg.complete(key)
        lines.append(f"- Method: `{entry['method']}`.")
        status = (
            f"complete ({entry['kind']})" if done else "gap, listed in `docs/missing-citations.txt`"
        )
        lines.append(f"- Status: {status}.")
        lines.extend(
            f"- {reg.cite(r['work'])}, role {r['role']}: {reg.read_words(r)}."
            for r in reg.refs(key)
        )
        if not reg.refs(key) and not done:
            lines.append("- No source was read for this method.")
    return [f"{indent}/// {x}".rstrip() for x in lines]


def rewrite_one(reg: Register, lines: list[str], idx: int, key: str) -> None:
    """Replace the References part of the doc block above line `idx`, in place."""
    match = FN_RE.match(lines[idx])
    if match is None:
        return
    indent = match.group(1)
    top = idx
    while top > 0 and lines[top - 1].lstrip().startswith("#["):
        top -= 1
    start = top
    while start > 0 and lines[start - 1].lstrip().startswith("///"):
        start -= 1
    block = lines[start:top]
    for j, text in enumerate(block):
        if text.strip() == "/// # References":
            block = block[:j]
            break
    if block:
        lines[start:top] = block + references_block(reg, key, indent)


def source_files(reg: Register) -> dict[Path, str]:
    """Return the expected text of each covered source file with its References parts."""
    by_file: dict[Path, list[tuple[int, str]]] = {}
    for qname, (path, idx, typ) in reg.found.items():
        key = reg.key_of(qname, typ)
        if key:
            by_file.setdefault(path, []).append((idx, key))
    out = {}
    for path, items in by_file.items():
        lines = path.read_text(encoding="utf-8").splitlines()
        for idx, key in sorted(items, reverse=True):
            rewrite_one(reg, lines, idx, key)
        out[path] = "\n".join(lines) + "\n"
    return out


def bib_text(reg: Register) -> str:
    """Return the BibTeX text of the register."""
    chunks = []
    for key, work in reg.works.items():
        kind = BIB_TYPE.get(str(work["kind"]), "misc")
        fields = [
            ("author", " and ".join(work["authors"])),
            ("title", work["title"]),
            ("year", str(work["year"])),
        ]
        if work.get("container"):
            fields.append(("journal" if kind == "article" else "howpublished", work["container"]))
        fields.extend((bk, str(work[k])) for k, bk in BIB_KEYS if work.get(k))
        fields.append(("note", f"checked: {work['checked']}"))
        body = ",\n".join(f"  {k} = {{{v}}}" for k, v in fields)
        chunks.append(f"@{kind}{{{key},\n{body}\n}}\n")
    return "\n".join(chunks)


def work_line(work: Entry) -> str:
    """Return the citation line of a work for the bibliography page."""
    text = f"{', '.join(work['authors'])} ({work['year']}). {work['title']}."
    if work.get("container"):
        vol = f" {work['volume']}" if work.get("volume") else ""
        iss = f"({work['issue']})" if work.get("issue") else ""
        pages = f", {work['pages']}" if work.get("pages") else ""
        text += f" {work['container']}{vol}{iss}{pages}."
    if work.get("publisher"):
        text += f" {work['publisher']}."
    return text


def page_text(reg: Register) -> str:
    """Return the text of docs/pages/bibliography.md."""
    use: dict[str, list[tuple[str, dict[str, str]]]] = {}
    for name in reg.funcs:
        for ref in reg.refs(name):
            use.setdefault(ref["work"], []).append((name, ref))
    out = [
        "# Bibliography",
        "",
        "Each work of the register, the functions that use it and its read state. A work with the",
        'state "not read" supports no claim: its functions stay in `docs/missing-citations.txt`',
        "until the work is read or the method is derived in full.",
        "",
    ]
    for key, work in reg.works.items():
        out += [f"## {key}", "", work_line(work)]
        if work.get("doi"):
            out.append(f"DOI: {work['doi']}")
        out.append(f"Publication data checked: {work['checked']}.")
        rows = use.get(key, [])
        out += ["", "Functions that use it:" if rows else "No function uses it yet."]
        out.extend(
            f"- `{n}`: role {r['role']}; {reg.read_words(r)}."
            for n, r in sorted(rows, key=itemgetter(0))
        )
        out.append("")
    return "\n".join(out)


def sources_line(reg: Register, key: str) -> str:
    """Return the `**Sources:**` line of one function for the functions page."""
    entry = reg.funcs[key]
    if entry["kind"] == "same-as":
        return f"**Sources:** same method as [`{entry['of']}`](#{entry['of']})."
    rel, _, head = str(entry["method"]).partition("#")
    parts = [f"method in [{rel}]({BASE}{rel}#{head})"]
    if reg.complete(key):
        parts.append(f"complete ({entry['kind']})")
    else:
        parts.append("gap: no source that was read supports it yet")
    parts.extend(f"{reg.cite(r['work'])}: {reg.read_words(r)}" for r in reg.refs(key))
    return "**Sources:** " + "; ".join(parts) + "."


def functions_page(reg: Register) -> str | None:
    """Return docs/pages/functions.md with one Sources line in each covered section."""
    path = reg.root / "docs" / "pages" / "functions.md"
    if not path.exists():
        return None
    keys = {q: reg.key_of(q, typ) for q, (_, _, typ) in reg.found.items()}
    out: list[str] = []
    current = None
    fenced = False
    for line in path.read_text(encoding="utf-8").splitlines():
        fenced ^= line.startswith("```")
        is_head = not fenced and re.match(r"^#{1,6} ", line) is not None
        if is_head:
            close_section(reg, out, current)
            head = re.match(r"^### (\S+)$", line)
            current = keys.get(head.group(1)) if head else None
        if not line.startswith("**Sources:**"):
            out.append(line)
    close_section(reg, out, current)
    return "\n".join(out) + "\n"


def close_section(reg: Register, out: list[str], current: str | None) -> None:
    """End a section of the functions page: one blank line, or the Sources line and one blank."""
    while out and out[-1] == "":
        out.pop()
    if current is not None:
        out += ["", sources_line(reg, current)]
    if out:
        out.append("")


def readme_text(reg: Register) -> str | None:
    """Return the text of README.md with the bibliography block, or None without a README."""
    path = reg.root / "README.md"
    if not path.exists():
        return None
    text = path.read_text(encoding="utf-8")
    done = sum(1 for n in reg.funcs if reg.complete(n))
    block = (
        f"{MARK_A}\nSources and methods: {done} of {len(reg.funcs)} register entries are "
        f"complete; {len(reg.gaps)} are in the gap list. "
        f"See [the bibliography](docs/pages/bibliography.md).\n{MARK_B}"
    )
    if MARK_A in text and MARK_B in text:
        return text[: text.index(MARK_A)] + block + text[text.index(MARK_B) + len(MARK_B) :]
    # The page check wants the footer last: put the block before it.
    footer = text.rfind(FOOTER_AT)
    if footer >= 0:
        return text[:footer].rstrip("\n") + "\n\n" + block + "\n" + text[footer:]
    return text.rstrip("\n") + "\n\n" + block + "\n"


def expected_files(reg: Register) -> dict[Path, str]:
    """Return every file that --write makes, with its text."""
    files = {
        reg.root / "docs" / "bibliography" / "works.bib": bib_text(reg),
        reg.root / "docs" / "pages" / "bibliography.md": page_text(reg),
    }
    files.update(source_files(reg))
    page = functions_page(reg)
    if page is not None:
        files[reg.root / "docs" / "pages" / "functions.md"] = page
    readme = readme_text(reg)
    if readme is not None:
        files[reg.root / "README.md"] = readme
    return files


def file_errors(reg: Register) -> list[str]:
    """Check that each written file is what --write gives."""
    try:
        files = expected_files(reg)
    except (KeyError, AttributeError, TypeError) as exc:
        return [f"cannot build the written files ({exc!r}); fix the entries above first"]
    errs = []
    for path, text in files.items():
        have = path.read_text(encoding="utf-8") if path.exists() else None
        if have != text:
            rel = path.relative_to(reg.root)
            errs.append(
                f"{rel}: differs from what --write gives; run tools/bibliography.py --write"
            )
    return errs


def check(root: Path) -> list[str]:
    """Return every fault of the register."""
    reg = Register(root)
    errs = coverage_errors(reg)
    for name in sorted(reg.funcs):
        errs += entry_errors(reg, name)
    return errs + gap_errors(reg) + spec_errors(reg) + file_errors(reg)


def write(root: Path) -> int:
    """Write the generated files."""
    for path, text in expected_files(Register(root)).items():
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")
    return 0


def main(argv: list[str]) -> int:
    """Run the command line."""
    root = Path(__file__).resolve().parent.parent
    if "--root" in argv:
        root = Path(argv[argv.index("--root") + 1]).resolve()
    if "--write" in argv:
        return write(root)
    if "--check" in argv:
        errs = check(root)
        for err in errs:
            sys.stderr.write(f"bibliography: {err}\n")
        if errs:
            return 1
        sys.stdout.write("bibliography: ok\n")
        return 0
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
