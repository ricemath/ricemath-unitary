"""Write the Kotlin wrapper and the function table of kotlin/README.md from the Java source."""

import re
import sys
from pathlib import Path

JAVA = Path("java/src/main/java/com/ricemath/unitary/Unitary.java")
OUT = Path("kotlin/src/main/kotlin/com/ricemath/unitary/kotlin/Unitary.kt")
PAGE = Path("kotlin/README.md")
BEGIN = "<!-- functions-table: begin, written by tools/gen_kotlin.py -->"
END = "<!-- functions-table: end -->"
SCALARS = {
    "double": "Double",
    "float": "Float",
    "int": "Int",
    "boolean": "Boolean",
    "double[]": "DoubleArray",
    "float[]": "FloatArray",
    "String": "String",
}
METHOD = re.compile(r"^  public static (\S+) (\w+)\(([^)]*)\) \{$")
RECORD = re.compile(r"^  public record (\w+)\(")
RESULT_WORDS = {
    "Mat2": "`Mat2`, a 2 by 2 matrix",
    "Mat4": "`Mat4`, a 4 by 4 matrix",
    "Complex": "`Complex` with `re` and `im`",
    "EulerAngles": "`EulerAngles` with `theta`, `phi`, `lambda` and `phase` (radians)",
    "SymmetricEigen": "`SymmetricEigen` with `phases` (radians) and `o`",
    "SpecialUnitary": "`SpecialUnitary` with `x` and `g` (radians)",
    "LocalFactors": "`LocalFactors` with `phase` (radians), `a` and `b`",
    "KakDecomposition": "`KakDecomposition` with `phase` (radians), `a0`, `a1`, `c`, `b0`, `b1`",
    "ChamberReduction": "`ChamberReduction` with `theta`, `raw`, `c` (radians) and `moves`",
    "Double": "a `Double`, no unit",
    "Int": "an `Int`, a count",
    "Boolean": "a `Boolean`",
    "DoubleArray": "a `DoubleArray`",
}
ANGLE_WORDS = ("Angles", "Weyl", "Phases", "Coordinates")


def kotlin_type(java: str) -> str:
    """Return the Kotlin type for a Java type name."""
    return SCALARS.get(java, java)


def float_form(java: str) -> bool:
    """Tell whether a Java type belongs to the float form."""
    return java in ("float", "float[]") or (java.endswith("F") and java[:-1].startswith("M"))


def read_docs(lines: list[str], end: int) -> tuple[str, dict[str, str]]:
    """Return the summary and the parameter texts of the javadoc above a line."""
    top = end - 1
    while not lines[top].strip().startswith("/**"):
        top -= 1
    summary = ""
    params: dict[str, str] = {}
    for raw in lines[top + 1 : end - 1]:
        text = raw.strip().lstrip("*").strip()
        if text.startswith("@param"):
            parts = text.split(None, 2)
            params[parts[1]] = parts[2] if len(parts) > 2 else ""
        elif text and not text.startswith("@") and not summary:
            summary = text
    return summary, params


def parse(text: str) -> tuple[list[str], list[dict[str, object]]]:
    """Return the record names and the public static methods of the Java class."""
    lines = text.split("\n")
    records: list[str] = []
    methods: list[dict[str, object]] = []
    for number, line in enumerate(lines):
        rec = RECORD.match(line)
        if rec:
            records.append(rec.group(1))
        found = METHOD.match(line)
        if not found:
            continue
        summary, docs = read_docs(lines, number)
        args = [a.strip().rsplit(" ", 1) for a in found.group(3).split(",") if a.strip()]
        methods.append(
            {
                "ret": found.group(1),
                "name": found.group(2),
                "args": args,
                "summary": summary,
                "docs": docs,
            },
        )
    return records, methods


def default_for(name: str, java: str) -> str:
    """Return the default value text of a parameter, or an empty text."""
    if name != "tol":
        return ""
    return " = 1e-6f" if java == "float" else " = 1e-9"


