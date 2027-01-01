# Exact numbers use integer fractions; cited marks measured values, exact-ok marks limits or tables.
"""Check Rust decimal literals without rounding them to binary floats."""

import re
import sys
from collections.abc import Iterator
from fractions import Fraction
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TOKEN = re.compile(
    r"(?P<stop>^[ \t]*#\[cfg\(test\)\][ \t]*\r?$)"
    r"|(?P<comment>//[^\n]*)|(?P<block>/\*)"
    r'|(?P<raw>(?:br|cr|r)(?P<hashes>\#*)")'
    r'|(?P<string>"(?:\\[\s\S]|[^"\\])*")'
    r"|(?P<char>'(?:\\(?:u\{[0-9a-fA-F_]+\}|x[0-9a-fA-F]{2}|[^\n])|[^'\\\n])')"
    r"|(?P<number>0[xob][\w]*|[0-9][0-9_]*"
    r"(?:\.[0-9][0-9_]*|\.(?![.\w]))?"
    r"(?:[eE][+-]?_*[0-9][0-9_]*)?(?:[a-zA-Z][a-zA-Z0-9_]*)?)"
    r"|(?P<word>[^\W\d]\w*)|(?P<range>\.\.=?)|(?P<other>[\s\S])",
    re.MULTILINE,
)
MARK = re.compile(r"\s*(cited|exact-ok)(-begin|-end)?(?::(.*))?\s*\Z")
FLOAT_SUFFIX = re.compile(r"f(?:32|64)\Z")


def block_end(text: str, start: int) -> int:
    """Skip a Rust block comment, including nested block comments."""
    depth = 1
    position = start
    while depth and position < len(text):
        pair = text[position : position + 2]
        if pair in {"/*", "*/"}:
            depth += 1 if pair == "/*" else -1
            position += 2
        else:
            position += 1
    return position


def tokens(text: str) -> Iterator[tuple[str, str, int]]:
    """Yield code tokens and line comments, excluding Rust quoted text."""
    position, line = 0, 1
    while position < len(text):
        match = TOKEN.match(text, position)
        if match is None:
            message = "Rust scanner did not advance"
            raise RuntimeError(message)
        kind = match.lastgroup or "other"
        end = match.end()
        if kind == "stop":
            return
        if kind == "block":
            end = block_end(text, end)
        elif kind in {"raw", "hashes"}:
            close = '"' + match.group("hashes")
            found = text.find(close, end)
            end = len(text) if found < 0 else found + len(close)
        elif kind not in {"string", "char"}:
            yield kind, match.group(), line
        line += text.count("\n", position, end)
        position = end


def decimal_literal(literal: str) -> bool:
    """Distinguish decimal float tokens from integer and base-prefixed tokens."""
    if literal.startswith(("0x", "0o", "0b")):
        return False
    return bool(
        "." in literal
        or re.match(r"[0-9]+[eE][+-]?[0-9]", literal.replace("_", ""))
        or FLOAT_SUFFIX.search(literal)
    )


def is_exact(literal: str) -> bool:
    """Test the reduced denominator of a decimal value using integer arithmetic."""
    value = FLOAT_SUFFIX.sub("", literal).replace("_", "")
    denominator = Fraction(value).denominator
    return denominator & (denominator - 1) == 0


def source_lines(text: str) -> tuple[dict[int, list[str]], dict[int, list[str]]]:
    """Collect float tokens and actual line comments by source line."""
    numbers: dict[int, list[str]] = {}
    comments: dict[int, list[str]] = {}
    previous = ""
    for kind, value, line in tokens(text):
        if kind == "comment":
            comments.setdefault(line, []).append(value[2:])
        elif kind == "number" and previous != "." and decimal_literal(value):
            numbers.setdefault(line, []).append(value)
        if kind != "comment" and not value.isspace():
            previous = value
    return numbers, comments


def line_marks(comments: list[str], active: set[str]) -> tuple[bool, list[str]]:
    """Apply citation and exact-number marks, rejecting marks without a reason."""
    permitted = False
    errors = []
    for comment in comments:
        mark = MARK.fullmatch(comment)
        if mark is None:
            continue
        family, action, reason = mark.groups()
        if action == "-end":
            active.discard(family)
        elif not reason or not reason.strip():
            errors.append(f"{family}{action or ''}: mark needs text after the colon")
        elif action == "-begin":
            active.add(family)
        else:
            permitted = True
    return permitted or bool(active), errors


def check_text(path: str, text: str) -> list[str]:
    """Return exact-number diagnostics for Rust source text."""
    numbers, comments = source_lines(text)
    active: set[str] = set()
    errors = []
    for line in sorted(numbers.keys() | comments.keys()):
        permitted, mark_errors = line_marks(comments.get(line, []), active)
        errors.extend(f"{path}:{line}: {error}" for error in mark_errors)
        errors.extend(
            f"{path}:{line}: literal {literal} is not exact; use a fraction or mark"
            for literal in numbers.get(line, [])
            if not permitted and not is_exact(literal)
        )
    return errors


