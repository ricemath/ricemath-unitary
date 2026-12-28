"""Generate the PHP binding from the C header (standard library only).

It writes php/src/declarations.h, php/src/Unitary.php, php/src/Results.php and the function
part of php/README.md. Use --check to compare the files with the generated text.
"""

import re
import sys
from dataclasses import dataclass
from itertools import starmap
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADER = ROOT / "capi/include/ricemath_unitary.h"
PREFIX = "rm_unitary_"
BEGIN = "<!-- functions:begin -->"
END = "<!-- functions:end -->"
BANNER = "DO NOT EDIT: made by tools/gen_php.py from capi/include/ricemath_unitary.h."
HANDLED = {"error_kind", "error_kind_name", "version"}
SCALARS = {"double", "float"}
ANGLE_NAMES = ("angles", "weyl_coordinates", "from_weyl", "weyl_chamber", "kak_decompose")
ANGLE_ARGS = {"theta", "phi", "lambda", "a", "b", "c", "e", "angles", "phases"}


@dataclass(frozen=True)
class Param:
    """One parameter of a C function."""

    ctype: str
    name: str
    pointer: bool
    dim: int


@dataclass(frozen=True)
class Func:
    """One function of the C header, without the prefix."""

    name: str
    params: tuple[Param, ...]


@dataclass(frozen=True)
class Field:
    """One field of a C struct."""

    ctype: str
    name: str
    dims: tuple[int, ...]


@dataclass
class Piece:
    """The PHP text for one C parameter."""

    sig: str
    prep: list[str]
    args: list[str]
    kind: str


@dataclass
class Out:
    """The PHP text for one output of a C function."""

    new: str
    arg: str
    read: str
    php_type: str


def camel(name: str) -> str:
    """Return the lowerCamelCase form of a snake_case name."""
    parts = name.split("_")
    return parts[0] + "".join(p.capitalize() for p in parts[1:])


def pascal(name: str) -> str:
    """Return the UpperCamelCase form of a snake_case name."""
    return "".join(p.capitalize() for p in name.split("_"))


def clean_header(text: str) -> str:
    """Return the header without comments, preprocessor lines and the extern block."""
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.DOTALL)
    consts = dict(re.findall(r"^#define (\w+) (\d+)\s*$", text, flags=re.MULTILINE))
    lines = [
        ln.rstrip()
        for ln in text.splitlines()
        if ln.strip() and not ln.startswith(("#", "extern", "}"))
    ]
    body = "\n".join(lines) + "\n"
    for key, value in consts.items():
        body = re.sub(rf"\b{key}\b", value, body)
    return body


def parse_param(text: str) -> Param:
    """Parse one parameter of a C prototype."""
    m = re.match(r"^(?:const\s+)?(\w+)\s*(\*?)\s*(\w+)(?:\[(\d+)\])?$", text.strip())
    if m is None:
        message = f"cannot read the parameter: {text}"
        raise ValueError(message)
    return Param(m.group(1), m.group(3), bool(m.group(2)), int(m.group(4) or 0))


def parse_funcs(body: str) -> list[Func]:
    """Return the functions of the cleaned header in file order."""
    found = []
    pattern = r"^(?:int32_t|const char \*)\s*(rm_unitary_\w+)\((.*)\);$"
    for ln in body.splitlines():
        m = re.match(pattern, ln)
        if m is None:
            continue
        raw = m.group(2).strip()
        params = () if raw == "void" else tuple(parse_param(p) for p in raw.split(","))
        found.append(Func(m.group(1)[len(PREFIX) :], params))
    return found


def parse_structs(body: str) -> dict[str, list[Field]]:
    """Return the struct types of the cleaned header."""
    out: dict[str, list[Field]] = {}
    for m in re.finditer(r"typedef struct (\w+) \{(.*?)\} \1;", body):
        fields = []
        for decl in m.group(2).split(";"):
            if not decl.strip():
                continue
            fm = re.match(r"^\s*(\w+)\s+(\w+)((?:\[\d+\])*)$", decl)
            if fm is None:
                message = f"cannot read the field: {decl}"
                raise ValueError(message)
            dims = tuple(int(d) for d in re.findall(r"\[(\d+)\]", fm.group(3)))
            fields.append(Field(fm.group(1), fm.group(2), dims))
        out[m.group(1)] = fields
    return out


