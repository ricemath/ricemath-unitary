"""Write the Swift wrapper of the C library from its header.

The tool reads capi/include/ricemath_unitary.h and writes the Swift files in
swift/Sources/RiceMathUnitary/, the replay table of the tests and the function part of
swift/README.md. With --check it writes nothing and fails when a file differs.
"""

from __future__ import annotations

import re
import sys
from dataclasses import dataclass
from itertools import starmap
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADER = ROOT / "capi" / "include" / "ricemath_unitary.h"
SOURCES = ROOT / "swift" / "Sources" / "RiceMathUnitary"
REPLAY = ROOT / "swift" / "tests" / "RiceMathUnitaryTests" / "ReplayTable.swift"
README = ROOT / "swift" / "README.md"
FUNCTIONS_MD = ROOT / "docs" / "pages" / "functions.md"
BEGIN = "<!-- functions: begin (written by tools/gen_swift.py, do not edit) -->"
END = "<!-- functions: end -->"
BANNER = "// DO NOT EDIT. Written by tools/gen_swift.py from capi/include/ricemath_unitary.h.\n"
HAND_WRITTEN = {"rm_unitary_error_kind", "rm_unitary_error_kind_name", "rm_unitary_version"}
SWIFT_TYPES = {
    "mat2": "Mat2",
    "mat4": "Mat4",
    "complex": "Complex",
    "euler_angles": "EulerAngles",
    "symmetric_eigen": "SymmetricEigen",
    "chamber_reduction": "ChamberReduction",
    "local_factors": "LocalFactors",
    "kak_decomposition": "KakDecomposition",
}
NUMBER_COUNT = {
    "Mat2": 8,
    "Mat4": 32,
    "Complex": 2,
    "EulerAngles": 4,
    "SymmetricEigen": 20,
    "ChamberReduction": 10,
    "LocalFactors": 17,
    "KakDecomposition": 36,
}
RADIAN_NAMES = {"theta", "phi", "lambda", "a", "b", "c", "e", "angles", "phases"}
PARAM_RE = re.compile(r"^(const\s+)?(\w+)\s*(\*?)\s*(\w+)(?:\[(\d+)\])?$")
DECL_RE = re.compile(r"^int32_t (rm_unitary_\w+)\((.*)\);$", re.MULTILINE)


@dataclass(frozen=True)
class Param:
    """One argument or one output of a C function."""

    kind: str
    name: str
    n: int = 0
    ctype: str = ""


@dataclass(frozen=True)
class Func:
    """One C function in one precision."""

    cname: str
    base: str
    f32: bool
    params: tuple[Param, ...]
    out: Param


def camel(name: str) -> str:
    """Return the lowerCamelCase form of a snake_case name."""
    head, *rest = name.split("_")
    return head + "".join(p.capitalize() for p in rest)


def swift_type(ctype: str, *, f32: bool) -> str:
    """Return the Swift type name of a C struct type."""
    key = ctype.removeprefix("rm_unitary_").removesuffix("_f32")
    return SWIFT_TYPES[key] + ("F" if f32 else "")


def real(*, f32: bool) -> str:
    """Return the Swift floating-point type."""
    return "Float" if f32 else "Double"


def parse_item(text: str) -> tuple[str, str, bool, int]:
    """Split one C parameter into its type, name, pointer flag and array size."""
    match = PARAM_RE.match(text.strip())
    if match is None:
        message = f"cannot read the C parameter: {text}"
        raise ValueError(message)
    return match.group(2), match.group(4), bool(match.group(3)), int(match.group(5) or 0)


def input_param(item: tuple[str, str, bool, int], following: str) -> Param:
    """Classify one input argument."""
    ctype, name, star, n = item
    if name.endswith("_len"):
        return Param("skip", name)
    if n:
        return Param("vec", name, n)
    if ctype == "size_t":
        return Param("d", name)
    if star and following.endswith("_len"):
        kind = "slice" if "complex" in ctype else "vecn"
        return Param(kind, name, 0, ctype)
    if star:
        return Param("mat2" if ctype.startswith("rm_unitary_mat2") else "mat4", name)
    return Param("scalar", name, 0, ctype)