def passing_cases() -> tuple[str, ...]:
    """List every required passing form and lexical boundary regressions."""
    return (
        "1.0 / 3.0",
        "0.5 + 1.5 + 0.125 + 1e3 + 1e0 + 2.0e1",
        "0.1; // cited: Smith 1990",
        "// cited-begin: Smith 1990\n0.1\n0.2\n// cited-end",
        "1e-18; // exact-ok: stop limit",
        "// exact-ok-begin: formula 4/405\n0.3\n// exact-ok-end",
        "7; 0xFF; 0b1; 0o7; 1_000",
        "pair.0 + pair.1.0; 1..2; 1.max(2); 3u8",
        '"0.1"; // 0.1\n/* 0.1 /* nested 0.1 */ 0.1 */ r#"0.3"#',
        "3f64 + 2_f32 + 1_000.5",
        "#[cfg(test)]\n0.3",
        "fn f<'a>(x: &'a f64) {}",
        "'a'; '\\x31'; '\\u{31}'; '\\''; b'0'",
        'br##"0.1 " # 0.2"##; cr#"0.3"#; b"0.1"; c"0.2"',
        '"escaped \\" 0.1"; /*\n#[cfg(test)]\n*/ 0.5',
        "0xff_u32 + 0o7_u8 + 0b1_u16 + 7usize + 1..=3",
        "some_0_1 + f64 + r#name + 0.125_f64",
        "1e_3 + 1e+_0 + 1. + 0.000_f64",
    )


def failing_cases() -> tuple[tuple[str, str, int], ...]:
    """List rounded values and their expected diagnostic line and literal."""
    literals = (
        "0.3333333333333333",
        "0.1_f64",
        "0.1f32",
        "1e-7",
        "2.5e-3",
        "3.1_41",
        "1_000.1",
        "1.1e0",
    )
    return (
        *((literal, literal, 1) for literal in literals),
        ("0.1; // cited:", "0.1", 1),
        ("0.5..0.1", "0.1", 1),
        ("1e-_7", "1e-_7", 1),
        ("0.5..=0.1", "0.1", 1),
        ("0.1; // exact-ok:", "0.1", 1),
        ("// cited-end\n0.1", "0.1", 2),
        ("// cited-begin: source\n0.2\n// cited-end\n0.1", "0.1", 4),
        ("0.1; // note: cited: x", "0.1", 1),
        ('"// cited: source"; 0.1', "0.1", 1),
        ("/* #[cfg(test)] */\n0.1", "0.1", 2),
        ('r#"\n#[cfg(test)]\n"#; 0.1', "0.1", 3),
        ("/* // cited-begin: source */ 0.1", "0.1", 1),
        ("'a: loop { break 'a; } 0.1", "0.1", 1),
        ("// exact-ok-begin: table\n0.1\n// exact-ok-end\n0.2", "0.2", 4),
    )


def self_test() -> None:
    """Check required passes, failures, malformed marks, and diagnostic spelling."""
    for text in passing_cases():
        errors = check_text("case.rs", text)
        if errors:
            message = f"self-test pass failed: {text!r}: {errors}"
            raise SystemExit(message)
    for text, literal, line in failing_cases():
        expected = f"case.rs:{line}: literal {literal} is not exact; use a fraction or mark"
        if expected not in check_text("case.rs", text):
            message = f"self-test rejection failed: {text!r}"
            raise SystemExit(message)
    for text in ("// cited-begin:", "// exact-ok-begin:", "// cited: ", "// exact-ok:\t"):
        if not check_text("case.rs", text):
            message = f"self-test empty mark failed: {text!r}"
            raise SystemExit(message)
    print("check_exact_numbers self-test: ok")


def check_scope(root: Path) -> list[str]:
    """Check each path in the scope and reject nonexistent or unreadable files."""
    errors = []
    for line in (root / "tools/exact_scope.txt").read_text(encoding="utf-8").splitlines():
        if not line.strip():
            continue
        path = root / line
        if not path.is_file():
            errors.append(f"{line}: not a file")
        else:
            errors.extend(check_text(line, path.read_text(encoding="utf-8")))
    return errors


def main() -> int:
    """Run either the in-memory self-test or the repository scope check."""
    if sys.argv[1:] == ["--self-test"]:
        self_test()
        return 0
    if sys.argv[1:]:
        print("usage: check_exact_numbers.py [--self-test]", file=sys.stderr)
        return 1
    try:
        errors = check_scope(ROOT)
    except OSError as error:
        print(f"check_exact_numbers: {error}", file=sys.stderr)
        return 1
    if errors:
        print("\n".join(errors), file=sys.stderr)
        return 1
    print("check_exact_numbers: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
