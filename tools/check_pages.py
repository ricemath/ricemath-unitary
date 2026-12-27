#!/usr/bin/env python3
"""Checks the user pages (standard library only). Use --self-test to test the checker itself."""

import re
import sys
from pathlib import Path

BASE = "https://github.com/ricemath/ricemath-unitary/blob/main/"
UC = BASE + "docs/pages/under-construction.md#"
MARK = "<!-- user-page -->"
PREP = "<!-- package: in preparation -->"
_LANGS = (
    "Rust=README.md;Go=go/README.md;Python=python/README.md;"
    "JavaScript and TypeScript=wasm/js/README.md;C=docs/c-api.md;R=r/README.md;"
    "Perl=docs/perl.md;Java=java/README.md;Ada=#ada;Kotlin=kotlin/README.md;"
    "Fortran=fortran/README.md;COBOL=cobol/README.md;MATLAB and Octave=docs/matlab.md;"
    "C# and .NET=csharp/README.md;Excel=docs/excel.md;PHP=php/README.md;"
    "Swift=swift/README.md;Visual Basic=vb/README.md"
)


def _link(item: str) -> str:
    """Make one Markdown link of a name=target item."""
    name, target = item.split("=")
    if target.startswith("#"):
        return f"[{name} (under construction)]({UC}{target[1:]})"
    return f"[{name}]({BASE}{target})"


LANGUAGES = "**Languages:** " + " | ".join(_link(i) for i in _LANGS.split(";"))
FOOTER = (
    "---\n"
    "**[justanyone.com](https://justanyone.com)** is the home page of "
    "Kevin J. Rice, who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the "
    f"[MIT licence]({BASE}LICENSE-MIT) or the "
    f"[Apache Licence 2.0]({BASE}LICENSE-APACHE), at your option.\n\n" + MARK
)
BANNED = (
    *("factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture"),
    *("route O", "route X", "not yet published", "names no overlap"),
)
PAGES = [
    *("README.md", "python/README.md", "wasm/js/README.md"),
    *("go/README.md", "r/README.md", "cobol/README.md", "java/README.md"),
    "csharp/README.md", "fortran/README.md",
    *("kotlin/README.md", "php/README.md", "swift/README.md", "vb/README.md"),
]
GLOBS = ["docs/*.md", "docs/pages/*.md"]
SPECIAL = ("functions.md", "under-construction.md")
LABEL = "**In plain words:**"


def norm(name: str) -> str:
    """Return the compare form of a name."""
    return name.replace("_", "").lower()


def crate_functions(lib: str) -> list[str]:
    """Return the public function names that the crate root exports."""
    names: list[str] = []
    for block in re.findall(r"^pub use \w+::(\{[^}]*\}|\w+);", lib, re.MULTILINE | re.DOTALL):
        names += [n for n in re.findall(r"\w+", block) if n[0].islower()]
    return names


def sections(text: str) -> list[tuple[str, str]]:
    """Return a list of (header, body) for each ### section."""
    parts = re.split(r"^###\s+(.*)$", text, flags=re.MULTILINE)
    out = []
    for i in range(1, len(parts), 2):
        body = re.split(r"^##\s", parts[i + 1], flags=re.MULTILINE)[0]
        out.append((parts[i], body))
    return out


def plain(body: str) -> str | None:
    """Return the In plain words paragraph of a body."""
    if LABEL not in body:
        return None
    return " ".join(body.split(LABEL, 1)[1].split("\n\n", maxsplit=1)[0].split())


def doc_map(text: str) -> dict[str, str | None]:
    """Map the normal form of each function name in a header to its plain words (or None)."""
    found = {}
    for header, body in sections(text):
        found.update({norm(t): plain(body) for t in re.findall(r"\w+", header)})
    return found


def lookup(found: dict[str, str | None], name: str) -> tuple[bool, str | None]:
    """Find a function by its compare form, with an optional New prefix."""
    k = next((k for k in (norm(name), "new" + norm(name)) if k in found), None)
    if k is None:
        return False, None
    return True, found.get(k)


def check_functions_page(text: str, funcs: list[str]) -> list[str]:
    """Check each function has a header and a paragraph in functions.md."""
    faults: list[str] = []
    found = doc_map(text)
    for f in funcs:
        ok, para = lookup(found, f)
        if not ok:
            faults.append(f"no ### header for function {f}")
        elif not para:
            faults.append(f"function {f} has no In plain words paragraph")
    return faults


