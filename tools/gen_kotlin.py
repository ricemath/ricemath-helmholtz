"""Write the Kotlin wrapper files and the function sections of kotlin/README.md.

The input is the Java package, the C headers and docs/pages/functions.md.
Run it with no argument to write the files, or with --check to fail on a difference.
"""

from __future__ import annotations

import importlib.util
import re
import sys
from dataclasses import dataclass
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from types import ModuleType


def load_sibling(name: str) -> ModuleType:
    """Load a module of the folder of this script, also when python3 -I hides that folder."""
    path = Path(__file__).resolve().parent / f"{name}.py"
    spec = importlib.util.spec_from_file_location(name, path)
    if spec is None or spec.loader is None:
        message = f"cannot load {path}"
        raise ImportError(message)
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


check_pages = load_sibling("check_pages")
ROOT = Path(__file__).resolve().parent.parent
JAVA = "com.ricemath.helmholtz"
PACKAGE = "com.ricemath.helmholtz.kotlin"
KOTLIN_DIR = Path("kotlin/src/main/kotlin/com/ricemath/helmholtz/kotlin")
TSV = Path("kotlin/not-in-this-package.tsv")
PAGE = Path("kotlin/README.md")
BEGIN = "<!-- functions:begin -->"
END = "<!-- functions:end -->"
BANNER = "// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.\n"
KEYWORDS = frozenset((
     "as", "break", "class", "continue", "do", "else", "false", "for", "fun", "if", "in",
     "interface", "is", "null", "object", "package", "return", "super", "this", "throw",
     "true", "try", "typealias", "typeof", "val", "var", "when", "while",
))
PRIMITIVE = {
    "double": "Double", "float": "Float", "int": "Int", "long": "Long", "boolean": "Boolean",
}
PRIMITIVE_ARRAY = {
    "double": "DoubleArray", "float": "FloatArray", "int": "IntArray", "long": "LongArray",
}
SIGNATURE = re.compile(r"^    public static (\S+) (\w+)\((.*)\) \{")
RECORD = re.compile(r"^    public record (\w+)\(")


@dataclass(frozen=True)
class Method:
    """One public static method of the Java class."""

    name: str
    returns: str
    params: tuple[tuple[str, str], ...]
    doc: tuple[str, dict[str, str], str]

    @property
    def single(self) -> bool:
        """Tell whether the method uses single precision."""
        text = " ".join(kind for kind, _ in self.params)
        return "float" in text or "F32" in text

    @property
    def measured(self) -> bool:
        """Tell whether the method takes Measured inputs."""
        return self.returns == "Uncertain" and not self.name.endswith("Propagate")


def snake(name: str) -> str:
    """Turn a camelCase name into the C form."""
    return re.sub(r"([A-Z])", lambda m: "_" + m[1].lower(), name)


def camel(name: str) -> str:
    """Turn a C name into the lowerCamelCase form."""
    head, *tail = name.split("_")
    return head + "".join(part[:1].upper() + part[1:] for part in tail)


def kotlin_type(java: str, records: set[str]) -> str:
    """Translate a Java type name."""
    if java.endswith("[][]"):
        return f"Array<{kotlin_type(java[:-2], records)}>"
    if java.endswith("[]"):
        base = java[:-2]
        return PRIMITIVE_ARRAY.get(base) or f"Array<{kotlin_type(base, records)}>"
    if java == "HelmholtzException.Kind":
        return "ErrorKind"
    return PRIMITIVE.get(java, java)


def doc_block(lines: list[str]) -> tuple[str, dict[str, str], str]:
    """Split a Javadoc block into description, parameters and return text."""
    text = " ".join(line.strip().removeprefix("*").strip() for line in lines)
    text = text.replace("/**", "").replace("*/", "").strip()
    parts = re.split(r"\s@(?=param|return|throws)", " " + text)
    description = parts[0].strip()
    params = {}
    returns = ""
    for part in parts[1:]:
        if part.startswith("param "):
            name, _, rest = part[6:].partition(" ")
            params[name] = rest.strip()
        elif part.startswith("return "):
            returns = part[7:].strip()
    return description, params, returns


def parse_java(source: str) -> tuple[list[str], list[Method], dict[str, str]]:
    """Read record names, methods and record descriptions from Helmholtz.java."""
    records: list[str] = []
    descriptions: dict[str, str] = {}
    methods: list[Method] = []
    block: list[str] = []
    for line in source.splitlines():
        stripped = line.strip()
        if stripped.startswith("/**"):
            block = [stripped]
        elif block and not block[-1].endswith("*/"):
            block.append(stripped)
        match = RECORD.match(line)
        if match:
            records.append(match[1])
            descriptions[match[1]] = doc_block(block)[0]
        match = SIGNATURE.match(line)
        if match:
            raw = [p.rsplit(" ", 1) for p in match[3].split(", ") if p]
            params = tuple((kind, name) for kind, name in raw)
            methods.append(Method(match[2], match[1], params, doc_block(block)))
    return records, methods, descriptions


