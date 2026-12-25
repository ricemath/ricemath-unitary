"""Generate MATLAB bindings from the C header (standard library only)."""

import argparse
import difflib
import itertools
import pathlib
import re

ROOT = pathlib.Path(__file__).resolve().parents[2]
DEST = ROOT / "matlab/generated"
COPYRIGHT = "% Copyright (c) 2026 Kevin J. Rice\n"


def array_code(typ: str, dims: list[int], value: str, target: str) -> str:
    """Emit typed column-major output from a C row-major numeric field."""
    rows, cols = ([*dims, 1, 1])[:2] if dims else (1, 1)
    scalar = "float" if typ == "float" or typ.endswith("_f32") else "double"
    cls = "mxSINGLE_CLASS" if scalar == "float" else "mxDOUBLE_CLASS"
    complex_output = "complex" in typ
    value += ("[array_row]" if dims else "") + ("[array_col]" if len(dims) > 1 else "")
    code = ""
    parts = (("re", ".re"), ("im", ".im")) if complex_output else (("value", ""),)
    for plane, component in parts:
        dest = target + "_" + plane
        code += f"mxArray *{dest} = mxCreateNumericMatrix({rows}, {cols}, {cls}, mxREAL);\n"
        code += f"for (size_t array_row = 0; array_row < {rows}; ++array_row) {{\n"
        code += f"for (size_t array_col = 0; array_col < {cols}; ++array_col) {{\n"
        code += f"(({scalar} *)mxGetData({dest}))[array_row+{rows}*array_col] = "
        code += f"{value}{component};\n}}}}\n"
    if complex_output:
        code += f"mxArray *{target} = mxCreateCellMatrix(1, 2);\n"
        code += f"mxSetCell({target}, 0, {target}_re); mxSetCell({target}, 1, {target}_im);\n"
    else:
        code += f"mxArray *{target} = {target}_value;\n"
    return code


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
            shape = sizes.replace("RM_UNITARY_MAX_MOVES", "10")
            dims = [int(n) for n in re.findall(r"\[(\w+)\]", shape)]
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
    return code


def slice_code(typ: str, field: str, j: int, suffix: str) -> str:
    """Copy a bounded vector into aligned C storage, retaining its actual length."""
    complex_input = "complex" in typ
    limit = "RM_UNITARY_MAX_DIM"
    if complex_input:
        limit += " * RM_UNITARY_MAX_DIM"
    code = f"size_t {field}_len = require_vector(inputs[{j}], {limit}, "
    code += f"{int(not complex_input)});\n{typ} {field}[{limit}] = {{0}};\n"
    code += f"for (size_t i = 0; i < {field}_len; ++i) {{\n"
    cast = "(float)" if suffix else ""
    if complex_input:
        for component, imaginary in (("re", 0), ("im", 1)):
            code += f"{field}[i].{component} = {cast}number(inputs[{j}], i, {imaginary});\n"
    else:
        code += f"{field}[i] = {cast}number(inputs[{j}], i, 0);\n"
    return code + "}\n"


def argument_code(args: list, inputs: list, suffix: str, structs: dict) -> tuple:
    """Marshal typed inputs and declare outputs."""
    code, params, outputs = "", [], []
    for _, t, ptr, field, dim in args:
        if field == "detail":
            params.append("&detail")
            continue
        if field.endswith("_len"):
            params.append(field)
            continue
        typ = ("float" if t == "double" else t + "_f32" if t in structs else t) if suffix else t
        if any(a[3] == field + "_len" for a in args):
            j = [x[3] for x in inputs].index(field)
            code += slice_code(typ, field, j, suffix)
            params.append(field)
            continue
        code += f"{typ} {field}{dim} = {{0}};\n"
        params.append(field if dim else "&" + field if ptr else field)
        if field.startswith("out"):
            outputs.append((typ, field, dim))
            continue
        j = [x[3] for x in inputs].index(field)
        if t == "size_t":
            code += f"{field} = dimension(inputs[{j}]);\n"
        elif "mat" in t:
            n = int(t.removesuffix("_f32")[-1])
            code += f"require_size(inputs[{j}], {n * n});\n"
            for r, c, component in itertools.product(range(n), range(n), ("re", "im")):
                cast = "(float)" if suffix else ""
                code += f"{field}.m[{r}][{c}].{component} = {cast}"
                code += f"number(inputs[{j}], {r + n * c}, {int(component == 'im')});\n"
        else:
            count = int(dim[1:-1]) if dim else 1
            code += f"require_real(inputs[{j}], {count});\n"
            cast = "(float)" if suffix else ""
            for i in range(count):
                code += f"{field}{f'[{i}]' if dim else ''} = {cast}number(inputs[{j}], {i}, 0);\n"
    return code, params, outputs