def output_param(items: list[tuple[str, str, bool, int]]) -> Param:
    """Classify the output of a function."""
    if len(items) == 2:
        return Param("special", "out_x", 0, items[0][0])
    ctype, name, _star, n = items[0]
    simple = {"double": "T", "float": "T", "int32_t": "bool", "uint32_t": "count"}
    if n:
        return Param("vec", name, n)
    if ctype in simple:
        return Param(simple[ctype], name)
    if "complex" in ctype:
        return Param("complex", name, 0, ctype)
    if ctype.startswith(("rm_unitary_mat2", "rm_unitary_mat4")):
        return Param("mat", name, 0, ctype)
    return Param("struct", name, 0, ctype)


def parse_function(cname: str, args: str) -> Func:
    """Read one declaration of the header."""
    items = [parse_item(a) for a in args.split(",")]
    items = [i for i in items if i[1] != "detail"]
    outs = [i for i in items if i[1].startswith("out")]
    ins = [i for i in items if not i[1].startswith("out")]
    names = [i[1] for i in ins] + [""]
    params = tuple(
        p for k, i in enumerate(ins) if (p := input_param(i, names[k + 1])).kind != "skip"
    )
    base = cname.removeprefix("rm_unitary_").removesuffix("_f32")
    return Func(cname, base, cname.endswith("_f32"), params, output_param(outs))


def parse_header(text: str) -> list[Func]:
    """Return every wrapped function of the header, in header order."""
    return [
        parse_function(m.group(1), m.group(2))
        for m in DECL_RE.finditer(text)
        if m.group(1) not in HAND_WRITTEN
    ]


def group(funcs: list[Func]) -> dict[str, dict[bool, Func]]:
    """Group the double and float forms of each function."""
    out: dict[str, dict[bool, Func]] = {}
    for f in funcs:
        out.setdefault(f.base, {})[f.f32] = f
    return out


def arg_type(p: Param, *, f32: bool) -> str:
    """Return the Swift type of an input."""
    kinds = {"d": "Int", "scalar": real(f32=f32), "mat2": "Mat2", "mat4": "Mat4"}
    if p.kind in kinds:
        return kinds[p.kind] + ("F" if f32 and p.kind.startswith("mat") else "")
    return f"[{real(f32=f32)}]"


def result_type(f: Func) -> str:
    """Return the Swift type of the result."""
    out, t = f.out, real(f32=f.f32)
    simple = {"T": t, "bool": "Bool", "count": "Int", "vec": f"[{t}]"}
    if out.kind in simple:
        return simple[out.kind]
    if out.kind == "special":
        return "SpecialUnitary" + ("F" if f.f32 else "")
    return swift_type(out.ctype, f32=f.f32)


def numbers_expr(var: str, name: str, f: Func) -> str:
    """Return the Swift text that reads a C struct as numbers."""
    count = NUMBER_COUNT[name.removesuffix("F")]
    return f"readNumbers({var}, as: {real(f32=f.f32)}.self, count: {count})"


def prepare_lines(f: Func) -> list[str]:
    """Return the Swift lines that make the C inputs."""
    lines: list[str] = []
    suffix = "_f32" if f.f32 else ""
    for p in f.params:
        if p.kind in {"mat2", "mat4"}:
            lines.append(
                f"var {p.name}C = makeStruct(rm_unitary_{p.kind}{suffix}(), {p.name}.data)"
            )
        elif p.kind == "slice":
            lines.append(f'let {p.name}C = try pairs{"F" if f.f32 else ""}({p.name}, "{p.name}")')
        elif p.kind == "vec":
            lines.append(f'try needCount({p.name}, {p.n}, "{p.name}")')
    return lines


def call_args(f: Func) -> list[str]:
    """Return the C call arguments before the output."""
    args: list[str] = []
    for p in f.params:
        if p.kind in {"mat2", "mat4"}:
            args.append(f"&{p.name}C")
        elif p.kind == "slice":
            args += [f"{p.name}C", f"{p.name}C.count"]
        elif p.kind == "vecn":
            args += [p.name, f"{p.name}.count"]
        else:
            args.append(p.name)
    return args