def header_names(root: Path) -> list[str]:
    """Read every C function name from the public headers."""
    names: set[str] = set()
    for header in sorted((root / "capi/include").glob("ricemath_helmholtz*.h")):
        text = header.read_text(encoding="utf-8")
        names.update(re.findall(r"\b(rm_helmholtz_\w+)\(", text))
    return sorted(names)


def c_name(method: Method) -> str:
    """Return the C function that a Java method calls."""
    base = snake(method.name)
    if method.measured:
        return f"rm_helmholtz_{base}_propagate"
    return f"rm_helmholtz_{base}" + ("_f32" if method.single else "")


def unmatched(names: list[str], methods: list[Method]) -> list[tuple[str, str]]:
    """Return each C function that the Java package does not have, with the reason."""
    have = {(m.name, m.single) for m in methods}
    result = []
    for name in names:
        short = name.removeprefix("rm_helmholtz_")
        stem = short.replace("_f32", "")
        if short.endswith(("_ratio", "_i64")):
            reason = "the forms of this language come with its own task"
        elif stem.endswith("_u"):
            reason = "The Java package calls the propagate export; it has no call of the _u form."
        elif (camel(stem), "_f32" in short) in have:
            continue
        elif stem.endswith("_propagate"):
            reason = "The Java package has no single-precision call of the propagate export."
        else:
            reason = "The Java package has no method for this function."
        result.append((name, reason))
    return result


def check_c_names(names: list[str], methods: list[Method]) -> None:
    """Fail when a Java method names no C function of the headers."""
    known = set(names)
    for method in methods:
        if c_name(method) not in known:
            message = f"{method.name}: no C function {c_name(method)} in the headers"
            raise SystemExit(message)


def param_text(method: Method, records: set[str]) -> str:
    """Write the Kotlin parameter list of a method."""
    parts = []
    for kind, name in method.params:
        safe = f"`{name}`" if name in KEYWORDS else name
        text = f"{safe}: {kotlin_type(kind, records)}"
        if name == "correlation":
            text = f"{safe}: Array<DoubleArray>? = null"
        parts.append(text)
    return ", ".join(parts)


def call_text(method: Method) -> str:
    """Write the argument list of the call to the Java method."""
    return ", ".join(f"`{n}`" if n in KEYWORDS else n for _, n in method.params)


def kdoc(method: Method) -> str:
    """Write the KDoc comment of a wrapper function."""
    description, params, returns = method.doc
    lines = ["/**", f" * {description}", " *", f" * C function: `{c_name(method)}`.", " *"]
    lines.extend(f" * @param {name} {params[name]}" for _, name in method.params
                 if name in params)
    if returns:
        lines.append(f" * @return {returns}")
    lines.extend((" * @throws HelmholtzException when the library rejects the call", " */"))
    return "\n".join(lines)


def functions_file(methods: list[Method], records: set[str]) -> str:
    """Write Functions.kt."""
    out = [
        BANNER + f'@file:JvmName("Functions")\n\npackage {PACKAGE}\n',
        f"import {JAVA}.Helmholtz as JavaHelmholtz\n",
    ]
    for method in methods:
        returns = kotlin_type(method.returns, records)
        head = f"fun {method.name}({param_text(method, records)}): {returns} ="
        body = f"    JavaHelmholtz.{method.name}({call_text(method)})"
        out.append(f"{kdoc(method)}\n{head}\n{body}\n")
    return "\n".join(out)


def types_file(records: list[str], descriptions: dict[str, str]) -> str:
    """Write Types.kt."""
    out = [
        BANNER + f'@file:JvmName("Types")\n\npackage {PACKAGE}\n',
        "/** A measured input: a value with its standard deviation. */",
        f"typealias Measured = {JAVA}.Measured\n",
        "/** One result with a standard deviation: value, gradient and warnings. */",
        f"typealias Uncertain = {JAVA}.Uncertain\n",
        "/** The error that a rejected call throws. Read kind(), field() and reason(). */",
        f"typealias HelmholtzException = {JAVA}.HelmholtzException\n",
        "/** The kind of a [HelmholtzException]. */",
        f"typealias ErrorKind = {JAVA}.HelmholtzException.Kind\n",
        "/**",
        " * Make a measured input.",
        " * @param value the measured value",
        " * @param stdDev the standard deviation, zero or more",
        " * @return the input",
        " */",
        "fun measured(value: Double, stdDev: Double = 0.0): Measured = Measured(value, stdDev)\n",
    ]
    out.extend(
        f"/** {descriptions[name]} */\ntypealias {name} = {JAVA}.Helmholtz.{name}\n"
        for name in records
    )
    return "\n".join(out)


