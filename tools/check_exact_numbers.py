# Exact numbers use integer fractions; cited marks data, exact-ok marks limits or constant tables.
"""Check scoped Rust decimal literals using exact rational arithmetic, without dependencies."""

import re
import sys
from dataclasses import dataclass, field
from fractions import Fraction
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DIGITS = r"[0-9][0-9_]*"
NUMBER = re.compile(
    rf"(?:0[xob][0-9a-fA-F_]+(?:[iu](?:8|16|32|64|128|size))?"
    rf"|{DIGITS}(?:\.(?![.a-zA-Z_])(?:{DIGITS})?)?"
    rf"(?:[eE][+-]?{DIGITS})?(?:_?(?:f(?:32|64)|[iu](?:8|16|32|64|128|size)))?)"
)
ATOM = re.compile(
    r'(?P<raw>(?:br|cr|r)(?P<hash>\#*)".*?"(?P=hash))'
    r"|(?P<string>(?:b|c)?\"(?:\\.|[^\"\\])*\")"
    r"|(?P<char>b?'(?:\\(?:u\{[0-9a-fA-F_]+\}|x[0-9a-fA-F]{2}|.)|[^'\\\n])')"
    r"|(?P<word>(?:r\#)?[a-zA-Z_][a-zA-Z_0-9]*|'[a-zA-Z_][a-zA-Z_0-9]*)",
    re.DOTALL,
)
MARK = re.compile(r"^(cited|exact-ok)(-begin)?:(.*)$")


def blank(text: str) -> str:
    """Hide non-code characters while retaining line boundaries and offsets."""
    return re.sub(r"[^\n]", " ", text)


def block_end(text: str, start: int) -> int:
    """Find the end of a possibly nested Rust block comment."""
    depth = 1
    pos = start + 2
    while pos < len(text) and depth:
        if text.startswith("/*", pos):
            depth += 1
            pos += 2
        elif text.startswith("*/", pos):
            depth -= 1
            pos += 2
        else:
            pos += 1
    return pos


def hidden_span(text: str, pos: int) -> int:
    """Return the end of a block comment, quoted token, or identifier."""
    if text.startswith("/*", pos):
        return block_end(text, pos)
    match = ATOM.match(text, pos)
    return match.end() if match else pos


def lex(text: str) -> tuple[str, dict[int, str]]:
    """Mask comments and nonnumeric tokens, preserving punctuation and decimal text."""
    pieces: list[str] = []
    comments: dict[int, str] = {}
    pos = 0
    line = 1
    while pos < len(text):
        if text.startswith("//", pos):
            end = text.find("\n", pos)
            end = len(text) if end < 0 else end
            comments[line] = text[pos + 2 : end].strip()
        else:
            end = hidden_span(text, pos)
        if end > pos:
            token = text[pos:end]
            pieces.append(blank(token))
        else:
            match = NUMBER.match(text, pos)
            end = match.end() if match else pos + 1
            token = text[pos:end]
            pieces.append(token)
        line += token.count("\n")
        pos = end
    return "".join(pieces), comments


def is_decimal(literal: str) -> bool:
    """Distinguish decimal floats from integer and nondecimal tokens."""
    return not literal.startswith(("0x", "0o", "0b")) and (
        any(char in literal for char in ".eE") or literal.endswith(("f32", "f64"))
    )


def is_exact(literal: str) -> bool:
    """Test whether the decimal's reduced denominator is a power of two."""
    value = re.sub(r"f(?:32|64)$", "", literal).replace("_", "")
    denominator = Fraction(value).denominator
    return denominator & (denominator - 1) == 0


@dataclass
class Marks:
    """Track independent citation and constant-table regions and invalid marks."""

    regions: set[str] = field(default_factory=set)
    errors: list[str] = field(default_factory=list)

    def accept(self, comment: str, where: str) -> bool:
        """Apply a line's mark and report whether its numbers are exempt."""
        if comment in {"cited-end", "exact-ok-end"}:
            self.regions.discard(comment.removesuffix("-end"))
        match = MARK.fullmatch(comment)
        if match:
            kind, begin, reason = match.groups()
            if not reason.strip():
                self.errors.append(f"{where}: {kind}{begin or ''}: requires text")
            elif begin:
                self.regions.add(kind)
            else:
                return True
        return bool(self.regions)


def literals(code: str) -> list[str]:
    """Find decimal tokens, excluding tuple fields, ranges and integer methods."""
    found: list[str] = []
    previous = ""
    pos = 0
    while pos < len(code):
        match = NUMBER.match(code, pos)
        if match:
            literal = match.group()
            if previous != "." and is_decimal(literal):
                found.append(literal)
            previous = literal
            pos = match.end()
        else:
            if code.startswith("..", pos):
                previous = ".."
                pos += 2
            else:
                if not code[pos].isspace():
                    previous = code[pos]
                pos += 1
    return found


