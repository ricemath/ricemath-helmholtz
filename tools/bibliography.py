#!/usr/bin/env python3
"""The bibliography register: every public function shows its sources and its method.

Usage: python3 -I tools/bibliography.py --check | --write [--root DIR]

--write makes docs/bibliography/works.bib, docs/pages/bibliography.md, the "# References" part of the
rustdoc of each covered function and the bibliography block of README.md.
--check fails (exit 1) and says what to write when the register is wrong or a written file differs.
Standard library only. The form of the register is in docs/bibliography/README.md.
"""
import re
import sys
import tomllib
from pathlib import Path

KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
READS = {"direct", "via", "none"}
ROLES = {"formula", "algorithm", "constants", "range", "see-also"}
BIB_TYPE = {"paper": "article", "book": "book", "report": "techreport"}
MARK_A = "<!-- bibliography:start -->"
MARK_B = "<!-- bibliography:end -->"
FN_RE = re.compile(r"^(\s*)pub fn (\w+)")
IMPL_RE = re.compile(r"^impl(?:<[^>]*>)?\s+(?:[\w:]+(?:<[^>]*>)?\s+for\s+)?(\w+)")


def load(root):
    reg = root / "docs" / "bibliography"
    works = tomllib.loads((reg / "works.toml").read_text(encoding="utf-8"))
    funcs = tomllib.loads((reg / "functions.toml").read_text(encoding="utf-8"))
    modules = funcs.pop("modules", [])
    gaps = {}
    path = root / "docs" / "missing-citations.txt"
    if path.exists():
        for line in path.read_text(encoding="utf-8").splitlines():
            if line.strip():
                name, _, reason = line.partition("\t")
                gaps[name] = reason
    first = set()
    path = reg / "first-gaps.txt"
    if path.exists():
        first = {x.strip() for x in path.read_text(encoding="utf-8").splitlines() if x.strip()}
    return works, funcs, modules, gaps, first


def scan(root, modules):
    """The public functions of the covered modules: {qualified name: (file, line index, type or None)}."""
    found = {}
    for module in modules:
        path = root / "src" / f"{module}.rs"
        if not path.exists():
            continue
        lines = path.read_text(encoding="utf-8").splitlines()
        current = None
        for i, line in enumerate(lines):
            if line.startswith("#[cfg(test)]"):
                break
            m = IMPL_RE.match(line)
            if m:
                current = m.group(1)
            elif line.startswith("}"):
                current = None
            m = FN_RE.match(line)
            if m:
                indent, name = m.groups()
                typ = current if indent else None
                found[f"{typ}::{name}" if typ else name] = (path, i, typ)
    return found


def entry_for(funcs, qname, typ):
    if qname in funcs:
        return qname
    if typ and f"{typ}::*" in funcs:
        return f"{typ}::*"
    return None


def anchors(root, rel):
    path = root / rel
    result = set()
    if path.exists():
        for line in path.read_text(encoding="utf-8").splitlines():
            m = re.match(r"^#{2,6}\s+(.*?)\s*$", line)
            if m:
                text = re.sub(r"[^a-z0-9_ -]", "", m.group(1).lower().replace("`", ""))
                result.add(text.replace(" ", "-"))
    return result


def is_complete(funcs, name, seen=()):
    e = funcs.get(name)
    if e is None or name in seen:
        return False
    kind = e.get("kind")
    if kind in ("definition", "derived"):
        return True
    if kind == "same-as":
        return is_complete(funcs, e.get("of", ""), seen + (name,))
    return any(r.get("locator", "") not in ("", "missing") and r.get("read") in ("direct", "via")
               for r in e.get("refs", []))


def names_of(found, funcs):
    """Registry names that a code name maps to."""
    return {entry_for(funcs, q, t) for q, (_, _, t) in found.items()} - {None}


