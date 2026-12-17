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


class Multi(list):
    """The plan of a function with vector inputs, a shared component count and several outputs."""


def parse_multi(args: str, structs: dict[str, list[tuple[str, str]]]) -> Multi | None:
    """Return the plan of a mixture prototype (vectors, struct arrays, output pointers), or None."""
    plan = Multi()
    items = [item.strip() for item in args.split(",")]
    if not items or items[-1] != DETAIL:
        return None
    items.pop()
    while items:
        item = items.pop(0)
        vec = re.fullmatch(r"const (double|float) \* (\w+)", item)
        arr = re.fullmatch(r"const (\w+) \* (\w+)", item)
        outvec = re.fullmatch(r"(double|float) \* (\w+)", item)
        outstruct = re.fullmatch(r"(\w+) \* (\w+)", item)
        if vec:
            plan.append(("vec", vec[2], vec[1]))
        elif item == "size_t n":
            plan.append(("count", "n", "size_t"))
        elif arr and arr[1] in structs and items and items[0] == "size_t n":
            flat = all(kind in FIELDS for kind, _ in structs[arr[1]])
            plan.append(("shared", arr[2], arr[1], structs[arr[1]], flat))
        elif arr and arr[1] in structs and items and items[0] == f"size_t {arr[2]}_len":
            items.pop(0)
            flat = all(kind in FIELDS for kind, _ in structs[arr[1]])
            plan.append(("array" if flat else "cells", arr[2], arr[1], structs[arr[1]]))
        elif arr and arr[1] in structs:
            plan.append(("struct", arr[2], arr[1]))
        elif re.fullmatch(r"(double|float) \w+", item):
            plan.append(("scalar", item.split()[1], item.split()[0]))
        elif outvec:
            plan.append(("outvec", outvec[2], outvec[1]))
        elif outstruct and outstruct[1] in structs:
            plan.append(("outstruct", outstruct[2], outstruct[1]))
        else:
            return None
    if not any(step[0] in ("outvec", "outstruct") for step in plan):
        return None
    return plan


def thunk_multi(name: str, plan: Multi) -> str:
    """Render the C function of a mixture prototype; the result is a struct of the outputs."""
    body, outs, call, pos = [], [], [], 0
    for step in plan:
        kind, field = step[0], step[1]
        if kind in ("outvec", "outstruct"):
            if kind == "outvec":
                outs.append(f"    {step[2]} *o_{field} = mxCalloc(cnt + 1U, sizeof(*o_{field}));")
            else:
                outs.append(f"    {step[2]} o_{field};")
                outs.append(f"    (void)memset(&o_{field}, 0, sizeof(o_{field}));")
            call.append(f"o_{field}" if kind == "outvec" else f"&o_{field}")
            continue
        if kind == "count":
            call.append("cnt")
            continue
        pos += 1
        tag = str(pos)
        src = f"prhs[{pos - 1}]"
        if kind == "vec":
            body += [
                f"    const mxArray *h_{tag} = real_input({src}, \"vector must be full real numeric\");",
                f"    const size_t cnt = mxGetNumberOfElements({src});",
                "    if (cnt > RM_HELMHOLTZ_MAX_COMPONENTS) {",
                '        invalid("more than 8 components");',
                "    }",
                f"    {step[2]} *v_{tag} = mxCalloc(cnt + 1U, sizeof(*v_{tag}));",
                "    for (size_t i = 0; i < cnt; ++i) {",
                f"        v_{tag}[i] = ({step[2]})mxGetPr(h_{tag})[i];",
                "    }",
            ]
            call.append(f"v_{tag}")
        elif kind == "shared" and step[4]:
            body += unpack(src, tag, step[2], step[3], "    ")
            body += [f"    if (n_{tag} != cnt) {{", '        invalid("table rows must equal the component count");', "    }"]
            call.append(f"v_{tag}")
        elif kind == "shared":
            body += [
                f"    if (!mxIsCell({src}) || mxGetNumberOfElements({src}) != cnt) {{",
                '        invalid("argument must be a cell array with one struct per component");',
                "    }",
                f"    {step[2]} *v_{tag} = mxCalloc(cnt + 1U, sizeof(*v_{tag}));",
                "    for (size_t i = 0; i < cnt; ++i) {",
                f"        v_{tag}[i] = read_{step[2]}(mxGetCell({src}, (mwIndex)i));",
                "    }",
            ]
            call.append(f"v_{tag}")
        elif kind == "array":
            body += unpack(src, tag, step[2], step[3], "    ")
            call += [f"v_{tag}", f"n_{tag}"]
        elif kind == "cells":
            body += [
                f"    if (!mxIsCell({src}) || mxGetNumberOfElements({src}) > 28U) {{",
                '        invalid("argument must be a cell array of at most 28 structs");',
                "    }",
                f"    const size_t n_{tag} = mxGetNumberOfElements({src});",
                f"    {step[2]} *v_{tag} = mxCalloc(n_{tag} + 1U, sizeof(*v_{tag}));",
                f"    for (size_t i = 0; i < n_{tag}; ++i) {{",
                f"        v_{tag}[i] = read_{step[2]}(mxGetCell({src}, (mwIndex)i));",
                "    }",
            ]
            call += [f"v_{tag}", f"n_{tag}"]
        elif kind == "struct":
            body.append(f"    {step[2]} s{pos} = read_{step[2]}({src});")
            call.append(f"&s{pos}")
        else:
            cast = f"({step[2]})" if step[2] == "float" else ""
            body.append(f"    const {step[2]} s{pos} = {cast}scalar_arg({src});")
            call.append(f"s{pos}")
    fields = [step for step in plan if step[0] in ("outvec", "outstruct")]
    names = ", ".join(f'"{step[1]}"' for step in fields)
    build = []
    for step in fields:
        if step[0] == "outvec":
            cls = "mxSINGLE_CLASS" if step[2] == "float" else "mxDOUBLE_CLASS"
            build += [
                f"    mxArray *r_{step[1]} = mxCreateNumericMatrix((mwSize)cnt, 1, {cls}, mxREAL);",
                f"    if (cnt > 0U) {{",
                f"        (void)memcpy(mxGetData(r_{step[1]}), o_{step[1]}, cnt * sizeof(*o_{step[1]}));",
                "    }",
            ]
        else:
            build.append(f"    mxArray *r_{step[1]} = result_{step[2]}(&o_{step[1]});")
        build.append(f'    mxSetField(result, 0, "{step[1]}", r_{step[1]});')
    build.insert(0, f"    mxArray *result = mxCreateStructMatrix(1, 1, {len(fields)}, names);")
    lines = [f"static mxArray *call_{name}(const mxArray *prhs[])", "{"]
    lines += ["    rm_helmholtz_error_detail detail = {0};", *body, *outs]
    lines.append(f"    const char *names[] = {{{names}}};")
    lines.append(f"    check_code(rm_helmholtz_{name}({', '.join(call)}, &detail), &detail);")
    return "\n".join([*lines, *build, "    return result;", "}", ""])