def output_lines(f: Func) -> tuple[list[str], list[str]]:
    """Return the declarations of the output and the C arguments for it."""
    out, t = f.out, real(f32=f.f32)
    suffix = "_f32" if f.f32 else ""
    if out.kind == "special":
        decl = [f"var outX = rm_unitary_mat4{suffix}()", f"var outG: {t} = 0"]
        return decl, ["&outX", "&outG"]
    simple = {
        "T": f"var out: {t} = 0",
        "bool": "var out: Int32 = 0",
        "count": "var out: UInt32 = 0",
        "vec": f"var out = [{t}](repeating: 0, count: {out.n})",
    }
    if out.kind in simple:
        return [simple[out.kind]], ["&out"]
    return [f"var out = {out.ctype}()"], ["&out"]


def return_expr(f: Func) -> str:
    """Return the Swift expression of the result."""
    out, rtype = f.out, result_type(f)
    simple = {"T": "out", "bool": "out != 0", "count": "Int(out)", "vec": "out"}
    if out.kind in simple:
        return simple[out.kind]
    if out.kind == "special":
        return f"{rtype}(raw: {numbers_expr('outX', 'Mat4', f)} + [outG])"
    if rtype.startswith("ChamberReduction"):
        moves = "readMoves(out.moves, count: Int(out.count))"
        return f"{rtype}(raw: {numbers_expr('out', rtype, f)}, moves: {moves})"
    return f"{rtype}(raw: {numbers_expr('out', rtype, f)})"


def render_function(f: Func, doc: str) -> str:
    """Return the Swift text of one wrapper function."""
    params = ", ".join(f"_ {p.name}: {arg_type(p, f32=f.f32)}" for p in f.params)
    decl, out_args = output_lines(f)
    args = ", ".join([*call_args(f), *out_args, "&detail"])
    body = [
        *prepare_lines(f),
        *decl,
        "var detail = rm_unitary_error_detail()",
        f"let status = {f.cname}({args})",
        "try check(status, detail)",
        f"return {return_expr(f)}",
    ]
    text = "".join(f"    {line}\n" for line in body)
    head = f"/// {doc}\npublic func {camel(f.base)}({params}) throws -> {result_type(f)} {{\n"
    return head + text + "}\n"


def plain_words(text: str) -> dict[str, str]:
    """Return the In plain words text of each function of functions.md."""
    found: dict[str, str] = {}
    for m in re.finditer(r"^### (\w+)\n\n\*\*In plain words:\*\* (.*)$", text, re.MULTILINE):
        found[m.group(1)] = m.group(2).strip()
    return found


def first_sentence(text: str) -> str:
    """Return the first sentence of a text."""
    return text.split(". ", maxsplit=1)[0].rstrip(".") + "."


TYPES_HEAD = (
    BANNER
    + """import CRiceMathUnitary

/// The kind of an error of the library.
public enum UnitaryErrorKind: Int, Sendable, Equatable, CaseIterable {
    case invalidInput = 1
    case noValue
    case nullPointer
    case panic
    case unknownError
}

/// An error of the library, with the parts of the C error detail.
public struct UnitaryError: Error, Sendable, Equatable, CustomStringConvertible {
    public let kind: UnitaryErrorKind
    public let argumentIndex: Int
    public let field: String
    public let reason: String
    public let expected: UInt64?
    public let found: UInt64?
    public let index: UInt64?
    public let expectedValue: Double?
    public let foundValue: Double?

    /// Makes an error of the package, for a fault that it finds before the call.
    public init(kind: UnitaryErrorKind, field: String, reason: String) {
        self.kind = kind
        argumentIndex = -1
        self.field = field
        self.reason = reason
        expected = nil
        found = nil
        index = nil
        expectedValue = nil
        foundValue = nil
    }

    init(status: Int32, detail: rm_unitary_error_detail) {
        let code = rm_unitary_error_kind(status)
        kind = UnitaryErrorKind(rawValue: Int(code)) ?? .unknownError
        argumentIndex = Int(status >> 8) - 1
        field = cString(detail.field)
        reason = cString(detail.reason)
        let set = detail.set
        expected = set & UInt32(RM_UNITARY_DETAIL_EXPECTED) != 0 ? detail.expected : nil
        found = set & UInt32(RM_UNITARY_DETAIL_FOUND) != 0 ? detail.found : nil
        index = set & UInt32(RM_UNITARY_DETAIL_INDEX) != 0 ? detail.index : nil
        expectedValue = set & UInt32(RM_UNITARY_DETAIL_EXPECTED_VALUE) != 0
            ? detail.expected_value : nil
        foundValue = set & UInt32(RM_UNITARY_DETAIL_FOUND_VALUE) != 0
            ? detail.found_value : nil
    }

    /// The name of the kind, as the C library writes it.
    public var kindName: String {
        String(cString: rm_unitary_error_kind_name(Int32(kind.rawValue)))
    }

    public var description: String {
        "\\(kind) \\(field): \\(reason)"
    }
}

/// One move of a Weyl chamber reduction.
public struct ChamberMove: Sendable, Equatable {
    public let kind: Int
    public let a: Int
    public let b: Int
}

/// A complex number in double precision.
public struct Complex: Sendable, Equatable {
    public let re: Double
    public let im: Double
    init(raw r: [Double]) {
        re = r[0]
        im = r[1]
    }
    public var flat: [Double] { [re, im] }
}

/// A complex number in single precision.
public struct ComplexF: Sendable, Equatable {
    public let re: Float
    public let im: Float
    init(raw r: [Float]) {
        re = r[0]
        im = r[1]
    }
    public var flat: [Double] { [Double(re), Double(im)] }
}
"""
)

