"""Check shared user-page text and public Rust function coverage."""

import argparse
import re
from pathlib import Path

BASE = "https://github.com/ricemath/ricemath-helmholtz/blob/main/"
LANGUAGES = "**Languages:** " + " | ".join(
    f"[{label}]({BASE}{path})"
    for label, path in (
        ("Rust", "README.md"), ("Go", "go/README.md"), ("Python", "python/README.md"),
        ("JavaScript and TypeScript", "wasm/js/README.md"), ("C", "docs/c-api.md"),
        ("R", "r/README.md"),
        ("Perl", "docs/perl.md"),
        ("Java", "java/README.md"),
        ("Ada", "docs/ada.md"),
        ("Kotlin", "kotlin/README.md"),
        ("Fortran", "fortran/README.md"),
        ("COBOL", "cobol/README.md"),
        ("MATLAB and Octave", "docs/matlab.md"),
        ("C# and .NET", "csharp/README.md"),
        ("Excel", "docs/excel.md"),
        ("PHP", "php/README.md"),
        ("Swift", "swift/README.md"),
        ("Visual Basic", "vb/README.md"),
    )
)
FOOTER = (
    "---\n**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, "
    "who makes this library.\n\nCopyright (c) 2026 Kevin J. Rice. Licensed under the "
    f"[MIT licence]({BASE}LICENSE-MIT) or the [Apache Licence 2.0]({BASE}LICENSE-APACHE), "
    "at your option.\n\n<!-- user-page -->"
)
BANNED = (
    "factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture",
    "route O", "route X", "not yet published", "names no overlap",
)
PREPARATION = "<!-- package: in preparation -->"
LABELS = ("In plain words", "Inputs", "Result", "It fails when", "Method")
REGISTRY_NEGATIVE = re.compile(
    r"\bnot\s+(?:yet\s+)?(?:on|in)\s+(?:nuget|maven\s+central|npm|cpan|pypi|crates\.io)\b",
    re.IGNORECASE,
)


def registry_faults(path: str, text: str) -> list[str]:
    """Name user pages that claim a registry lacks a package."""
    if "<!-- user-page -->" not in text.splitlines():
        return []
    if REGISTRY_NEGATIVE.search(text):
        return [f"{path}: package availability must use install-first wording"]
    return []


def normalize(name: str) -> str:
    """Ignore case, underscores and Go's constructor prefix."""
    return re.sub(r"^new", "", name.replace("_", "").casefold())


def public_functions(root: Path) -> set[str]:
    """Read public modules, root reexports and caller-visible inherent/Float methods."""
    lib = (root / "src/lib.rs").read_text(encoding="utf-8")
    modules = {"lib"} | set(re.findall(r"^pub (?:mod|use) (\w+)", lib, re.MULTILINE))
    names = set()
    for module in sorted(modules):
        source = (root / f"src/{module}.rs").read_text(encoding="utf-8")
        owner = ""
        for line in source.split("#[cfg(test)]", 1)[0].splitlines():
            if line.startswith("impl"):
                match = re.match(r"impl(?:<.*>)?\s+(\w+)", line)
                owner = match[1] if match else ""
            if line == "}":
                owner = ""
            match = re.match(r"(\s*)pub fn (\w+)", line)
            if match:
                names.add(f"{owner}::{match[2]}" if owner and match[1] else match[2])
            if module == "float" and line.startswith("macro_rules!"):
                break
            if module == "float" and re.match(r"    fn \w+", line):
                names.add("Float::" + re.search(r"fn (\w+)", line)[1])
    return names


def sections(text: str) -> list[tuple[str, str]]:
    """Return function headings and their bodies, retaining duplicate headings."""
    return re.findall(r"^### ([^\n]+)\n(.*?)(?=^#{1,3} |\Z)", text, re.MULTILINE | re.DOTALL)


def plain(body: str) -> str:
    """Read exactly one plain-words paragraph, including wrapped lines."""
    match = re.search(r"\*\*In plain words:\*\*[ \t]*(?:\n[ \t]*)?"
                      r"((?!\*\*)\S[^\n]*(?:\n(?!\s*$|\*\*|#)[^\n]+)*)", body)
    return match[1].strip() if match else ""