def mat_dim(ctype: str) -> int:
    """Return the size of a matrix type, or 0 for another type."""
    m = re.match(r"^rm_unitary_mat(\d)(?:_f32)?$", ctype)
    return int(m.group(1)) if m else 0


def class_of(ctype: str) -> str:
    """Return the PHP class name of a C struct type."""
    return pascal(ctype.removeprefix(PREFIX).removesuffix("_f32"))


def plan_input(p: Param, pos: int, following: Param | None) -> Piece:
    """Plan the PHP text of one input parameter."""
    var = f"${p.name}"
    where = f"'{p.name}', {pos}"
    if p.name == "detail" or p.name.endswith("_len"):
        return Piece("", [], [], "")
    if p.ctype == "size_t":
        return Piece(f"int {var}", [], [var], "int")
    if p.ctype in SCALARS and not p.pointer and not p.dim:
        return Piece(f"float {var}", [], [var], "float")
    if mat_dim(p.ctype):
        n = mat_dim(p.ctype)
        prep = f"${p.name}_c = Marshal::mat($ffi, '{p.ctype}', {var}, {n}, {where});"
        return Piece(f"Matrix {var}", [prep], [f"FFI::addr(${p.name}_c)"], f"mat{n}")
    if p.dim:
        prep = f"${p.name}_c = Marshal::vec($ffi, '{p.ctype}', {var}, {p.dim}, {where});"
        return Piece(f"array {var}", [prep], [f"${p.name}_c"], f"vec:{p.dim}")
    return plan_slice(p, pos, following)


def plan_slice(p: Param, pos: int, following: Param | None) -> Piece:
    """Plan the PHP text of an array input that has a length parameter."""
    var = f"${p.name}"
    where = f"'{p.name}', {pos}"
    ctype = p.ctype
    if following is not None and following.name == p.name + "_len" and "complex" in ctype:
        prep = f"[${p.name}_c, ${p.name}_n] = Marshal::complexes($ffi, '{ctype}', {var}, {where});"
        return Piece(f"array {var}", [prep], [f"${p.name}_c", f"${p.name}_n"], "complexes")
    prep = f"${p.name}_c = Marshal::vec($ffi, '{ctype}', {var}, null, {where});"
    return Piece(f"array {var}", [prep], [f"${p.name}_c", f"count({var})"], "list")


def plan_output(p: Param) -> Out:
    """Plan the PHP text of one output parameter."""
    var = f"${p.name}"
    if p.dim:
        return Out(f"{p.ctype}[{p.dim}]", var, f"Marshal::floats({var}, {p.dim})", "array")
    arg = f"FFI::addr({var})"
    n = mat_dim(p.ctype)
    reads = {
        "double": (f"{var}->cdata", "float"),
        "float": (f"{var}->cdata", "float"),
        "int32_t": (f"{var}->cdata !== 0", "bool"),
        "uint32_t": (f"{var}->cdata", "int"),
    }
    if p.ctype in reads:
        read, php_type = reads[p.ctype]
        return Out(p.ctype, arg, read, php_type)
    if n:
        return Out(p.ctype, arg, f"Matrix::fromC({var}, {n})", "Matrix")
    cls = class_of(p.ctype)
    return Out(p.ctype, arg, f"{cls}::fromC({var})", cls)


def split_params(f: Func) -> tuple[list[tuple[int, Param]], list[tuple[int, Param]]]:
    """Return the input and the output parameters with their argument positions."""
    ins, outs = [], []
    for pos, p in enumerate(f.params):
        if p.name.startswith("out"):
            outs.append((pos, p))
        else:
            ins.append((pos, p))
    return ins, outs


def result_class_name(f: Func) -> str:
    """Return the name of the result class of a function with several outputs."""
    return pascal(f.name.removesuffix("_f32")) + "Result"