MAT_TEMPLATE = """
/// A {dim} by {dim} complex matrix in {word} precision. Row by row, real part then imaginary part.
public struct {name}: Sendable, Equatable {{
    public let data: [{t}]

    /// Makes a matrix from {count} numbers.
    public init(data: [{t}]) throws {{
        guard data.count == {count} else {{
            let reason = "must hold {count} numbers"
            throw UnitaryError(kind: .invalidInput, field: "data", reason: reason)
        }}
        self.data = data
    }}

    init(raw: [{t}]) {{
        data = raw
    }}

    /// The real part of one entry.
    public func re(_ row: Int, _ column: Int) -> {t} {{ data[2 * ({dim} * row + column)] }}

    /// The imaginary part of one entry.
    public func im(_ row: Int, _ column: Int) -> {t} {{ data[2 * ({dim} * row + column) + 1] }}

    public var flat: [Double] {{ {flat} }}
}}
"""

STRUCT_FIELDS = {
    "EulerAngles": [("theta", "s"), ("phi", "s"), ("lambda", "s"), ("phase", "s")],
    "SymmetricEigen": [("phases", "a4"), ("o", "a16")],
    "ChamberReduction": [("theta", "a4"), ("raw", "a3"), ("c", "a3")],
    "LocalFactors": [("phase", "s"), ("a", "m2"), ("b", "m2")],
    "KakDecomposition": [
        ("phase", "s"),
        ("a0", "m2"),
        ("a1", "m2"),
        ("c", "a3"),
        ("b0", "m2"),
        ("b1", "m2"),
    ],
    "SpecialUnitary": [("x", "m4"), ("g", "s")],
}


def field_size(kind: str) -> int:
    """Return how many numbers a field of a result takes."""
    return {"s": 1, "m2": 8, "m4": 32}.get(kind) or int(kind[1:])


def field_type(kind: str, suffix: str, t: str) -> str:
    """Return the Swift type of a result field."""
    if kind == "s":
        return t
    if kind[0] == "m":
        return f"Mat{kind[1]}{suffix}"
    return f"[{t}]"


def field_init(name: str, kind: str, at: int, suffix: str) -> str:
    """Return the Swift line that reads one field from the raw numbers."""
    size = field_size(kind)
    if kind == "s":
        return f"{name} = r[{at}]"
    if kind[0] == "m":
        return f"{name} = Mat{kind[1]}{suffix}(raw: Array(r[{at}..<{at + size}]))"
    return f"{name} = Array(r[{at}..<{at + size}])"


def field_flat(name: str, kind: str) -> str:
    """Return the Swift expression that flattens one field."""
    if kind == "s":
        return f"[Double({name})]"
    if kind[0] == "m":
        return f"{name}.flat"
    return f"{name}.map {{ Double($0) }}"