def adapters(name: str, args: list, inputs: list, structs: dict) -> str:
    """Generate both precision entry points for one signature."""
    code = ""
    for suffix in ("", "_f32"):
        code += f"static mxArray *call_{name}{suffix}("
        code += "const mxArray *const *inputs, mxArray **error) {\n"
        code += "rm_unitary_error_detail detail = {0};\n"
        segment, params, outputs = argument_code(args, inputs, suffix, structs)
        code += segment
        code += f"int32_t status = rm_unitary_{name}{suffix}({', '.join(params)});\n"
        code += "if (status != 0) { *error = write_error(status, &detail); return NULL; }\n"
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
    return code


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
        if "callback" in signature:
            skipped.append(name)
            continue
        args = re.findall(r"(const )?(\w+) (\*?)(\w+)(\[\d+\])?", signature)
        inputs = [
            a
            for a in args
            if not a[3].startswith("out") and a[3] != "detail" and not a[3].endswith("_len")
        ]
        slices = {a[3][:-4] for a in args if a[3].endswith("_len")}
        cores = [
            ("-Inf" if "complex" in t else "Inf")
            if f in slices
            else -int(t[-1])
            if "mat" in t
            else int(d[1:-1] or 0)
            for _, t, _, f, d in inputs
        ]
        names.append(name)
        code += adapters(name, args, inputs, structs)
        entries.append(f'{{"{name}", {len(inputs)}, call_{name}, call_{name}_f32}}')
        params = ", ".join(a[3] for a in inputs)
        help_inputs = "\n".join(
            f"% {a[3]}: "
            + (
                "flat row-major complex vector (dimensionless)"
                if core == "-Inf"
                else "real phase vector (radians)"
                if core == "Inf"
                else "integer dimension 1..16"
                if a[1] == "size_t"
                else "matrix (dimensionless)"
                if core < 0
                else "real radians"
            )
            + ". Single/double."
            for a, core in zip(inputs, cores, strict=True)
        )
        help_text = f"% {name.upper()} Evaluate {name}.\n% Usage: result = {name}({params}).\n"
        help_text += help_inputs + "\n% Output: numeric or C-field struct.\n"
        help_text += "% [result, err] returns C errors as data; batch shape retained.\n"
        help_text += "% Errors: ricemath:unitary:<kind> with C field, reason and status.\n"
        call = f"ricemath_unitary_call('{name}', [{' '.join(map(str, cores))}], {params})"
        files[f"+ricemath/+unitary/{name}.m"] = (
            f"function varargout = {name}({params})\n{help_text}{COPYRIGHT}"
            f"    [varargout{{1:nargout}}] = {call};\nend\n"
        )
    files["ricemath_unitary_mex_table.h"] = (
        code + "static const Binding bindings[] = {\n" + ",\n".join(entries) + "\n};\n"
    )
    files["miss_hit.cfg"] = "# Generated; wrappers are mechanical.\nenable: false\n"
    files["+ricemath/+unitary/version.m"] = (
        "function result = version()\n% VERSION Return the library version.\n"
        "% Usage: result = ricemath.unitary.version(). No inputs or errors.\n"
        + COPYRIGHT
        + "    result = ricemath_unitary_mex('version');\nend\n"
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
        for name in skipped if args.list_skipped else names:
            print(name)
        return 0
    stale = {str(p.relative_to(DEST)) for p in DEST.rglob("*") if p.is_file()} - files.keys()
    failed = bool(stale)
    print("".join(f"--- {n}\n+++ /dev/null\n@@ stale generated file @@\n" for n in stale), end="")
    for name, expected in files.items():
        path = DEST / name
        actual = path.read_text() if path.exists() else ""
        if args.check and actual != expected:
            failed = True
            before, after = actual.splitlines(keepends=True), expected.splitlines(keepends=True)
            diff = difflib.unified_diff(before, after, fromfile=name, tofile=name)
            print("\n".join(diff))
        elif not args.check:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(expected)
    return int(failed)


if __name__ == "__main__":
    raise SystemExit(main())