def check_page(path: str, text: str, reference: dict[str, str]) -> list[str]:
    """Return named faults for one marked language page."""
    if "<!-- user-page -->" not in text.splitlines():
        return []
    faults = []
    navigation = text.splitlines()
    for label, value in (("Languages line", LANGUAGES), ("footer", FOOTER)):
        if (value not in navigation if label == "Languages line"
                else not text.rstrip().endswith(value)):
            faults.append(f"{path}: missing {label}")
    special = Path(path).name in {"functions.md", "under-construction.md"}
    if not special and "## Release notes" not in text.splitlines():
        faults.append(f"{path}: missing Release notes")
    main = text.split("\n## Technical notes\n", 1)
    if len(main) > 1 and re.search(r"^## ", main[1], re.MULTILINE):
        faults.append(f"{path}: Technical notes must be the last section")
    faults.extend(f"{path}: banned text {word}" for word in BANNED
                  if word.casefold() in main[0].casefold())
    if Path(path).name == "under-construction.md":
        return faults
    if PREPARATION in text.splitlines():
        return faults
    return faults + check_functions(path, main[0], reference)


def check_functions(path: str, text: str, reference: dict[str, str]) -> list[str]:
    """Compare documented function prose and explicit omissions with the shared page."""
    faults = []
    documented = {}
    for name, body in sections(text):
        key = normalize(name.strip("`"))
        if key in reference:
            if key in documented:
                faults.append(f"{path}: duplicate function {name}")
            documented[key] = plain(body)
            if documented[key] != reference[key] or not documented[key]:
                faults.append(f"{path}: changed or missing In plain words for {name}")
    omitted = {normalize(name.strip(" `")) for line in text.splitlines()
               if line.startswith("Not in this language: ")
               for name in re.split(r"[,\s]+", line.removeprefix("Not in this language: ")) if name}
    faults.extend(f"{path}: missing function section {key}"
                  for key in sorted(reference.keys() - documented.keys() - omitted))
    return faults


def check_sections(root: Path, path: Path, bodies: list[tuple[str, str]]) -> list[str]:
    """Check that each public function has one section with all labels."""
    faults = []
    for name in sorted(public_functions(root)):
        matches = [body for header, body in bodies if header == name]
        if len(matches) != 1:
            faults.append(f"{path.relative_to(root)}: expected one section for {name}")
        for body in matches:
            faults.extend(f"{path.relative_to(root)}: {name} missing {label}"
                          for label in LABELS
                          if not re.search(rf"\*\*{label}:\*\*\s*\S", body)
                          or (label == "In plain words" and not plain(body)))
    return faults


def check_guide(root: Path) -> list[str]:
    """Check the uncertainty guide page and its links."""
    faults = []
    guide = root / "docs/guide/numbers-with-an-uncertainty.md"
    if (root / "docs/guide").is_dir():
        if not guide.is_file():
            faults.append("docs/guide/numbers-with-an-uncertainty.md: missing page")
        else:
            guide_text = guide.read_text(encoding="utf-8")
            faults.extend(f"docs/guide/numbers-with-an-uncertainty.md: banned text {word}"
                          for word in BANNED if word.casefold() in guide_text.casefold())
            faults.extend(f"{name}: missing link to numbers-with-an-uncertainty"
                          for name in ("docs/guide/index.md", "docs/pages/functions.md")
                          if "numbers-with-an-uncertainty" not in
                          (root / name).read_text(encoding="utf-8"))
    return faults


def check_finished(root: Path, texts: dict[str, str]) -> list[str]:
    """Fail when a page calls a language under construction although its FOLDER/README.md exists."""
    faults = []
    for label, path in re.findall(r"\[([^\]]+)\]\(" + re.escape(BASE) + r"([^)#]+)", LANGUAGES):
        if path.endswith("README.md") and (root / path).is_file():
            name = label.removesuffix(" (under construction)")
            for page, text in sorted(texts.items()):
                if f"[{name} (under construction)]" in text:
                    faults.append(f"{page}: {name} is finished but called under construction")
    return faults