def render_struct(name: str, *, f32: bool) -> str:
    """Return the Swift text of one result struct."""
    suffix, t = ("F" if f32 else ""), real(f32=f32)
    fields = STRUCT_FIELDS[name]
    head = f"public struct {name}{suffix}: Sendable, Equatable {{"
    lines = [f"\n/// The result type {name}{suffix}.", head]
    lines += [f"    public let {n}: {field_type(k, suffix, t)}" for n, k in fields]
    extra = name == "ChamberReduction"
    if extra:
        lines.append("    public let moves: [ChamberMove]")
    sig = f"raw r: [{t}], moves m: [ChamberMove]" if extra else f"raw r: [{t}]"
    lines.append(f"    init({sig}) {{")
    at = 0
    for n, k in fields:
        lines.append(f"        {field_init(n, k, at, suffix)}")
        at += field_size(k)
    lines += ["        moves = m"] if extra else []
    lines.append("    }")
    flat = " + ".join(starmap(field_flat, fields))
    lines += [f"    public var flat: [Double] {{ {flat} }}", "}"]
    return "\n".join(lines) + "\n"


def render_types() -> str:
    """Return the text of Types.swift."""
    parts = [TYPES_HEAD]
    for name, dim in (("Mat2", 2), ("Mat4", 4)):
        for f32 in (False, True):
            t = real(f32=f32)
            flat = "data.map { Double($0) }"
            word = "single" if f32 else "double"
            parts.append(
                MAT_TEMPLATE.format(
                    name=name + ("F" if f32 else ""),
                    dim=dim,
                    count=2 * dim * dim,
                    t=t,
                    word=word,
                    flat=flat,
                )
            )
    for name in STRUCT_FIELDS:
        parts += [render_struct(name, f32=False), render_struct(name, f32=True)]
    return "".join(parts)


SUPPORT = (
    BANNER
    + """import CRiceMathUnitary

func cString<S>(_ tuple: S) -> String {
    withUnsafeBytes(of: tuple) { raw in
        String(decoding: raw.prefix { $0 != 0 }, as: UTF8.self)
    }
}

func readNumbers<S, T: BitwiseCopyable>(_ value: S, as _: T.Type, count: Int) -> [T] {
    withUnsafeBytes(of: value) { raw in
        (0..<count).map {
            raw.loadUnaligned(fromByteOffset: $0 * MemoryLayout<T>.stride, as: T.self)
        }
    }
}

func makeStruct<S, T: BitwiseCopyable>(_ blank: S, _ numbers: [T]) -> S {
    var value = blank
    withUnsafeMutableBytes(of: &value) { raw in
        for (i, x) in numbers.enumerated() {
            raw.storeBytes(of: x, toByteOffset: i * MemoryLayout<T>.stride, as: T.self)
        }
    }
    return value
}

func readMoves<S>(_ moves: S, count: Int) -> [ChamberMove] {
    withUnsafeBytes(of: moves) { raw in
        (0..<min(count, Int(RM_UNITARY_MAX_MOVES))).map { i in
            let at = i * MemoryLayout<rm_unitary_chamber_move>.stride
            return ChamberMove(
                kind: Int(raw.loadUnaligned(fromByteOffset: at, as: Int32.self)),
                a: Int(raw.loadUnaligned(fromByteOffset: at + 4, as: Int32.self)),
                b: Int(raw.loadUnaligned(fromByteOffset: at + 8, as: Int32.self)))
        }
    }
}

func check(_ status: Int32, _ detail: rm_unitary_error_detail) throws {
    if status != 0 {
        throw UnitaryError(status: status, detail: detail)
    }
}

func needCount<T>(_ values: [T], _ count: Int, _ field: String) throws {
    if values.count != count {
        let reason = "must hold \\(count) numbers"
        throw UnitaryError(kind: .invalidInput, field: field, reason: reason)
    }
}

func pairs(_ values: [Double], _ field: String) throws -> [rm_unitary_complex] {
    if values.count % 2 != 0 {
        let reason = "must hold pairs of numbers"
        throw UnitaryError(kind: .invalidInput, field: field, reason: reason)
    }
    return stride(from: 0, to: values.count, by: 2).map {
        rm_unitary_complex(re: values[$0], im: values[$0 + 1])
    }
}

func pairsF(_ values: [Float], _ field: String) throws -> [rm_unitary_complex_f32] {
    if values.count % 2 != 0 {
        let reason = "must hold pairs of numbers"
        throw UnitaryError(kind: .invalidInput, field: field, reason: reason)
    }
    return stride(from: 0, to: values.count, by: 2).map {
        rm_unitary_complex_f32(re: values[$0], im: values[$0 + 1])
    }
}

/// Returns the version text of the C library.
public func version() -> String {
    String(cString: rm_unitary_version())
}
"""
)