def render_method(f: Func, doc: str) -> str:
    """Return the PHP method text of one C function."""
    ins, outs = split_params(f)
    pieces = []
    for pos, p in ins:
        nxt = f.params[pos + 1] if pos + 1 < len(f.params) else None
        pieces.append(plan_input(p, pos, nxt))
    plans = [(p, plan_output(p)) for _, p in outs]
    lines = ["        $ffi = Library::ffi();"]
    lines += [f"        {x}" for pc in pieces for x in pc.prep]
    lines += [f"        ${p.name} = $ffi->new('{o.new}');" for p, o in plans]
    lines.append("        $detail = $ffi->new('rm_unitary_error_detail');")
    args = [a for pc in pieces for a in pc.args] + [o.arg for _, o in plans]
    # The detail pointer is last in each fallible function.
    if f.params and f.params[-1].name == "detail":
        args.append("FFI::addr($detail)")
    lines.extend(
        (
            f"        $status = $ffi->{PREFIX}{f.name}({', '.join(args)});",
            "        Library::check($ffi, $status, $detail);",
        )
    )
    reads = [o.read for _, o in plans]
    if len(plans) == 1:
        ret, expr = plans[0][1].php_type, reads[0]
    else:
        ret, expr = result_class_name(f), f"new {result_class_name(f)}({', '.join(reads)})"
    lines.append(f"        return {expr};")
    sig = ", ".join(pc.sig for pc in pieces if pc.sig)
    decl = f"    public static function {camel(f.name)}({sig}): {ret}"
    head = [f"    /** {doc} */", decl, "    {"]
    return "\n".join([*head, *lines, "    }"])


def signature_row(f: Func) -> str:
    """Return the PHP table line of the input kinds of one function."""
    ins, _ = split_params(f)
    kinds = []
    for pos, p in ins:
        nxt = f.params[pos + 1] if pos + 1 < len(f.params) else None
        kind = plan_input(p, pos, nxt).kind
        if kind:
            kinds.append(f"'{kind}'")
    return f"        '{f.name}' => [{', '.join(kinds)}],"


def render_unitary(funcs: list[Func], docs: dict[str, str]) -> str:
    """Return the text of php/src/Unitary.php."""
    wrapped = [f for f in funcs if f.name not in HANDLED]
    methods = [render_method(f, docs.get(f.name.removesuffix("_f32"), f.name)) for f in wrapped]
    rows = [signature_row(f) for f in wrapped if not f.name.endswith("_f32")]
    head = (
        f"<?php\n// {BANNER}\ndeclare(strict_types=1);\n\nnamespace RiceMath\\Unitary;\n\n"
        "use FFI;\n\n/** The functions of the ricemath-unitary C library. */\n"
        "final class Unitary\n{\n"
        "    /** The input kinds of each function (the float form takes the same kinds). */\n"
        "    public const SIGNATURES = [\n" + "\n".join(rows) + "\n    ];\n\n"
        "    /** Return the version text of the C library. */\n"
        "    public static function version(): string\n    {\n"
        f"        return Library::ffi()->{PREFIX}version();\n    }}\n\n"
    )
    return head + "\n\n".join(methods) + "\n}\n"


def render_field_read(fld: Field) -> str:
    """Return the PHP expression that reads one struct field."""
    src = f"$c->{fld.name}"
    if fld.dims and fld.ctype in SCALARS:
        return f"Marshal::floats({src}, {fld.dims[0]})"
    if fld.dims:
        return f"${fld.name}"
    n = mat_dim(fld.ctype)
    if n:
        return f"Matrix::fromC({src}, {n})"
    if fld.ctype in SCALARS or fld.ctype.endswith("int32_t"):
        return src
    return f"{class_of(fld.ctype)}::fromC({src})"


def render_struct(name: str, fields: list[Field]) -> str:
    """Return the PHP class text of one C struct."""
    shown = [f for f in fields if not (f.name == "count" and any(g.dims for g in fields))]
    params, pre = [], []
    for fld in shown:
        if fld.dims and fld.ctype in SCALARS:
            params.append(f"public array ${fld.name}")
        elif fld.dims:
            params.append(f"public array ${fld.name}")
            pre.append(
                f"        ${fld.name} = [];\n        for ($i = 0; $i < $c->count; $i++) {{\n"
                f"            ${fld.name}[] = {class_of(fld.ctype)}::fromC($c->{fld.name}[$i]);\n"
                "        }"
            )
        else:
            kind = "Matrix" if mat_dim(fld.ctype) else class_of(fld.ctype)
            kind = "float" if fld.ctype in SCALARS else kind
            kind = "int" if fld.ctype.endswith("int32_t") else kind
            params.append(f"public {kind} ${fld.name}")
    reads = ", ".join(render_field_read(f) for f in shown)
    ctor = ",\n        ".join(params)
    pre_text = ("\n".join(pre) + "\n") if pre else ""
    return (
        f"/** The result type {name}. */\nfinal readonly class {class_of(name)}\n{{\n"
        f"    public function __construct(\n        {ctor},\n    ) {{\n    }}\n\n"
        "    /** Read the result from C data. */\n"
        f"    public static function fromC(\\FFI\\CData $c): self\n    {{\n{pre_text}"
        f"        return new self({reads});\n    }}\n}}"
    )


