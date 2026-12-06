"""Generate the header-driven MEX table and namespace wrappers."""

import argparse
import difflib
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DEST = ROOT / "matlab/generated"
FIXED = {
    "error_kind": ("int32_t", "int32_t code"),
    "error_kind_name": ("const char *", "int32_t code"),
    "version": ("const char *", "void"),
}
OUTPUTS = {
    "error_kind": "int32 array of low-byte kinds, with the input shape.",
    "error_kind_name": "character row for a scalar; cell array with the input shape otherwise.",
    "version": "character row containing the library version.",
}


FIELDS = {"double": "double", "float": "float", "uint32_t": "uint32_t"}


def parse_structs(header: str) -> dict[str, list[tuple[str, str]]]:
    """Return each typedef struct as an ordered list of (type, field) pairs."""
    structs = {}
    for body, name in re.findall(r"typedef struct \w+ \{([^}]*)\} (\w+);", header):
        fields = [tuple(item.strip().rsplit(" ", 1)) for item in body.split(";") if item.strip()]
        structs[name] = [(kind, field) for kind, field in fields if "[" not in field]
    return structs


def parse_call(args: str, structs: dict[str, list[tuple[str, str]]]) -> list[tuple] | None:
    """Return the argument plan of a supported prototype, or None when it is not supported."""
    plan = []
    items = [item.strip() for item in args.split(",")]
    while items:
        item = items.pop(0)
        array = re.fullmatch(r"const (\w+) \* (\w+)", item)
        if array and array[1] in structs and items and items[0] == f"size_t {array[2]}_len":
            fields = structs[array[1]]
            if not all(kind in FIELDS for kind, _ in fields):
                return None
            items.pop(0)
            plan.append(("array", array[2], array[1], fields))
        elif array and array[1] in structs:
            plan.append(("struct", array[2], array[1]))
        elif re.fullmatch(r"(double|float|int32_t) \w+", item):
            plan.append(("scalar", item.split()[1], item.split()[0]))
        elif re.fullmatch(r"(double|float) \* out", item) and items == [DETAIL]:
            plan.append(("out", "out", item.split()[0]))
        elif re.fullmatch(r"rm_helmholtz_\w+ \* out", item) and items == [DETAIL]:
            plan.append(("derivs", "out", item.split()[0]))
        elif item == DETAIL and not items and plan and plan[-1][0] in ("out", "derivs"):
            return plan
        else:
            return None
    return None


DETAIL = "rm_helmholtz_error_detail * detail"


def thunk(name: str, plan: list[tuple]) -> str:
    """Render the C function that marshals the MATLAB inputs of one supported function."""
    decl, body, call = [], [], []
    for pos, step in enumerate(plan, start=1):
        if step[0] == "array":
            _, _, struct, fields = step
            decl += [
                f"    mxArray *h{pos} = NULL;",
                f"    size_t n{pos} = 0;",
            ]
            args = f"prhs[{pos}], {len(fields)}, &n{pos}, &h{pos}"
            body.extend(
                (
                    f"    const double *v{pos} = table_arg({args});",
                    f"    {struct} *t{pos} = mxCalloc(n{pos} + 1U, sizeof(*t{pos}));",
                )
            )
            body.append(f"    for (size_t i = 0; i < n{pos}; ++i) {{")
            for col, (kind, field) in enumerate(fields):
                value = f"v{pos}[i + {col} * n{pos}]"
                value = f"u32_field({value})" if kind == "uint32_t" else f"({kind}){value}"
                body.append(f"        t{pos}[i].{field} = {value};")
            body.append("    }")
            call += [f"t{pos}", f"n{pos}"]
        elif step[0] == "struct":
            body.append(f"    {step[2]} s{pos} = read_{step[2]}(prhs[{pos}]);")
            call.append(f"&s{pos}")
        elif step[0] == "scalar":
            cast = f"({step[2]})" if step[2] == "float" else ""
            value = (
                f"i32_arg(prhs[{pos}])"
                if step[2] == "int32_t"
                else f"{cast}scalar_arg(prhs[{pos}])"
            )
            body.append(f"    const {step[2]} s{pos} = {value};")
            call.append(f"s{pos}")
        else:
            decl.append(f"    {step[2]} out{' = 0' if step[0] == 'out' else ''};")
            call.append("&out")
    release = []
    for n, step in enumerate(plan, 1):
        if step[0] == "array":
            release += [f"    mxFree(t{n});", f"    mxDestroyArray(h{n});"]
    last = plan[-1]
    result = (
        "mxCreateDoubleScalar(out)"
        if last[2] == "double"
        else "single_scalar(out)"
        if last[2] == "float"
        else f"result_{last[2]}(&out)"
    )
    lines = [f"static mxArray *call_{name}(const mxArray *prhs[])", "{", *decl, *body]
    lines += [f"    check_code(rm_helmholtz_{name}({', '.join(call)}, NULL));", *release]
    return "\n".join([*lines, f"    return {result};", "}", ""])