def check_text(text: str, path: str) -> list[str]:
    """Return diagnostics for unmarked inexact literals before the test module."""
    code, comments = lex(text)
    marks = Marks()
    original = text.splitlines()
    for line, source in enumerate(code.splitlines(), 1):
        if original[line - 1].strip() == "#[cfg(test)]" and source.strip() == "#[   (    )]":
            break
        where = f"{path}:{line}"
        if marks.accept(comments.get(line, ""), where):
            continue
        marks.errors.extend(
            f"{where}: literal {literal} is not exact; use a fraction or mark"
            for literal in literals(source)
            if not is_exact(literal)
        )
    return marks.errors


def check_scope(root: Path) -> list[str]:
    """Read every listed source, failing on missing files as well as bad literals."""
    errors: list[str] = []
    scope = root / "tools/exact_scope.txt"
    for path in scope.read_text(encoding="utf-8").splitlines():
        if not path.strip():
            continue
        source = root / path
        if not source.is_file():
            errors.append(f"{path}: not a file")
            continue
        errors.extend(check_text(source.read_text(encoding="utf-8"), path))
    return errors


def main() -> int:
    """Run in-memory regression tests or check the repository-relative scope."""
    if sys.argv[1:] == ["--self-test"]:
        self_test()
        return 0
    if sys.argv[1:]:
        print("usage: check_exact_numbers.py [--self-test]")
        return 1
    try:
        errors = check_scope(ROOT)
    except (OSError, UnicodeError) as error:
        print(f"check_exact_numbers: {error}")
        return 1
    if errors:
        print("\n".join(errors))
        return 1
    print("check_exact_numbers: ok")
    return 0


PASS_CASES = (
    "1.0 / 3.0",
    "0.5 + 1.5 + 0.125 + 1e3 + 1e0 + 2.0e1",
    "0.1; // cited: Smith 1990",
    "// cited-begin: Smith 1990\n0.1\n0.2\n// cited-end",
    "1e-18; // exact-ok: stop limit",
    "// exact-ok-begin: formula 4/405\n0.3\n// exact-ok-end",
    "7 + 0xFF + 0b1 + 0o7 + 1_000",
    "pair.0 + pair.1.0; 1..2; 1.max(2); 3u8",
    '"0.1"; // 0.1\n/* 0.1 /* nested 0.1 */ 0.1 */ r#"0.3"#',
    "3f64 + 2_f32 + 1_000.5",
    "#[cfg(test)]\n0.3",
    "fn f<'a>(x: &'a f64) {}",
    "1..2.0; 0..=4.5; pair.12.0; 1_000u32; 0xff_f64; 0b10u8; 0o10usize",
    "1.; 2_f64; 0e-18; 1.25e2; 0.0625_f32",
    "// exact-ok-begin: generator\n0.1\n// exact-ok-end\n0.5",
    "// cited-begin: source\n0.1\n// cited-end\n0.5",
    r"'0'; '.'; '\\'; '\''; '\x30'; '\u{30}'; b'0'; b\"0.1\"; c\"0.1\"",
    'r###"0.1 "# /* 0.1 */ "###; br##"0.1"##; cr"0.1"',
    '"// cited:"; /* // exact-ok: */ 0.5',
    '/*\n#[cfg(test)]\n*/ 0.5',
    'r#"\n#[cfg(test)]\n0.1"#; 0.5',
    "/* level one /* level two /* level three */ */ */ 0.5",
    "#[cfg(test)]\n// cited:",
)
FAIL_CASES = (
    "0.3333333333333333",
    "0.1_f64",
    "0.1f32",
    "1e-7",
    "2.5e-3",
    "3.1_41",
    "1_000.1",
    "1.1e0",
    "0.1; // cited:",
    "0.1; // exact-ok:",
    "// cited-begin:",
    "// cited-begin: source\n0.1\n// cited-end\n0.1",
    "0.1; // note: cited: x",
    "0..0.1",
    "0..=0.1",
    "// exact-ok-begin:",
    "// cited-begin:   ",
    "// exact-ok-begin: source\n0.1\n// exact-ok-end\n0.1",
    '"// cited: source"; 0.1',
    "/* // cited: source */ 0.1",
    '/*\n#[cfg(test)]\n*/ 0.1',
    'r#"\n#[cfg(test)]\n"#; 0.1',
    "fn f<'a>(x: &'a f64) { 0.1 }",
    "// cited-begin: source\n0.1; // exact-ok:",
)


def self_test() -> None:
    """Exercise each required passing and failing form entirely in memory."""
    for text in PASS_CASES:
        assert not check_text(text, "case.rs"), text
    for text in FAIL_CASES:
        assert check_text(text, "case.rs"), text
    assert check_text("\n0.3333333333333333", "case.rs") == [
        "case.rs:2: literal 0.3333333333333333 is not exact; use a fraction or mark"
    ]
    print("check_exact_numbers self-test: ok")


if __name__ == "__main__":
    sys.exit(main())