def reference_sections(root: Path) -> list[tuple[str, str]]:
    """Read the function sections of docs/pages/functions.md that apply to Kotlin."""
    text = (root / "docs/pages/functions.md").read_text(encoding="utf-8")
    return [
        (name.strip("`"), body)
        for name, body in check_pages.sections(text)
        if "**Languages:** Rust." not in body.splitlines()
    ]


def field(body: str, label: str) -> str:
    """Return the text after a bold label in a section body."""
    match = re.search(rf"\*\*{label}:\*\*[ \t]*([^\n]*)", body)
    return match[1].strip() if match else ""


def cell(text: str) -> str:
    """Make text safe for one table cell."""
    return text.replace("|", "/").replace("\n", " ")


def signature_text(method: Method, records: set[str]) -> str:
    """Write one Kotlin signature for the page."""
    return f"{method.name}({param_text(method, records)}): {kotlin_type(method.returns, records)}"


def forms_of(group: list[Method]) -> str:
    """Name the forms of a function: double, float, measured and propagate."""
    forms = []
    for method in group:
        if method.name.endswith("Propagate"):
            forms.append("`Propagate` arrays")
        elif method.measured:
            forms.append("`Measured`")
        elif method.single:
            forms.append("`Float`")
        else:
            forms.append("`Double`")
    return ", ".join(forms)


def group_methods(methods: list[Method]) -> dict[str, list[Method]]:
    """Group the methods by the function that the user reads about."""
    groups: dict[str, list[Method]] = {}
    for method in methods:
        base = method.name.removesuffix("Propagate")
        groups.setdefault(base, []).append(method)
    return groups


def page_block(root: Path, methods: list[Method], records: set[str]) -> str:
    """Write the function table and the function sections."""
    reference = {check_pages.normalize(n): b for n, b in reference_sections(root)}
    groups = group_methods(methods)
    rows = ["| Function | Forms | Inputs, with units | Result, with unit |", "|---|---|---|---|"]
    sections = []
    for base, group in groups.items():
        body = reference.get(check_pages.normalize(base), "")
        description = group[0].doc[0]
        inputs = field(body, "Inputs") or cell(", ".join(n for _, n in group[0].params))
        result = field(body, "Result") or group[0].doc[2] or description
        plain = field(body, "In plain words") or description
        uncertain = any(m.returns == "Uncertain" for m in group)
        extra = " An `Uncertain` result has the same unit as the plain result." if uncertain else ""
        rows.append(f"| `{base}` | {forms_of(group)} | {cell(inputs)} | {cell(result)}{extra} |")
        signatures = "; ".join(f"`{signature_text(m, records)}`" for m in group)
        sections.append(
            f"### {base}\n\n**In plain words:** {plain}\n\n**Kotlin:** {signatures}\n\n"
            f"**Inputs:** {inputs}\n\n**Result:** {result}\n",
        )
    keys = {check_pages.normalize(b) for b in groups}
    missing = [n for n, _ in reference_sections(root) if check_pages.normalize(n) not in keys]
    note = "Not in this language: " + ", ".join(missing) if missing else ""
    parts = ["\n".join(rows), note, *sections]
    return "\n\n".join(p for p in parts if p)


def build(root: Path) -> dict[Path, str]:
    """Return every generated file, with the page rewritten between its markers."""
    source = (root / "java/src/main/java" / JAVA.replace(".", "/") / "Helmholtz.java")
    records, methods, descriptions = parse_java(source.read_text(encoding="utf-8"))
    names = header_names(root)
    if not names:
        message = "no C function name found in capi/include"
        raise SystemExit(message)
    check_c_names(names, methods)
    record_set = set(records)
    files = {
        KOTLIN_DIR / "Functions.kt": functions_file(methods, record_set),
        KOTLIN_DIR / "Types.kt": types_file(records, descriptions),
        TSV: "".join(f"{n}\t{r}\n" for n, r in unmatched(names, methods)),
    }
    page = (root / PAGE).read_text(encoding="utf-8")
    head, _, rest = page.partition(BEGIN)
    _, _, tail = rest.partition(END)
    if not rest or not tail:
        message = f"{PAGE}: markers {BEGIN} and {END} are missing"
        raise SystemExit(message)
    block = page_block(root, methods, record_set)
    files[PAGE] = f"{head}{BEGIN}\n\n{block}\n\n{END}{tail}"
    return files


def main(argv: list[str]) -> int:
    """Write the files, or with --check compare them and fail on a difference."""
    files = build(ROOT)
    check = "--check" in argv
    status = 0
    for path, text in files.items():
        target = ROOT / path
        current = target.read_text(encoding="utf-8") if target.is_file() else None
        if current == text:
            continue
        if check:
            sys.stderr.write(f"gen_kotlin: {path} differs; run python3 tools/gen_kotlin.py\n")
            status = 1
        else:
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_text(text, encoding="utf-8")
    return status


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