def describe(plan: list[tuple]) -> str:
    """Describe the inputs and output of a supported function for the wrapper help."""
    inputs = []
    for step in plan[:-1]:
        if step[0] == "array":
            cols = ", ".join(field for _, field in step[3])
            inputs.append(f"{step[1]} (N-by-{len(step[3])} real matrix, N <= 64, columns {cols})")
        elif step[0] == "struct":
            inputs.append(f"{step[1]} (scalar struct with C header field names)")
        else:
            inputs.append(f"{step[1]} (real scalar)")
    single = plan[-1][2].endswith(("float", "_f32"))
    shape = "column in C header field order" if plan[-1][0] == "derivs" else "scalar"
    return f"{'; '.join(inputs)}. Output: {'single' if single else 'double'} {shape}"


def struct_helpers(structs: dict[str, list[tuple[str, str]]], plans: dict) -> list[str]:
    """Generate recursive input structs and flattened output columns from the header."""
    lines, readers = [], set()

    def reader(kind: str) -> None:
        if kind in readers:
            return
        readers.add(kind)
        body = [f"static {kind} read_{kind}(const mxArray *input)", "{", f"    {kind} out;"]
        fields = iter(structs[kind])
        for field_type, field in fields:
            value = f'struct_field(input, "{field}")'
            if field_type.startswith("const "):
                term = field_type.split()[1]
                _, length = next(fields)
                args = f"{value}, {len(structs[term])}, &n_{field}, &h_{field}"
                body += [
                    f"    mxArray *h_{field} = NULL;",
                    f"    size_t n_{field} = 0;",
                    f"    (void)table_arg({args});",
                    f"    {term} *v_{field} = mxCalloc(n_{field} + 1U, sizeof(*v_{field}));",
                    f"    const double *p_{field} = mxGetPr(h_{field});",
                    f"    for (size_t i = 0; i < n_{field}; ++i) {{",
                ]
                for col, (ftype, fname) in enumerate(structs[term]):
                    raw = f"p_{field}[i + {col} * n_{field}]"
                    expr = f"u32_field({raw})" if ftype == "uint32_t" else f"({ftype}){raw}"
                    body.append(f"        v_{field}[i].{fname} = {expr};")
                body += [
                    "    }",
                    f"    out.{field} = v_{field};",
                    f"    out.{length} = n_{field};",
                    f"    mxDestroyArray(h_{field});",
                ]
            elif field_type in structs:
                reader(field_type)
                body.append(f"    out.{field} = read_{field_type}({value});")
            else:
                expr = (
                    f"u32_field(scalar_arg({value}))"
                    if field_type == "uint32_t"
                    else f"{'' if field_type == 'double' else '(float)'}scalar_arg({value})"
                )
                body.append(f"    out.{field} = {expr};")
        lines.append("\n".join([*body, "    return out;", "}"]))

    kinds = {step[2] for plan in plans.values() for step in plan if step[0] == "struct"}
    for kind in sorted(kinds):
        reader(kind)
    outputs = {plan[-1][2] for plan in plans.values()} & structs.keys()
    return lines + [result_helper(kind, structs) for kind in sorted(outputs)]


def result_helper(kind: str, structs: dict) -> str:
    """Flatten one output struct recursively in header field order."""

    def members(name: str, prefix: str) -> list[str]:
        return [
            item
            for ft, fn in structs[name]
            for item in (members(ft, f"{prefix}{fn}.") if ft in structs else [f"{prefix}{fn}"])
        ]

    precision = "float" if kind.endswith("_f32") else "double"
    fields = members(kind, "value->")
    cls = "mxSINGLE_CLASS" if precision == "float" else "mxDOUBLE_CLASS"
    values = ", ".join(f"({precision}){f}" for f in fields)
    return "\n".join(
        [
            f"static mxArray *result_{kind}(const {kind} *value)",
            "{",
            f"    mxArray *result = mxCreateNumericMatrix({len(fields)}, 1, {cls}, mxREAL);",
            f"    const {precision} all[] = {{{values}}};",
            "    memcpy(mxGetData(result), all, sizeof(all));",
            "    return result;",
            "}",
        ]
    )