def check(root):
    works, funcs, modules, gaps, first = load(root)
    found = scan(root, modules)
    errs = []
    covered = set()
    for qname, (path, _, typ) in sorted(found.items()):
        key = entry_for(funcs, qname, typ)
        if key is None:
            if qname not in gaps:
                errs.append(f"{qname}: public function has no entry; add [\"{qname}\"] to docs/bibliography/functions.toml "
                            f"(or a line to docs/missing-citations.txt with the reason)")
            continue
        covered.add(key)
    code_names = {q for q in found} | {f"{t}::*" for (_, _, t) in found.values() if t}
    for name, e in sorted(funcs.items()):
        if name not in code_names:
            errs.append(f"{name}: no such public function in src/ for the covered modules; remove the entry")
        kind = e.get("kind")
        if kind not in KINDS:
            errs.append(f"{name}: kind must be one of {sorted(KINDS)}")
        if kind == "same-as":
            if e.get("of") not in funcs:
                errs.append(f"{name}: same-as needs `of` = the name of an entry")
            if e.get("refs"):
                errs.append(f"{name}: a same-as entry has no refs")
        else:
            method = e.get("method", "")
            rel, _, head = method.partition("#")
            if not rel or not head:
                errs.append(f"{name}: needs method = \"docs/methods/<module>.md#<heading>\"")
            elif head not in anchors(root, rel):
                errs.append(f"{name}: heading #{head} is missing in {rel}; write a section for it")
        for ref in e.get("refs", []):
            w = ref.get("work")
            if w not in works:
                errs.append(f"{name}: ref names work '{w}' that is not in works.toml; add it")
            if ref.get("read") not in READS:
                errs.append(f"{name}: ref read must be direct, via or none")
            if ref.get("role") not in ROLES:
                errs.append(f"{name}: ref role must be one of {sorted(ROLES)}")
            if ref.get("read") == "via" and ref.get("via") not in works:
                errs.append(f"{name}: a via ref needs `via` = the key of the work that was read")
            if ref.get("read") in ("direct", "via") and ref.get("locator", "") in ("", "missing"):
                errs.append(f"{name}: a direct or via ref needs a locator (page, equation or section)")
            if ref.get("read") == "none" and ref.get("locator") != "missing":
                errs.append(f"{name}: a ref with read none has locator \"missing\"")
        done = is_complete(funcs, name)
        if done and name in gaps:
            errs.append(f"{name}: complete, so remove it from docs/missing-citations.txt")
        if not done and name not in gaps:
            errs.append(f"{name}: not complete; add `{name}<TAB>reason` to docs/missing-citations.txt "
                        f"or give it a ref with a locator and read direct or via")
    for name in sorted(gaps):
        if name not in first:
            errs.append(f"{name}: gap name is not in docs/bibliography/first-gaps.txt (the gap list only gets shorter)")
        if name not in code_names and name not in funcs:
            errs.append(f"{name}: gap name does not exist in src/; remove the line from docs/missing-citations.txt")
    errs += spec_errors(root, works, funcs)
    errs += file_errors(root, works, funcs, found)
    return errs


def spec_errors(root, works, funcs):
    """A spec citation with `work:` names a work of the register; its read may not say more."""
    errs = []
    best = {}
    for e in funcs.values():
        for r in e.get("refs", []):
            order = {"none": 0, "via": 1, "direct": 2}
            best[r.get("work")] = max(best.get(r.get("work"), 0), order.get(r.get("read"), 0))
    spec_dir = root / "spec"
    if not spec_dir.is_dir():
        return errs
    for path in sorted(spec_dir.glob("*.yaml")):
        text = path.read_text(encoding="utf-8")
        for block in re.split(r"^  - source:", text, flags=re.MULTILINE)[1:]:
            block = block.split("\nvalidation:")[0]
            w = re.search(r"^\s+work:\s*(\S+)", block, re.MULTILINE)
            r = re.search(r"^\s+read:\s*(\S+)", block, re.MULTILINE)
            if not w:
                continue
            key = w.group(1)
            if key not in works:
                errs.append(f"{path.name}: citation names work '{key}' that is not in works.toml")
                continue
            said = {"none": 0, "via": 1, "direct": 2}.get(r.group(1) if r else "none", 0)
            if said > best.get(key, 0):
                errs.append(f"{path.name}: citation of '{key}' says read more than the register; lower it")
    return errs


def cite(works, key):
    w = works[key]
    first = w["authors"][0].split(",")[0]
    return f"{first}{' et al.' if len(w['authors']) > 1 else ''} ({w['year']})"


def read_words(ref, works):
    if ref["read"] == "direct":
        return f"read directly, at {ref['locator']}"
    if ref["read"] == "via":
        return f"read through {cite(works, ref['via'])}, at {ref['locator']}"
    return "not read; the locator is missing"


def references_block(works, funcs, key, indent):
    e = funcs[key]
    lines = ["# References", ""]
    if e["kind"] == "same-as":
        lines.append(f"Same method as `{e['of']}`; its entry holds the sources.")
    else:
        lines.append(f"- Method: `{e['method']}`.")
        if is_complete(funcs, key):
            lines.append(f"- Status: complete ({e['kind']}).")
        else:
            lines.append("- Status: gap, listed in `docs/missing-citations.txt`.")
        for r in e.get("refs", []):
            lines.append(f"- {cite(works, r['work'])}, role {r['role']}: {read_words(r, works)}.")
        if not e.get("refs") and not is_complete(funcs, key):
            lines.append("- No source was read for this method.")
    return [f"{indent}/// {x}".rstrip() for x in lines]


def rewrite_source(root, works, funcs, found):
    """The expected text of each covered source file with its References blocks."""
    out = {}
    by_file = {}
    for qname, (path, idx, typ) in found.items():
        key = entry_for(funcs, qname, typ)
        if key:
            by_file.setdefault(path, []).append((idx, key))
    for path, items in by_file.items():
        lines = path.read_text(encoding="utf-8").splitlines()
        for idx, key in sorted(items, reverse=True):
            indent = FN_RE.match(lines[idx]).group(1)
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
            if not block:
                continue
            lines[start:top] = block + references_block(works, funcs, key, indent)
        out[path] = "\n".join(lines) + "\n"
    return out


