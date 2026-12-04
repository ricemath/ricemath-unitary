"""Generate fixed-size MATLAB bindings from the C header (standard library only)."""

import argparse
import difflib
import pathlib
import re

ROOT = pathlib.Path(__file__).resolve().parents[2]
DEST = ROOT / "matlab/generated"
COPYRIGHT = "% Copyright (c) 2026 Kevin J. Rice\n"


def array_code(typ: str, dims: list[int], value: str, target: str) -> str:
    """Emit typed, column-major numeric output from C row-major fields."""
    rows, cols = ([*dims, 1, 1])[:2] if dims else (1, 1)
    complex_type = "complex" in typ
    cls = "mxSINGLE_CLASS" if typ == "float" or typ.endswith("_f32") else "mxDOUBLE_CLASS"
    mode = "mxCOMPLEX" if complex_type else "mxREAL"
    scalar = "float" if cls == "mxSINGLE_CLASS" else "double"
    code = f"mxArray *{target} = mxCreateNumericMatrix({rows}, {cols}, {cls}, {mode});\n"
    for r in range(rows):
        for c in range(cols):
            access = value + (f"[{r}]" if dims else "") + (f"[{c}]" if len(dims) > 1 else "")
            idx = r + rows * c
            code += f"(({scalar} *)mxGetData({target}))[{idx}] = ({scalar}){access}"
            code += ".re;\n" if complex_type else ";\n"
            if complex_type:
                code += f"(({scalar} *)mxGetImagData({target}))[{idx}] = {access}.im;\n"
    return code.replace("(double)", "")


def writers(structs: dict[str, str]) -> str:
    """Emit struct output conversions."""
    code = ""
    for typ, body in structs.items():
        if typ == "rm_unitary_error_detail":
            continue
        fields = re.findall(r"(\w+) (\w+)((?:\[\w+\])*)", body)
        code += f"static mxArray *write_{typ}(const {typ} *v) {{\n"
        names = ", ".join(f'"{f}"' for _, f, _ in fields)
        code += f"const char *fields[] = {{{names}}};\n"
        code += f"mxArray *result = mxCreateStructMatrix(1, 1, {len(fields)}, fields);\n"
        for ft, field, sizes in fields:
            dims = [
                int(n.replace("RM_UNITARY_MAX_MOVES", "10"))
                for n in re.findall(r"\[(\w+)\]", sizes)
            ]
            if ft in structs and "complex" not in ft:
                if dims:
                    code += f"mxArray *{field} = mxCreateCellMatrix({dims[0]}, 1);\n"
                    code += f"for (mwIndex i = 0; i < {dims[0]}; ++i) "
                    code += f"mxSetCell({field}, i, write_{ft}(&v->{field}[i]));\n"
                else:
                    code += f"mxArray *{field} = write_{ft}(&v->{field});\n"
            else:
                code += array_code(ft, dims, f"v->{field}", field)
            code += f'mxSetField(result, 0, "{field}", {field});\n'
        code += "return result;\n}\n"
    return code.replace("(double)", "")


def argument_code(args: list, inputs: list, suffix: str, structs: dict) -> tuple:
    """Marshal typed inputs and declare outputs."""
    code, params, outputs = "", [], []
    for _, original_type, ptr, field, dim in args:
        t = original_type
        if field == "detail":
            params.append("&detail")
            continue
        t = ("float" if t == "double" else t + "_f32" if t in structs else t) if suffix else t
        code += f"{t} {field}{dim} = {{0}};\n"
        params.append(field if dim else "&" + field if ptr else field)
        if field.startswith("out"):
            outputs.append((t, field, dim))
            continue
        j = [x[3] for x in inputs].index(field)
        if "mat" in t:
            n = int(t.removesuffix("_f32")[-1])
            code += f"require_size(inputs[{j}], {n * n});\n"
            for r in range(n):
                for c in range(n):
                    for component in ("re", "im"):
                        cast = "float" if suffix else "double"
                        code += f"{field}.m[{r}][{c}].{component} = ({cast})"
                        code += f"number(inputs[{j}], {r + n * c}, {int(component == 'im')});\n"
        else:
            count = int(dim[1:-1]) if dim else 1
            code += f"require_real(inputs[{j}], {count});\n"
            for i in range(count):
                code += f"{field}{f'[{i}]' if dim else ''} = ({t})number(inputs[{j}], {i}, 0);\n"
    return code, params, outputs