def render_functions(groups: dict[str, dict[bool, Func]], words: dict[str, str]) -> str:
    """Return the text of Functions.swift."""
    parts = [BANNER, "import CRiceMathUnitary\n"]
    for base, forms in groups.items():
        doc = first_sentence(words.get(base, f"Calls {forms[False].cname}."))
        parts += ["\n" + render_function(forms[f32], doc) for f32 in (False, True) if f32 in forms]
    return "".join(parts)


READER_SWIFT = """
struct ReplayError: Error, CustomStringConvertible {
    let description: String
}

typealias Replay = @Sendable ([Double], [Double]) throws -> [Double]

struct ArgReader {
    let a: [Double]
    let ints: [Double]
    let count: Int
    var at = 0

    init(a: [Double], ints: [Double], count: Int) {
        self.a = a
        self.ints = ints
        self.count = count
    }

    mutating func take(_ n: Int) throws -> [Double] {
        guard at + n <= a.count else { throw ReplayError(description: "too few numbers") }
        defer { at += n }
        return Array(a[at..<at + n])
    }

    mutating func scalar() throws -> Double { try take(1)[0] }
    mutating func scalarF() throws -> Float { Float(try scalar()) }
    func dim() -> Int { Int(ints[0]) }
    mutating func mat2() throws -> Mat2 { try Mat2(data: take(8)) }
    mutating func mat2F() throws -> Mat2F { try Mat2F(data: take(8).map { Float($0) }) }
    mutating func mat4() throws -> Mat4 { try Mat4(data: take(32)) }
    mutating func mat4F() throws -> Mat4F { try Mat4F(data: take(32).map { Float($0) }) }
    mutating func rest() throws -> [Double] { try take(a.count - at) }
    mutating func restF() throws -> [Float] { try rest().map { Float($0) } }

    mutating func slice(_ i: Int) throws -> [Double] {
        if i == count - 1 { return try rest() }
        let full = 2 * dim() * dim()
        let ok = dim() >= 1 && dim() <= 16 && full <= a.count
        return try take(ok ? full : (a.count / 2) / 2 * 2)
    }

    mutating func sliceF(_ i: Int) throws -> [Float] { try slice(i).map { Float($0) } }

    func finish() throws {
        guard at == a.count else { throw ReplayError(description: "unused numbers") }
    }
}
"""


def replayable(f: Func) -> bool:
    """Tell whether the replay can split the arguments of the function."""
    vecs = [k for k, p in enumerate(f.params) if p.kind in {"vec", "vecn"}]
    return not vecs or vecs == [len(f.params) - 1]


def reader_call(p: Param, index: int, *, f32: bool) -> str:
    """Return the Swift call that reads one argument."""
    suffix = "F" if f32 else ""
    names = {"scalar": "scalar", "mat2": "mat2", "mat4": "mat4", "vec": "rest", "vecn": "rest"}
    if p.kind == "d":
        return "r.dim()"
    if p.kind == "slice":
        return f"try r.slice{suffix}({index})"
    return f"try r.{names[p.kind]}{suffix}()"


def replay_result(f: Func) -> str:
    """Return the Swift expression that flattens a result for the replay."""
    kind = f.out.kind
    simple = {
        "T": "[Double(value)]",
        "bool": "[value ? 1 : 0]",
        "count": "[Double(value)]",
        "vec": "value.map { Double($0) }",
    }
    return simple.get(kind, "value.flat")


def render_replay_entry(f: Func) -> str:
    """Return one entry of the replay table."""
    args = [f"let a{k} = {reader_call(p, k, f32=f.f32)}" for k, p in enumerate(f.params)]
    call = ", ".join(f"a{k}" for k in range(len(f.params)))
    lines = [
        f'    "{f.base}": {{ ints, a in',
        f"        var r = ArgReader(a: a, ints: ints, count: {len(f.params)})",
        *(f"        {line}" for line in args),
        "        try r.finish()",
        f"        let value = try {camel(f.base)}({call})",
        f"        return {replay_result(f)}",
        "    },",
    ]
    return "\n".join(lines) + "\n"