def bib_text(works):
    chunks = []
    for key, w in works.items():
        kind = BIB_TYPE.get(w["kind"], "misc")
        fields = [("author", " and ".join(w["authors"])), ("title", w["title"]), ("year", str(w["year"]))]
        if w.get("container"):
            fields.append(("journal" if kind == "article" else "howpublished", w["container"]))
        for k, bk in (("volume", "volume"), ("issue", "number"), ("pages", "pages"), ("publisher", "publisher"),
                      ("edition", "edition"), ("doi", "doi"), ("url", "url")):
            if w.get(k):
                fields.append((bk, str(w[k])))
        fields.append(("note", f"checked: {w['checked']}"))
        body = ",\n".join(f"  {k} = {{{v}}}" for k, v in fields)
        chunks.append(f"@{kind}{{{key},\n{body}\n}}\n")
    return "\n".join(chunks)


def users(funcs):
    use = {}
    for name, e in funcs.items():
        for r in e.get("refs", []):
            use.setdefault(r["work"], []).append((name, r))
    return use


def page_text(works, funcs):
    use = users(funcs)
    out = ["# Bibliography", "",
           "Each work of the register, the functions that use it and its read state. A work with the state",
           "\"not read\" supports no claim: its functions stay in `docs/missing-citations.txt` until the work is read",
           "or the method is derived in full.", ""]
    for key, w in works.items():
        out += [f"## {key}", "", f"{', '.join(w['authors'])} ({w['year']}). {w['title']}."]
        if w.get("container"):
            vol = f" {w['volume']}" if w.get("volume") else ""
            iss = f"({w['issue']})" if w.get("issue") else ""
            pages = f", {w['pages']}" if w.get("pages") else ""
            out[-1] += f" {w['container']}{vol}{iss}{pages}."
        if w.get("publisher"):
            out[-1] += f" {w['publisher']}."
        if w.get("doi"):
            out.append(f"DOI: {w['doi']}")
        out.append(f"Publication data checked: {w['checked']}.")
        rows = use.get(key, [])
        if rows:
            out += ["", "Functions that use it:"]
            for name, r in sorted(rows):
                out.append(f"- `{name}`: role {r['role']}; {read_words(r, works)}.")
        else:
            out += ["", "No function uses it yet."]
        out.append("")
    return "\n".join(out)


def readme_block(funcs, gaps):
    total = len(funcs)
    done = sum(1 for n in funcs if is_complete(funcs, n))
    return (f"{MARK_A}\nSources and methods: {done} of {total} register entries are complete; "
            f"{len(gaps)} are in the gap list. See [the bibliography](docs/pages/bibliography.md).\n{MARK_B}")


def readme_text(root, funcs, gaps):
    path = root / "README.md"
    if not path.exists():
        return None
    text = path.read_text(encoding="utf-8")
    block = readme_block(funcs, gaps)
    if MARK_A in text and MARK_B in text:
        a = text.index(MARK_A)
        b = text.index(MARK_B) + len(MARK_B)
        return text[:a] + block + text[b:]
    # The page check wants the footer last: put the block before it.
    footer = text.rfind("\n---\n**[justanyone.com]")
    if footer >= 0:
        return text[:footer].rstrip("\n") + "\n\n" + block + "\n" + text[footer:]
    return text.rstrip("\n") + "\n\n" + block + "\n"


def expected_files(root, works, funcs, found):
    _, _, _, gaps, _ = load(root)
    files = {root / "docs" / "bibliography" / "works.bib": bib_text(works),
             root / "docs" / "pages" / "bibliography.md": page_text(works, funcs)}
    files.update(rewrite_source(root, works, funcs, found))
    readme = readme_text(root, funcs, gaps)
    if readme is not None:
        files[root / "README.md"] = readme
    return files


def file_errors(root, works, funcs, found):
    errs = []
    try:
        files = expected_files(root, works, funcs, found)
    except (KeyError, AttributeError, TypeError) as exc:
        return [f"cannot build the written files ({exc!r}); fix the entries above first"]
    for path, text in files.items():
        have = path.read_text(encoding="utf-8") if path.exists() else None
        if have != text:
            errs.append(f"{path.relative_to(root)}: differs from what --write gives; run tools/bibliography.py --write")
    return errs


def write(root):
    works, funcs, modules, _, _ = load(root)
    found = scan(root, modules)
    for path, text in expected_files(root, works, funcs, found).items():
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")
    return 0


def main(argv):
    root = Path(__file__).resolve().parent.parent
    if "--root" in argv:
        root = Path(argv[argv.index("--root") + 1]).resolve()
    if "--write" in argv:
        return write(root)
    if "--check" in argv:
        errs = check(root)
        for e in errs:
            print(f"bibliography: {e}", file=sys.stderr)
        if errs:
            return 1
        print("bibliography: ok")
        return 0
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