def render_multi(f: Func) -> str:
    """Return the PHP class text of a function with several outputs."""
    _, outs = split_params(f)
    parts = [(p.name.removeprefix("out_"), plan_output(p).php_type) for _, p in outs]
    ctor = ",\n        ".join(f"public {t} ${n}" for n, t in parts)
    return (
        f"/** The results of {camel(f.name)}. */\nfinal readonly class {result_class_name(f)}\n{{\n"
        f"    public function __construct(\n        {ctor},\n    ) {{\n    }}\n}}"
    )


MATRIX = """/** A 2 by 2 or 4 by 4 matrix: the real and imaginary part of each entry, row by row. */
final readonly class Matrix
{
    /** @param list<float> $data */
    public function __construct(public int $dim, public array $data)
    {
        if (count($data) !== 2 * $dim * $dim) {
            throw UnitaryException::local('data', 'a matrix needs 2 * dim * dim numbers');
        }
    }

    /** Read the matrix from C data. */
    public static function fromC(\\FFI\\CData $c, int $dim): self
    {
        $data = [];
        for ($r = 0; $r < $dim; $r++) {
            for ($k = 0; $k < $dim; $k++) {
                $data[] = $c->m[$r][$k]->re;
                $data[] = $c->m[$r][$k]->im;
            }
        }
        return new self($dim, $data);
    }

    /** Return the real part of one entry. */
    public function re(int $row, int $col): float
    {
        return $this->data[2 * ($row * $this->dim + $col)];
    }

    /** Return the imaginary part of one entry. */
    public function im(int $row, int $col): float
    {
        return $this->data[2 * ($row * $this->dim + $col) + 1];
    }
}"""


def render_results(funcs: list[Func], structs: dict[str, list[Field]]) -> str:
    """Return the text of php/src/Results.php."""
    kept = [
        (n, f)
        for n, f in structs.items()
        if n != PREFIX + "error_detail" and not n.endswith("_f32") and not mat_dim(n)
    ]
    classes = list(starmap(render_struct, kept))
    wide = [f for f in funcs if len(split_params(f)[1]) > 1 and not f.name.endswith("_f32")]
    multi = [render_multi(f) for f in wide]
    head = f"<?php\n// {BANNER}\ndeclare(strict_types=1);\n\nnamespace RiceMath\\Unitary;\n\n"
    return head + "\n\n".join([MATRIX, *classes, *multi]) + "\n"


def read_plain(text: str) -> dict[str, str]:
    """Return the In plain words text of each function of functions.md, by name."""
    out: dict[str, str] = {}
    for m in re.finditer(r"^### (\w+)\n\n\*\*In plain words:\*\* (.*)$", text, flags=re.MULTILINE):
        out[m.group(1)] = m.group(2).strip()
    return out


def first_sentence(text: str) -> str:
    """Return the first sentence of a text."""
    return text.split(". ", maxsplit=1)[0].rstrip(".") + "."


def rust_functions(lib: str) -> list[str]:
    """Return the public function names that the crate root exports."""
    names: list[str] = []
    pattern = r"^pub use \w+::(\{[^}]*\}|\w+);"
    for block in re.findall(pattern, lib, flags=re.MULTILINE | re.DOTALL):
        names += [n for n in re.findall(r"\w+", block) if n[0].islower()]
    return names


def unit_of(name: str) -> str:
    """Return the unit text of an input name."""
    return "radian" if name in ANGLE_ARGS else "none"