def describe_multi(plan: Multi) -> str:
    """Describe the inputs and outputs of a mixture function for the wrapper help."""
    inputs = "; ".join(
        f"{s[1]} ({s[0]}, see docs/c-api.md)" for s in plan if s[0] not in ("count", "outvec", "outstruct")
    )
    outputs = ", ".join(s[1] for s in plan if s[0] in ("outvec", "outstruct"))
    return f"{inputs}. Output: struct with fields {outputs}"


def unpack(src: str, tag: str, term: str, fields: list, indent: str) -> list[str]:
    """Emit C that copies a term table into a calloc'd array of structs."""
    lines = []
    for col, (kind, field) in enumerate(fields):
        raw = f"p_{tag}[i + {col} * n_{tag}]"
        value = f"u32_field({raw})" if kind == "uint32_t" else f"({kind}){raw}"
        lines.append(f"{indent}    v_{tag}[i].{field} = {value};")
    return [
        f"{indent}mxArray *h_{tag} = NULL;",
        f"{indent}size_t n_{tag} = 0;",
        f"{indent}(void)table_arg({src}, {len(fields)}, &n_{tag}, &h_{tag});",
        f"{indent}{term} *v_{tag} = mxCalloc(n_{tag} + 1U, sizeof(*v_{tag}));",
        f"{indent}const double *p_{tag} = mxGetPr(h_{tag});",
        f"{indent}for (size_t i = 0; i < n_{tag}; ++i) {{",
        *lines,
        f"{indent}}}",
    ]