def adapters(name: str, args: list, inputs: list, structs: dict) -> str:
    """Generate both precision entry points for one signature."""
    code = ""
    for suffix in ("", "_f32"):
        params, outputs = [], []
        code += f"static mxArray *call_{name}{suffix}(const mxArray *const *inputs) {{\n"
        code += "rm_unitary_error_detail detail = {0};\n"
        segment, params, outputs = argument_code(args, inputs, suffix, structs)
        code += segment
        code += f"check_status(rm_unitary_{name}{suffix}({', '.join(params)}), &detail);\n"
        for t, field, dim in outputs:
            if t in structs:
                code += f"mxArray *result_{field} = write_{t}(&{field});\n"
            else:
                code += array_code(t, [int(dim[1:-1])] if dim else [], field, "result_" + field)
        if len(outputs) == 1:
            code += f"return result_{outputs[0][1]};\n}}\n"
        else:
            fields = ", ".join(f'"{f}"' for _, f, _ in outputs)
            code += f"const char *fields[] = {{{fields}}};\n"
            code += f"mxArray *result = mxCreateStructMatrix(1, 1, {len(outputs)}, fields);\n"
            for _, f, _ in outputs:
                code += f'mxSetField(result, 0, "{f}", result_{f});\n'
            code += "return result;\n}\n"
    return code.replace("(double)", "")


def render() -> tuple[dict[str, str], list[str], list[str]]:
    """Parse declarations and generate typed adapters, wrappers, and the dispatch table."""
    header = (ROOT / "capi/include/ricemath_unitary.h").read_text()
    structs = dict(re.findall(r"typedef struct (\w+) \{ (.*?) \} \w+;", header))
    code = "/* Generated by tools/matlab/gen_mex.py; do not edit. */\n" + writers(structs)
    files, names, skipped, entries = {}, [], [], []
    declarations = re.findall(r"int32_t rm_unitary_(\w+)\(([^;]+)\);", header)
    for name, signature in declarations:
        if name.endswith("_f32") or name == "error_kind":
            continue
        if "size_t" in signature or "callback" in signature:
            skipped.append(name)
            continue
        args = re.findall(r"(const )?(\w+) (\*?)(\w+)(\[\d+\])?", signature)
        inputs = [a for a in args if not a[3].startswith("out") and a[3] != "detail"]
        cores = [
            (-int(t[-1]) if "mat" in t else int(d[1:-1]) if d else 0) for _, t, _, _, d in inputs
        ]
        names.append(name)
        code += adapters(name, args, inputs, structs)
        entries.append(f'{{"{name}", {len(inputs)}, call_{name}, call_{name}_f32}}')
        params = ", ".join(a[3] for a in inputs)
        help_inputs = "\n".join(
            f"% {a[3]}: {'matrix (dimensionless)' if core < 0 else 'real radians'}. Single/double."
            for a, core in zip(inputs, cores, strict=True)
        )
        files[f"+ricemath/+unitary/{name}.m"] = (
            f"function result = {name}({params})\n"
            f"% {name.upper()} Evaluate the C library {name} function.\n"
            f"% Usage: result = ricemath.unitary.{name}({params}).\n"
            f"{help_inputs}\n"
            f"% Output: numeric value or struct with C field names; batch shape preserved.\n"
            f"% Errors: ricemath:unitary:<C kind>, with the C error detail text.\n"
            f"{COPYRIGHT}    result = ricemath_unitary_call('{name}', "
            f"[{' '.join(map(str, cores))}], {params});\n"
            "end\n"
        )
    code += "static const Binding bindings[] = {\n" + ",\n".join(entries) + "\n};\n"
    files["ricemath_unitary_mex_table.h"] = code
    files["miss_hit.cfg"] = "# Generated; wrappers are mechanical.\nenable: false\n"
    files["+ricemath/+unitary/version.m"] = (
        f"function result = version()\n"
            f"% VERSION Return the C library version string.\n"
            f"% Usage: result = ricemath.unitary.version(). No inputs or errors.\n"
            f"{COPYRIGHT}    result = ricemath_unitary_mex('version');\n"
        "end\n"
    )
    return files, [*names, "version"], skipped


def main() -> int:
    """Write generated files or check their complete contents without mutation."""
    parser = argparse.ArgumentParser(description=__doc__)
    for flag in ("check", "list", "list-skipped"):
        parser.add_argument("--" + flag, action="store_true")
    args = parser.parse_args()
    files, names, skipped = render()
    if args.list or args.list_skipped:
        print("\n".join(skipped if args.list_skipped else names))
        return 0
    stale = {str(p.relative_to(DEST)) for p in DEST.rglob("*") if p.is_file()} - files.keys()
    failed = bool(stale)
    for name in sorted(stale):
        print(f"--- {name}\n+++ /dev/null\n@@ stale generated file @@")
    for name, expected in files.items():
        path = DEST / name
        actual = path.read_text() if path.exists() else ""
        if args.check and actual != expected:
            failed = True
            print(
                "".join(
                    difflib.unified_diff(
                        actual.splitlines(keepends=True),
                        expected.splitlines(keepends=True),
                        fromfile=name,
                        tofile=name,
                    )
                ),
                end="",
            )
        elif not args.check:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(expected)
    return int(failed)


if __name__ == "__main__":
    raise SystemExit(main())