def render_method(method: dict[str, object]) -> str:
    """Return the Kotlin source of one wrapper function."""
    name = str(method["name"])
    args: list[list[str]] = method["args"]  # type: ignore[assignment]
    docs: dict[str, str] = method["docs"]  # type: ignore[assignment]
    sig = ", ".join(f"{a[1]}: {kotlin_type(a[0])}{default_for(a[1], a[0])}" for a in args)
    call = ", ".join(a[1] for a in args)
    ret = kotlin_type(str(method["ret"]))
    doc = [f" * {method['summary']}"]
    if args:
        doc.append(" *")
    doc += [f" * @param {a[1]} {docs.get(a[1], '')}" for a in args]
    if args:
        doc.append(" * @throws UnitaryException when the library rejects the input")
    body = "\n".join(doc)
    return f"/**\n{body}\n */\nfun {name}({sig}): {ret} = J.{name}({call})\n"


def render_source(records: list[str], methods: list[dict[str, object]]) -> str:
    """Return the text of the generated Kotlin file."""
    head = (
        "// DO NOT EDIT: written by tools/gen_kotlin.py from the Java package.\n"
        "// Change the Java source or the generator, then run the generator again.\n"
        "// The functions only call the Java methods. They do no calculation.\n"
        '@file:JvmName("UnitaryFunctions")\n\n'
        "package com.ricemath.unitary.kotlin\n\n"
        "import com.ricemath.unitary.Unitary as J\n\n"
        "/** The error that a rejected call throws. */\n"
        "typealias UnitaryException = com.ricemath.unitary.UnitaryException\n\n"
        "/** The kind of a [UnitaryException]. */\n"
        "typealias ErrorKind = com.ricemath.unitary.UnitaryException.Kind\n\n"
    )
    aliases = "".join(
        f"/** The result type [{r}] of the Java package. */\n"
        f"typealias {r} = com.ricemath.unitary.Unitary.{r}\n\n"
        for r in records
    )
    return head + aliases + "\n".join(render_method(m) for m in methods)


def table_row(group: list[dict[str, object]]) -> str:
    """Return one table line for the double form and the float form of a function."""
    method = group[0]
    name = str(method["name"])
    docs: dict[str, str] = method["docs"]  # type: ignore[assignment]
    args: list[list[str]] = method["args"]  # type: ignore[assignment]
    inputs = (
        ", ".join(f"`{a[1]}: {kotlin_type(a[0])}` ({docs.get(a[1], '')})" for a in args) or "none"
    )
    ret = kotlin_type(str(method["ret"]))
    result = RESULT_WORDS.get(ret, f"`{ret}`")
    if any(w in name for w in ANGLE_WORDS) and "Array" in ret:
        result += " in radians"
    summary = str(method["summary"]).replace("|", "/")
    return f"| `{name}` | {inputs} | {result} | {summary} |"


def render_table(methods: list[dict[str, object]]) -> str:
    """Return the function table of the page, one line for each function."""
    groups: dict[str, list[dict[str, object]]] = {}
    for method in methods:
        args: list[list[str]] = method["args"]  # type: ignore[assignment]
        if any(float_form(a[0]) for a in args):
            groups.setdefault(str(method["name"]), [])
            continue
        groups.setdefault(str(method["name"]), []).append(method)
    head = (
        "| Function | Inputs, with units | Result, with unit | What it does |\n"
        "| --- | --- | --- | --- |\n"
    )
    return head + "\n".join(table_row(g) for g in groups.values() if g)


def replace_table(page: str, table: str) -> str:
    """Return the page with the text between the two marker comments replaced."""
    start = page.index(BEGIN) + len(BEGIN)
    stop = page.index(END)
    return page[:start] + "\n\n" + table + "\n\n" + page[stop:]


def main(argv: list[str]) -> int:
    """Write the files, or with --check compare them and fail on a difference."""
    records, methods = parse(JAVA.read_text(encoding="utf-8"))
    source = render_source(records, methods)
    page = replace_table(PAGE.read_text(encoding="utf-8"), render_table(methods))
    files = {OUT: source, PAGE: page}
    if "--check" in argv:
        stale = [str(p) for p, t in files.items() if not p.is_file() or p.read_text() != t]
        if stale:
            message = f"generated text differs, run tools/gen_kotlin.py: {stale}"
            sys.stderr.write(message + "\n")
            return 1
        return 0
    for path, text in files.items():
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