def check(root: Path) -> list[str]:
    """Check canonical coverage, required fields and all marked pages."""
    path = root / "docs/pages/functions.md"
    if not path.is_file():
        return ["docs/pages/functions.md: missing canonical page"]
    text = path.read_text(encoding="utf-8")
    bodies = sections(text)
    reference = {normalize(name): plain(body) for name, body in bodies}
    rust_only = {normalize(name) for name, body in bodies
                 if "**Languages:** Rust." in body.splitlines()}
    faults = [] if "<!-- user-page -->" in text.splitlines() else [f"{path}: missing marker"]
    faults.extend(check_sections(root, path, bodies))
    faults.extend(check_guide(root))
    paths = {root / p for p in
             ("java/README.md", "csharp/README.md", "README.md", "python/README.md",
              "wasm/js/README.md", "go/README.md", "r/README.md", "cobol/README.md",
              "fortran/README.md", "kotlin/README.md", "php/README.md",
              "swift/README.md", "vb/README.md")}
    # A page in this list must carry the marker, so its function check cannot be skipped.
    for required in ("docs/ada.md",):
        page = root / required
        if not page.is_file() or "<!-- user-page -->" not in page.read_text(
                encoding="utf-8").splitlines():
            faults.append(f"{required}: missing user-page marker")
        paths.add(page)
    texts = {str(page.relative_to(root)): page.read_text(encoding="utf-8")
             for page in sorted(paths) if page.is_file()}
    faults.extend(check_finished(root, texts))
    paths.update((root / "docs").glob("*.md"))
    paths.update((root / "docs/pages").glob("*.md"))
    for page in sorted(paths):
        if page.is_file():
            page_text = page.read_text(encoding="utf-8")
            faults.extend(registry_faults(str(page.relative_to(root)), page_text))
            faults.extend(check_page(str(page.relative_to(root)),
                                     page_text,
                                     reference if page in {path, root / "README.md"} else
                                     {key: value for key, value in reference.items()
                                      if key not in rust_only}))
    return faults


def self_test() -> None:
    """Given marked pages, reject missing sections, prose, footer and banned text."""
    reference = {"rafterlength": "Tells you how long to cut a rafter."}
    body = "### RafterLength\n**In plain words:** Tells you how long to cut a rafter.\n\n"
    page = f"{LANGUAGES}\n\n{body}## Release notes\n\n{FOOTER}\n"
    assert not check_page("example.md", page, reference)
    for old, new, fault in (
        (body, "", "missing function"), ("cut a rafter.", "cut wood.", "changed or missing"),
        ("**In plain words:** Tells you how long to cut a rafter.",
         "**In plain words:**", "changed or missing"),
        ("who makes this library.", "", "footer"),
        ("## Release notes", "fixture\n## Release notes", "banned text"),
        (LANGUAGES, "", "Languages line"), ("## Release notes", "", "Release notes"),
    ):
        errors = check_page("example.md", page.replace(old, new), reference)
        assert any("example.md:" in error and fault in error for error in errors), errors
    for name in ("rafter_length", "rafterLength", "NewRafterLength"):
        assert not check_page("example.md", page.replace("RafterLength", name), reference)
    omitted = page.replace(body, "Not in this language: rafter_length\n\n")
    assert not check_page("example.md", omitted, reference)
    assert not plain("**In plain words:**\n\n**Inputs:** none")
    assert check_page("example.md", page.replace(body, body * 2), reference)
    technical = page.replace("## Release notes",
                             "## Release notes\n\n## Technical notes\nfixture")
    assert not check_page("example.md", technical, reference)
    assert check_page("example.md", technical + "\n## Later\n", reference)
    assert not check_page("unmarked.md", "fixture", reference)
    # Given a marked page with a function that has no section and no omission line, then it fails.
    two = reference | {"other": "Tells you how long to cut a joist."}
    assert any("missing function section other" in e for e in check_page("example.md", page, two))
    assert not check_page("example.md", page.replace(
        "## Release notes", "Not in this language: `other`\n\n## Release notes", 1), two)
    # Given a page that calls the finished Java language under construction, then it fails.
    root = Path(__file__).resolve().parents[1]
    wrong = f"[Java (under construction)]({BASE}docs/pages/under-construction.md#java)"
    assert check_finished(root, {"example.md": wrong})
    assert not check_finished(root, {"example.md": LANGUAGES})
    # Given an in-preparation page without function text, it passes; without the line it fails.
    prep = page.replace(body, f"{PREPARATION}\nThe X package is in preparation.\n\n")
    assert not check_page("kotlin/README.md", prep, reference)
    assert check_page("kotlin/README.md", prep.replace(PREPARATION, ""), reference)
    # Given a user page with a registry availability claim, when checked, then the page is named.
    bad_registry = "<!-- user-page -->\nThe package is not on NuGet yet."
    assert registry_faults("sample/README.md", bad_registry) == [
        "sample/README.md: package availability must use install-first wording"
    ]
    assert not registry_faults("sample/README.md", "<!-- user-page -->\ndotnet add package X")
    print("check_pages: self-test passed")


def main() -> int:
    """Run the requested check without third-party packages."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        self_test()
        return 0
    faults = check(Path(__file__).resolve().parents[1])
    for fault in faults:
        print(f"check_pages: {fault}")
    return int(bool(faults))


if __name__ == "__main__":
    raise SystemExit(main())