def render_replay(groups: dict[str, dict[bool, Func]]) -> str:
    """Return the text of ReplayTable.swift."""
    names = ", ".join(f'"{b}"' for b in groups)
    parts = [BANNER, "import RiceMathUnitary\n", READER_SWIFT]
    parts.append(f"\nlet wrappedFunctions: [String] = [{names}]\n")
    for f32, label in ((False, "replayDouble"), (True, "replayFloat")):
        parts.append(f"\nlet {label}: [String: Replay] = [\n")
        parts += [
            render_replay_entry(forms[f32])
            for forms in groups.values()
            if f32 in forms and replayable(forms[f32])
        ]
        parts.append("]\n")
    return "".join(parts)


def unit_text(p: Param, *, f32: bool) -> str:
    """Return the input text of one table cell."""
    t = arg_type(p, f32=f32)
    unit = "radian" if p.name in RADIAN_NAMES else "no unit"
    if p.kind in {"mat2", "mat4", "d", "slice"}:
        unit = "no unit"
    return f"`{p.name}: {t}` ({unit})"


def result_unit(f: Func) -> str:
    """Return the unit text of the result."""
    angles = "angles" in f.base or "weyl_coordinates" in f.base or f.base == "weyl_chamber"
    return "radian" if angles else "no unit"


def render_table(groups: dict[str, dict[bool, Func]], words: dict[str, str]) -> str:
    """Return the function table of the page."""
    rows = [
        "| Function | Inputs (unit) | Result (unit) | What it does |",
        "| --- | --- | --- | --- |",
    ]
    for base, forms in groups.items():
        f = forms[False]
        inputs = ", ".join(unit_text(p, f32=False) for p in f.params) or "none"
        what = first_sentence(words.get(base, f"Calls {f.cname}."))
        result = f"`{result_type(f)}` ({result_unit(f)})"
        rows.append(f"| `{camel(base)}` | {inputs} | {result} | {what} |")
    return "\n".join(rows) + "\n"


def render_sections(groups: dict[str, dict[bool, Func]], words: dict[str, str]) -> str:
    """Return the sections with the plain words of each function."""
    parts = []
    for base, forms in groups.items():
        if base in words:
            f = forms[False]
            params = ", ".join(f"{p.name}: {arg_type(p, f32=False)}" for p in f.params)
            parts.append(
                f"### `{camel(base)}`\n\n**In plain words:** {words[base]}\n\n"
                f"- **Call:** `{camel(base)}({params})`. The `Float` form takes `Float` "
                "values and gives the `F` types.\n"
            )
    return "\n".join(parts)


def render_page_block(groups: dict[str, dict[bool, Func]], words: dict[str, str]) -> str:
    """Return the text between the page markers."""
    note = (
        "Each function is a free function of the module `RiceMathUnitary` in lowerCamelCase. "
        "Each one has a `Double` form and a `Float` form, and each one throws "
        "`UnitaryError`. The `Float` form shares the line of the `Double` form.\n"
    )
    table = render_table(groups, words)
    return f"{BEGIN}\n\n{note}\n{table}\n{render_sections(groups, words)}\n{END}"


def replace_block(text: str, block: str) -> str:
    """Return the page text with the block between the markers replaced."""
    start, end = text.find(BEGIN), text.find(END)
    if start < 0 or end < start:
        message = "swift/README.md has no function markers"
        raise ValueError(message)
    return text[:start] + block + text[end + len(END) :]


def outputs() -> dict[Path, str]:
    """Return every file that the tool writes, with its text."""
    groups = group(parse_header(HEADER.read_text(encoding="utf-8")))
    words = plain_words(FUNCTIONS_MD.read_text(encoding="utf-8"))
    page = README.read_text(encoding="utf-8")
    return {
        SOURCES / "Types.swift": render_types(),
        SOURCES / "Support.swift": SUPPORT,
        SOURCES / "Functions.swift": render_functions(groups, words),
        REPLAY: render_replay(groups),
        README: replace_block(page, render_page_block(groups, words)),
    }


def main(argv: list[str]) -> int:
    """Run the command line: write the files, or with --check compare them."""
    check = "--check" in argv
    status = 0
    for path, text in outputs().items():
        old = path.read_text(encoding="utf-8") if path.is_file() else None
        if old == text:
            continue
        if check:
            name = path.relative_to(ROOT)
            sys.stderr.write(f"gen_swift: {name} differs; run tools/gen_swift.py\n")
            status = 1
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
    return status


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