def render() -> tuple[dict[Path, str], list[str], list[str]]:
    """Parse prototypes and produce deterministic generated contents."""
    header = (ROOT / "capi/include/ricemath_helmholtz.h").read_text()
    structs = parse_structs(header)
    prototypes = re.findall(
        r"^(int32_t|const char \*)\s+rm_helmholtz_(\w+)\(([^;]*)\);$", header, re.MULTILINE
    )
    declarations = {name: (result, args) for result, name, args in prototypes}
    for name, signature in FIXED.items():
        if declarations.get(name) != signature:
            msg = f"Fixed interface changed or missing: {name}: {declarations.get(name)}"
            raise ValueError(msg)
    files = {DEST / "miss_hit.cfg": "enable: false\n"}
    table = ["/* Generated by tools/matlab/gen_mex.py; do not edit. */"]
    calls = ["/* Generated by tools/matlab/gen_mex.py; do not edit. */"]
    plans = {n: parse_call(a, structs) for n, (_, a) in declarations.items() if n not in FIXED}
    supported = {name: plan for name, plan in sorted(plans.items()) if plan}
    calls.extend(struct_helpers(structs, supported))
    wrappers = {}
    for name in FIXED:
        arg = "" if FIXED[name][1] == "void" else "code"
        text = "Library version string." if not arg else "C status code (dimensionless int32)."
        given = text if arg else "none."
        wrappers[name] = (arg, f"{text}\n%   Input: {given}\n%   Output: {OUTPUTS[name]}")
        table.append(f'{{"{name}", {int(bool(arg))}, FIXED_{name.upper()}, NULL}},')
    for name, plan in supported.items():
        args = [step[1] for step in plan[:-1]]
        text = f"C function rm_helmholtz_{name}.\n%   Input: {describe(plan)}."
        wrappers[name] = (", ".join(args), text)
        table.append(f'{{"{name}", {len(args)}, FIXED_NONE, call_{name}}},')
        calls.append(thunk(name, plan))
    for name, (arg, text) in wrappers.items():
        files[DEST / f"+ricemath/+helmholtz/{name}.m"] = (
            f"function result = {name}({arg})\n"
            f"% {name.upper()} {text}\n"
            f"%   RESULT = ricemath.helmholtz.{name}({arg})\n"
            "%   Errors: ricemath:helmholtz:<kind> for the C error kind, such as invalid_input.\n"
            "% Copyright (c) 2026 Kevin J. Rice\n\n"
            f"    result = ricemath_helmholtz_call('{name}'{', ' + arg if arg else ''});\nend\n"
        )
    files[DEST / "ricemath_helmholtz_mex_table.h"] = "\n".join(table) + "\n"
    files[DEST / "ricemath_helmholtz_mex_calls.h"] = "\n".join(calls)
    skipped = sorted(name for name in declarations if name not in FIXED and name not in supported)
    return files, [*FIXED, *supported], skipped


def main() -> int:
    """Write, check, or list the generated fixed interface."""
    parser = argparse.ArgumentParser(description=__doc__)
    modes = parser.add_mutually_exclusive_group()
    for flag in ("check", "list", "list-skipped"):
        modes.add_argument(f"--{flag}", action="store_true")
    args = parser.parse_args()
    files, listed, skipped = render()
    if args.list or args.list_skipped:
        names = skipped if args.list_skipped else listed
        print("\n".join(names), end="\n" if names else "")
        return 0
    stale = set(DEST.rglob("*")) - files.keys() if DEST.exists() else set()
    different = False
    for path in sorted(files.keys() | {p for p in stale if p.is_file()}):
        actual = path.read_text() if path.exists() else ""
        expected = files.get(path, "")
        if actual != expected or path not in files:
            different = True
            if args.check:
                if not actual and path not in files:
                    actual = "<empty stale file>\n"
                print(
                    "".join(
                        difflib.unified_diff(
                            actual.splitlines(keepends=True),
                            expected.splitlines(keepends=True),
                            fromfile=str(path.relative_to(ROOT)),
                            tofile="regenerated",
                        )
                    ),
                    end="",
                )
            elif path in files:
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(expected)
            else:
                msg = f"Stale generated file: {path}; rerun with --check to inspect"
                raise ValueError(msg)
    return int(args.check and different)


if __name__ == "__main__":
    raise SystemExit(main())