def describe_inputs(f: Func) -> str:
    """Return the input text of the page table for one function."""
    ins, _ = split_params(f)
    shown = []
    for pos, p in ins:
        nxt = f.params[pos + 1] if pos + 1 < len(f.params) else None
        pc = plan_input(p, pos, nxt)
        if pc.sig:
            kind = pc.sig.split(" ")[0]
            shown.append(f"`{kind} ${p.name}` ({unit_of(p.name)})")
    return ", ".join(shown) if shown else "none"


def describe_result(f: Func) -> str:
    """Return the result text of the page table for one function."""
    _, outs = split_params(f)
    types = [plan_output(p).php_type for _, p in outs]
    shown = "`" + "`, `".join(types) + "`"
    unit = "radian" if any(a in f.name for a in ANGLE_NAMES) else "none"
    return f"{shown} ({unit})"


def render_functions(funcs: list[Func], plain: dict[str, str], lib: str) -> str:
    """Return the generated part of the page: sections, table and the missing-names line."""
    names = {f.name for f in funcs}
    base = [f for f in funcs if f.name not in HANDLED and not f.name.endswith("_f32")]
    sections, rows = [], []
    for f in base:
        words = plain.get(
            f.name,
            f"Calls the C function `{PREFIX}{f.name}`. The function list has no text for it.",
        )
        both = f.name + "_f32" in names
        call = f"`Unitary::{camel(f.name)}(...)`" + (
            f" and `Unitary::{camel(f.name)}F32(...)`" if both else ""
        )
        sections.append(
            f"### `{camel(f.name)}`\n\n**In plain words:** {words}\n\n"
            f"- **Call:** {call}.\n- **Inputs:** {describe_inputs(f)}.\n"
            f"- **Result:** {describe_result(f)}.\n"
        )
        rows.append(
            f"| `{camel(f.name)}`{' / `' + camel(f.name) + 'F32`' if both else ''} "
            f"| {describe_inputs(f)} | {describe_result(f)} | {first_sentence(words)} |"
        )
    missing = [n for n in dict.fromkeys(rust_functions(lib)) if n not in names]
    head = "| Function | Inputs (unit) | Result (unit) | What it does |\n"
    table = head + "| --- | --- | --- | --- |\n"
    note = (
        "Not in this language: " + ", ".join(missing) + ". These functions exist in the Rust "
        "crate only; the C library does not export them.\n"
        if missing
        else ""
    )
    return "\n".join(sections) + "\n" + table + "\n".join(rows) + "\n\n" + note


def splice(page: str, block: str) -> str:
    """Return the page with the generated block between the two marker comments."""
    head, _, rest = page.partition(BEGIN)
    _, _, tail = rest.partition(END)
    return f"{head}{BEGIN}\n\n{block}\n{END}{tail}"


def outputs() -> dict[Path, str]:
    """Return the text of each generated file by path."""
    body = clean_header(HEADER.read_text(encoding="utf-8"))
    funcs, structs = parse_funcs(body), parse_structs(body)
    functions_md = (ROOT / "docs/pages/functions.md").read_text(encoding="utf-8")
    plain = read_plain(functions_md)
    docs = {k: first_sentence(v) for k, v in plain.items()}
    lib = (ROOT / "src/lib.rs").read_text(encoding="utf-8")
    page_path = ROOT / "php/README.md"
    page = splice(page_path.read_text(encoding="utf-8"), render_functions(funcs, plain, lib))
    decl = f"/* {BANNER} */\n" + body
    return {
        ROOT / "php/src/declarations.h": decl,
        ROOT / "php/src/Unitary.php": render_unitary(funcs, docs),
        ROOT / "php/src/Results.php": render_results(funcs, structs),
        page_path: page,
    }


def main(argv: list[str]) -> int:
    """Write the generated files, or with --check compare them."""
    check = "--check" in argv
    stale = []
    for path, text in outputs().items():
        have = path.read_text(encoding="utf-8") if path.exists() else None
        if have == text:
            continue
        stale.append(str(path.relative_to(ROOT)))
        if not check:
            path.write_text(text, encoding="utf-8")
    if check and stale:
        sys.stderr.write("stale, run python3 -I tools/gen_php.py: " + ", ".join(stale) + "\n")
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