def thunk(name: str, plan: list[tuple]) -> str:
    """Render the C function that marshals the MATLAB inputs of one supported function."""
    decl, body, call = [], [], []
    for pos, step in enumerate(plan, start=1):
        if step[0] == "array":
            _, _, struct, fields = step
            body += unpack(f"prhs[{pos}]", str(pos), struct, fields, "    ")
            call += [f"v_{pos}", f"n_{pos}"]
        elif step[0] == "struct":
            body.append(f"    {step[2]} s{pos} = read_{step[2]}(prhs[{pos}]);")
            call.append(f"&s{pos}")
        elif step[0] == "scalar":
            cast = f"({step[2]})" if step[2] == "float" else ""
            value = f"{'i32_arg' if step[2] == 'int32_t' else cast + 'scalar_arg'}(prhs[{pos}])"
            body.append(f"    const {step[2]} s{pos} = {value};")
            call.append(f"s{pos}")
        else:
            decl.append(f"    {step[2]} out{' = 0' if step[0] == 'out' else ''};")
            call.append("&out")
    last = plan[-1]
    scalars = {"double": "mxCreateDoubleScalar(out)", "float": "single_scalar(out)"}
    result = scalars.get(last[2], f"result_{last[2]}(&out)")
    decl.append("    rm_helmholtz_error_detail detail = {0};")
    lines = [f"static mxArray *call_{name}(const mxArray *prhs[])", "{", *decl, *body]
    lines.append(f"    check_code(rm_helmholtz_{name}({', '.join(call)}, &detail), &detail);")
    return "\n".join([*lines, f"    return {result};", "}", ""])


def describe(plan: list[tuple]) -> str:
    """Describe the inputs and output of a supported function for the wrapper help."""
    inputs = "; ".join(f"{step[1]} ({step[0]}, see docs/c-api.md)" for step in plan[:-1])
    single = "single" if plan[-1][2].endswith(("float", "_f32")) else "double"
    return f"{inputs}. Output: {single} {'column' if plan[-1][0] == 'derivs' else 'scalar'}"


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
                body += unpack(value, field, term, structs[term], "    ")
                body += [f"    out.{field} = v_{field};", f"    out.{length} = n_{field};"]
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

    kinds = {
        step[2]
        for plan in plans.values()
        for step in plan
        if step[0] in ("struct", "cells") or (step[0] == "shared" and not step[4])
    }
    for kind in sorted(kinds):
        reader(kind)
    outputs = {plan[-1][2] for plan in plans.values() if not isinstance(plan, Multi)}
    outputs |= {s[2] for p in plans.values() if isinstance(p, Multi) for s in p if s[0] == "outstruct"}
    outputs &= structs.keys()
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
        r"^(int32_t|const char \*)\s+rm_helmholtz_(\w+)\(([^;]*)\);$",
        header,
        re.MULTILINE,
    )
    declarations = {name: (result, args) for result, name, args in prototypes}
    for name, signature in FIXED.items():
        if declarations.get(name) != signature:
            msg = f"Fixed interface changed or missing: {name}: {declarations.get(name)}"
            raise ValueError(msg)
    files = {DEST / "miss_hit.cfg": "enable: false\n"}
    table = ["/* Generated by tools/matlab/gen_mex.py; do not edit. */"]
    calls = ["/* Generated by tools/matlab/gen_mex.py; do not edit. */"]
    plans = {
        n: parse_call(a, structs) or parse_multi(a, structs)
        for n, (_, a) in declarations.items()
        if n not in FIXED
    }
    supported = {name: plan for name, plan in sorted(plans.items()) if plan}
    calls.extend(struct_helpers(structs, supported))
    wrappers = {}
    for name in FIXED:
        arg = "" if FIXED[name][1] == "void" else "code"
        text = "Library version string." if not arg else "C status code (dimensionless int32)."
        given = text if arg else "none."
        wrappers[name] = (
            arg,
            f"{text}\n%   Input: {given}\n%   Output: {OUTPUTS[name]}",
        )
        table.append(f'{{"{name}", {int(bool(arg))}, FIXED_{name.upper()}, NULL}},')
    for name, plan in supported.items():
        multi = isinstance(plan, Multi)
        steps = [x for x in plan if x[0] not in ("count", "outvec", "outstruct")] if multi else plan[:-1]
        args = [step[1] for step in steps]
        text = f"C function rm_helmholtz_{name}.\n%   Input: {describe_multi(plan) if multi else describe(plan)}."
        wrappers[name] = (", ".join(args), text)
        table.append(f'{{"{name}", {len(args)}, FIXED_NONE, call_{name}}},')
        calls.append(thunk_multi(name, plan) if multi else thunk(name, plan))
    for name, (arg, text) in wrappers.items():
        files[DEST / f"+ricemath/+helmholtz/{name}.m"] = (
            f"function varargout = {name}({arg})\n"
            f"% {name.upper()} {text}\n"
            f"%   [RESULT, ERR] = ricemath.helmholtz.{name}({arg})\n"
            "%   One output throws ricemath:helmholtz:<kind> for a C status; "
            "two outputs return ERR.\n"
            "% Copyright (c) 2026 Kevin J. Rice\n\n"
            f"    [varargout{{1:max(nargout, 1)}}] = "
            f"ricemath_helmholtz_call('{name}'{', ' + arg if arg else ''});\nend\n"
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