def check_page(name: str, text: str, funcs: list[str], ref: dict) -> list[str]:
    """Check one user page. ref maps normal names to the plain words of functions.md."""
    faults = []
    if LANGUAGES not in text.split("\n"):
        faults.append("the Languages line is missing or changed")
    if FOOTER not in text:
        faults.append("the footer text is missing or changed")
    base = name.rsplit("/", 1)[-1]
    if base not in SPECIAL and "\n## Release notes" not in "\n" + text:
        faults.append("## Release notes is missing")
    low = text.split("\n## Technical notes", maxsplit=1)[0].lower()
    faults += [f"banned text: {b}" for b in BANNED if b.lower() in low]
    if base in SPECIAL or PREP in text.split("\n"):
        return faults
    return faults + check_functions_in_page(text, funcs, ref)


def check_functions_in_page(text: str, funcs: list[str], ref: dict) -> list[str]:
    """Check each function is documented with the exact plain words, or skipped."""
    faults = []
    found = doc_map(text)
    skipped = set()
    for m in re.finditer(r"^Not in this language:(.*)$", text, re.MULTILINE):
        skipped |= {norm(n) for n in re.findall(r"[A-Za-z0-9_]+", m.group(1))}
    for f in funcs:
        ok, para = lookup(found, f)
        if not ok:
            if not {norm(f), "new" + norm(f)} & skipped:
                faults.append(f"function {f} is not documented, and no Not in this language line")
        elif para != ref.get(norm(f)):
            faults.append(f"function {f} has changed In plain words text")
    return faults


def run(root: str = ".") -> tuple[list[tuple[str, str]], int]:
    """Run all checks under root."""
    funcs = crate_functions(Path(f"{root}/src/lib.rs").read_text(encoding="utf-8"))
    ftext = Path(f"{root}/docs/pages/functions.md").read_text(encoding="utf-8")
    faults = [("docs/pages/functions.md", m) for m in check_functions_page(ftext, funcs)]
    ref = {norm(f): doc_map(ftext).get(norm(f)) for f in funcs}
    files = PAGES.copy()
    for g in GLOBS:
        files += sorted(str(p.relative_to(root)) for p in Path(root).glob(g))
    for rel in dict.fromkeys(files):
        path = Path(root) / rel
        text = path.read_text(encoding="utf-8") if path.is_file() else ""
        if MARK not in text.split("\n"):
            continue
        faults += [(rel, m) for m in check_page(rel, text, funcs, ref)]
    return faults, len(funcs)


def self_test() -> None:
    """Test the checker itself."""
    funcs = ["rafter_length", "slope"]
    fn = (
        "### rafter_length\n\n**In plain words:** Tells the length.\n\n"
        "### slope\n\n**In plain words:** Tells the slope.\n"
    )
    assert not check_functions_page(fn, funcs)
    assert check_functions_page(fn.partition("### slope")[0], funcs)
    assert check_functions_page(fn.replace("**In plain words:** Tells the slope.", ""), funcs)
    ref = {"rafterlength": "Tells the length.", "slope": "Tells the slope."}
    tail = f"\n## Release notes\n\nNew.\n\n{LANGUAGES}\n\n{FOOTER}\n"
    page = (
        "# Go\n\n### NewRafterLength\n\n**In plain words:** Tells the length.\n\n"
        "### Slope\n\n**In plain words:** Tells the slope.\n" + tail
    )
    cases = {
        "missing function": page.replace("### Slope", "### Other"),
        "changed words": page.replace("Tells the slope.", "Tells a slope."),
        "missing footer": page.replace("is the home page", "is a page"),
        "banned text": page.replace("# Go", "# Go\n\nSee PLAN.md."),
        "missing languages": page.replace("**Languages:**", "**Tongues:**"),
        "missing release notes": page.replace("## Release notes", "## Notes"),
    }
    for label, bad in cases.items():
        assert check_page("go/README.md", bad, funcs, ref), label
    skip = page.replace("### Slope", "### Other") + "\nNot in this language: slope\n"
    for ok in (skip, page + "\n## Technical notes\n\nThe fixture is here.\n", page):
        assert not check_page("go/README.md", ok, funcs, ref)
    prep = (
        "# Kotlin\n\n" + PREP + "\nThe Kotlin package is in preparation.\n" + tail
    )
    assert not check_page("kotlin/README.md", prep, funcs, ref)
    assert check_page("kotlin/README.md", prep.replace(PREP + "\n", ""), funcs, ref)
    assert check_page("kotlin/README.md", prep.replace("## Release notes", "## Notes"), funcs, ref)
    print("check_pages self-test ok")


def main() -> int:
    """Run the command line."""
    if "--self-test" in sys.argv:
        return self_test() or 0
    faults, count = run()
    for rel, msg in faults:
        print(f"check_pages: {rel}: {msg}")
    if not faults:
        print(f"check_pages: ok ({count} functions)")
    return 1 if faults else 0


if __name__ == "__main__":
    sys.exit(main())
