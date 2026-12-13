#!/usr/bin/env python3
"""Checks the user pages (standard library only). Use --self-test to test the checker itself."""
import glob
import re
import sys

BASE = "https://github.com/ricemath/ricemath-unitary/blob/main/"
UC = BASE + "docs/pages/under-construction.md#"
MARK = "<!-- user-page -->"
LANGUAGES = (
    "**Languages:** "
    + " | ".join(
        f"[{name}]({url})"
        for name, url in (
            ("Rust", BASE + "README.md"),
            ("Go", BASE + "go/README.md"),
            ("Python", BASE + "python/README.md"),
            ("JavaScript and TypeScript", BASE + "wasm/js/README.md"),
            ("C", BASE + "docs/c-api.md"),
            ("R (under construction)", UC + "r"),
            ("Perl", BASE + "docs/perl.md"),
            ("Java (under construction)", UC + "java"),
            ("Ada (under construction)", UC + "ada"),
            ("Kotlin (under construction)", UC + "kotlin"),
            ("Fortran (under construction)", UC + "fortran"),
            ("MATLAB and Octave", BASE + "docs/matlab.md"),
            ("C# and .NET (under construction)", UC + "csharp"),
            ("Excel", BASE + "docs/excel.md"),
            ("PHP (under construction)", UC + "php"),
            ("Swift (under construction)", UC + "swift"),
            ("Visual Basic (under construction)", UC + "vb"),
        )
    )
)
FOOTER = (
    "---\n"
    "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the "
    f"[MIT licence]({BASE}LICENSE-MIT) or the [Apache Licence 2.0]({BASE}LICENSE-APACHE), at your option.\n\n"
    + MARK
)
BANNED = ["factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture",
          "route O", "route X", "not yet published", "names no overlap"]
PAGES = ["README.md", "python/README.md", "wasm/js/README.md", "go/README.md"]
GLOBS = ["docs/*.md", "docs/pages/*.md"]
SPECIAL = ("functions.md", "under-construction.md")
LABEL = "**In plain words:**"


def norm(name):
    return name.replace("_", "").lower()


def crate_functions(lib):
    names = []
    for block in re.findall(r"^pub use \w+::(\{[^}]*\}|\w+);", lib, re.MULTILINE | re.DOTALL):
        names += [n for n in re.findall(r"\w+", block) if n[0].islower()]
    return names


def sections(text):
    """Return a list of (header, body) for each ### section."""
    parts = re.split(r"^###\s+(.*)$", text, flags=re.MULTILINE)
    out = []
    for i in range(1, len(parts), 2):
        body = re.split(r"^##\s", parts[i + 1], flags=re.MULTILINE)[0]
        out.append((parts[i], body))
    return out


def plain(body):
    at = body.find(LABEL)
    if at < 0:
        return None
    para = body[at + len(LABEL):].split("\n\n")[0]
    return " ".join(para.split())


def doc_map(text):
    """Map the normal form of each function name in a header to its plain words (or None)."""
    found = {}
    for header, body in sections(text):
        for tok in re.findall(r"[A-Za-z0-9_]+", header):
            found.setdefault(norm(tok), plain(body))
    return found


def lookup(found, name):
    key = norm(name)
    for k in (key, "new" + key):
        if k in found:
            return True, found[k]
    return False, None


def check_functions_page(text, funcs):
    faults = []
    found = doc_map(text)
    for f in funcs:
        ok, para = lookup(found, f)
        if not ok:
            faults.append(f"no ### header for function {f}")
        elif not para:
            faults.append(f"function {f} has no In plain words paragraph")
    return faults


def check_page(name, text, funcs, ref):
    """Check one user page. ref maps normal names to the plain words of functions.md."""
    faults = []
    lines = text.split("\n")
    if LANGUAGES not in lines:
        faults.append("the Languages line is missing or changed")
    if FOOTER not in text:
        faults.append("the footer text is missing or changed")
    base = name.rsplit("/", 1)[-1]
    if base not in SPECIAL and "\n## Release notes" not in "\n" + text:
        faults.append("## Release notes is missing")
    head = text.split("\n## Technical notes")[0] if "\n## Technical notes" in text else text
    low = head.lower()
    faults += [f"banned text: {b}" for b in BANNED if b.lower() in low]
    if base in SPECIAL:
        return faults
    return faults + check_functions_in_page(text, funcs, ref)


def check_functions_in_page(text, funcs, ref):
    """Check each function is documented with the exact plain words, or skipped."""
    faults = []
    found = doc_map(text)
    skipped = set()
    for m in re.finditer(r"^Not in this language:(.*)$", text, re.MULTILINE):
        skipped |= {norm(n) for n in re.findall(r"[A-Za-z0-9_]+", m.group(1))}
    for f in funcs:
        ok, para = lookup(found, f)
        if not ok:
            if norm(f) not in skipped and "new" + norm(f) not in skipped:
                faults.append(f"function {f} is not documented and not in a Not in this language line")
        elif para != ref.get(norm(f)):
            faults.append(f"function {f} has changed In plain words text")
    return faults


def read(path):
    with open(path, encoding="utf-8") as handle:
        return handle.read()


def run(root="."):
    funcs = crate_functions(read(f"{root}/src/lib.rs"))
    ftext = read(f"{root}/docs/pages/functions.md")
    faults = [("docs/pages/functions.md", m) for m in check_functions_page(ftext, funcs)]
    ref = {norm(f): doc_map(ftext).get(norm(f)) for f in funcs}
    files = PAGES.copy()
    for g in GLOBS:
        files += sorted(p[len(root) + 1:] for p in glob.glob(f"{root}/{g}"))
    for rel in dict.fromkeys(files):
        try:
            text = read(f"{root}/{rel}")
        except OSError:
            continue
        if MARK not in text.split("\n"):
            continue
        faults += [(rel, m) for m in check_page(rel, text, funcs, ref)]
    return faults, len(funcs)


def self_test():
    funcs = ["rafter_length", "slope"]
    fn = "### rafter_length\n\n**In plain words:** Tells the length.\n\n### slope\n\n**In plain words:** Tells the slope.\n"
    assert not check_functions_page(fn, funcs)
    assert check_functions_page(fn.split("### slope")[0], funcs), "missing section"
    assert check_functions_page(fn.replace("**In plain words:** Tells the slope.", ""), funcs)
    ref = {norm(f): p for f, p in (("rafter_length", "Tells the length."), ("slope", "Tells the slope."))}
    tail = f"\n## Release notes\n\nNew.\n\n{LANGUAGES}\n\n{FOOTER}\n"
    page = "# Go\n\n### NewRafterLength\n\n**In plain words:** Tells the length.\n\n### Slope\n\n**In plain words:** Tells the slope.\n" + tail
    assert not check_page("go/README.md", page, funcs, ref), check_page("go/README.md", page, funcs, ref)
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
    ok = page.replace("### Slope", "### Other") + "\nNot in this language: slope\n"
    assert not check_page("go/README.md", ok, funcs, ref), "Not in this language line"
    ok = page + "\n## Technical notes\n\nThe fixture is here.\n"
    assert not check_page("go/README.md", ok, funcs, ref), "Technical notes section"
    assert not check_page("docs/pages/functions.md", f"{LANGUAGES}\n\n{FOOTER}\n", funcs, ref)
    print("check_pages self-test ok")


def main():
    if "--self-test" in sys.argv:
        self_test()
        return 0
    faults, count = run(".")
    for rel, msg in faults:
        print(f"check_pages: {rel}: {msg}")
    if faults:
        return 1
    print(f"check_pages: ok ({count} functions)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
