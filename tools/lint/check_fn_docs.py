"""Check public function rustdoc sections using only the standard library.

Run with python3 -I tools/lint/check_fn_docs.py. Scan src/**/*.rs, including public
methods and const functions. Restricted visibility and trait declarations without
`pub fn` are outside this check. Only headings outside fenced examples count.
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
LEXEME = re.compile(r'//[^\n]*|/\*|r(\#*)"|"(?:\\.|[^"\\])*"|\'(?:\\.|[^\'\\])\'', re.DOTALL)
FUNCTION = re.compile(r"\bpub\s+(?:(?:const|async|unsafe|extern)\s+)*fn\s+(\w+)")


def mask_noncode(source: str) -> str:
    """Blank comments and literals while retaining offsets and line numbers."""
    masked = list(source)
    position = 0
    while match := LEXEME.search(source, position):
        end = match.end()
        if match.group() == "/*":
            depth = 1
            while depth and end < len(source):
                marker = re.search(r"/\*|\*/", source[end:])
                if marker is None:
                    end = len(source)
                    break
                depth += 1 if marker.group() == "/*" else -1
                end += marker.end()
        elif match.group(1) is not None:
            closing = '"' + match.group(1)
            found = source.find(closing, end)
            end = len(source) if found < 0 else found + len(closing)
        for index in range(match.start(), end):
            if source[index] != "\n":
                masked[index] = " "
        position = end
    return "".join(masked)


def attached_docs(source: str, code: str, start: int) -> str:
    """Read the attached /// block, skipping balanced outer attributes."""
    end = start
    while True:
        end = len(source[:end].rstrip())
        if not end or code[end - 1] != "]":
            break
        depth = 1
        cursor = end - 1
        while cursor and depth:
            cursor -= 1
            depth += (code[cursor] == "]") - (code[cursor] == "[")
        if not cursor or code[cursor - 1] != "#":
            break
        end = cursor - 1
    docs = []
    for line in reversed(source[:end].splitlines()):
        stripped = line.lstrip()
        if stripped.startswith("///") and not stripped.startswith("////"):
            docs.append(stripped[3:].strip())
        elif stripped:
            break
    return "\n".join(reversed(docs))


def headings(docs: str) -> set[str]:
    """Return level-one headings outside backtick or tilde fences."""
    sections = set()
    fence = ""
    for line in docs.splitlines():
        if marker := re.match(r"(`{3,}|~{3,})", line):
            run = marker.group()
            if not fence:
                fence = run
            elif run[0] == fence[0] and len(run) >= len(fence):
                fence = ""
        elif not fence and line.startswith("# "):
            sections.add(line.rstrip("# "))
    return sections


def check_source(path: str, source: str) -> list[str]:
    """Return file:line diagnostics for each public function missing sections."""
    code = mask_noncode(source)
    errors = []
    for function in FUNCTION.finditer(code):
        # Find the end of the parameter list, including array and callback types.
        cursor = code.index("(", function.end()) + 1
        depth = 1
        while depth and cursor < len(code):
            depth += (code[cursor] == "(") - (code[cursor] == ")")
            cursor += 1
        required = ["# Usage", "# Examples", "# See also"]
        # Anchor Result to the return type, not an argument or a where bound.
        if re.match(r"\s*->\s*(?:\w+\s*::\s*)*Result\s*<", code[cursor:]):
            required.append("# Errors")
        present = headings(attached_docs(source, code, function.start()))
        missing = [section for section in required if section not in present]
        if missing:
            line = source.count("\n", 0, function.start()) + 1
            errors.append(f"{path}:{line}: {function.group(1)}: missing {', '.join(missing)}")
    return errors


def main() -> int:
    """Check every Rust source file and return a failing exit code on omissions."""
    errors = []
    for path in sorted((ROOT / "src").rglob("*.rs")):
        errors.extend(check_source(str(path.relative_to(ROOT)), path.read_text(encoding="utf-8")))
    for error in errors:
        print(error, file=sys.stderr)
    if errors:
        return 1
    print("check_fn_docs: all public functions have the required rustdoc sections")
    return 0


if __name__ == "__main__":
    sys.exit(main())
