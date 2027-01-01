"""Generate WASM form metadata and declarations from the shared number-form index."""

import argparse
import csv
import importlib
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
JS = ROOT / "wasm/js/helmholtz.js"
DTS = ROOT / "wasm/js/helmholtz.d.ts"
sys.path.insert(0, str(ROOT / "tools"))
examples = importlib.import_module("wasm_number_examples")
START = "// BEGIN GENERATED NUMBER FORMS\n"
END = "// END GENERATED NUMBER FORMS\n"


def replace(text: str, body: str) -> str:
    """Replace just the generated region, keeping the plain binding intact."""
    region = START + body + END
    if START in text:
        return text[: text.index(START)] + region + text[text.index(END) + len(END) :]
    return text + "\n" + region


def outputs() -> dict[Path, str]:
    """Read binding signatures and generate only the forms enabled in the index."""
    source, declarations = JS.read_text(), DTS.read_text()
    plain = declarations.split(START)[0]
    rows = {
        r["function"]: r
        for r in csv.DictReader(
            (ROOT / "docs/number-forms.tsv").read_text().splitlines(), delimiter="\t"
        )
    }
    binding_table = source.split("const members = [", 1)[1].split("\n];", 1)[0]
    members = re.findall(r"\['(\w+)', '(\w+)', '[^']*',", binding_table)
    metadata, signatures = [], []
    for member, name in members:
        row = rows.get(name)
        if row is None:
            continue
        match = re.search(r"^  " + member + r"\(([^\n]+)\): ([^;]+);", plain, re.MULTILINE)
        if match is None:
            raise ValueError(member)
        params, result = match.groups()
        mask = [
            i
            for i, p in enumerate(params.split(", "))
            if p.endswith(": number") and not p.startswith(("ice:", "phase:"))
        ]
        endings = []
        for column, suffix in (("f32", "F32"), ("ratio", "Ratio"), ("integer", "I64")):
            if row[column] == "-":
                continue
            if row["ratio"] == "exact":
                message = f"{name}: exact output needs a formula renderer"
                raise ValueError(message)
            endings.append(suffix)
            args = params.split(", ")
            if suffix != "F32":
                for i in mask:
                    kind = ": ExactInput" if suffix == "Ratio" else ": bigint"
                    args[i] = args[i].replace(": number", kind)
            signatures.append(f"  {member}{suffix}({', '.join(args)}): {result};\n")
        metadata.append(f"  ['{member}', {mask}, {endings}],\n")
    js_body = "/** @type {ReadonlyArray<readonly [string, number[], string[]]>} */\n"
    js_body += "const numberForms = [\n"
    js_body += "".join(metadata) + "];\n"
    types = "export type ExactInput = bigint | Readonly<{ num: bigint; den: bigint }>;\n"
    types += "export interface Functions {\n" + "".join(signatures) + "}\n"
    triples = re.findall(r"\['(\w+)', '(\w+)', '([^']*)',", binding_table)
    return {
        JS: replace(source, js_body),
        DTS: replace(declarations, types),
        ROOT / "wasm/tests/generated_number_examples.mjs": examples.render(rows, triples),
    }


def main() -> None:
    """Write generated regions or fail if they differ from the registry."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    for path, text in outputs().items():
        if args.check:
            if path.read_text() != text:
                parser.exit(1, f"{path.relative_to(ROOT)} is stale\n")
        else:
            path.write_text(text)


if __name__ == "__main__":
    main()
