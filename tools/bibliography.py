"""Check and write the bibliography of the public functions.

Run `python3 -I tools/bibliography.py --check` (the gate does) or `--write` (makes the generated
files). Python standard library only. The form is in docs/bibliography/README.md.
"""

import re
import sys
import tomllib
from pathlib import Path

KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
OWN_KINDS = {"derived", "definition"}  # complete by their method section
READS = {"direct", "via", "none"}
ROLES = {"formula", "algorithm", "constants", "range", "see-also"}
WORK_KINDS = {"paper", "book", "standard", "report", "dataset", "web", "code"}
READ_WORDS = {"direct": "read directly", "via": "read through another work",
              "none": "not read"}
FN_RE = re.compile(r"^(\s*)pub (?:const )?fn (\w+)")
IMPL_RE = re.compile(r"^impl(?:<[^>]*>)?\s+(?!.*\bfor\b)(\w+)")
MARK = "/// # References"
# The README uses absolute links.
README_BASE = "https://github.com/ricemath/ricemath-unitary/blob/main/"


def public_files(root: Path) -> list[Path]:
    """Return the source files whose items are public."""
    lib = (root / "src" / "lib.rs").read_text(encoding="utf-8")
    mods = set(re.findall(r"^pub mod (\w+);", lib, re.MULTILINE))
    mods |= set(re.findall(r"^pub use (\w+)::", lib, re.MULTILINE))
    return [root / "src" / f"{m}.rs" for m in sorted(mods) if (root / "src" / f"{m}.rs").is_file()]


def public_functions(root: Path) -> dict[str, tuple[Path, int]]:
    """Return name -> (file, line index) of each public function."""
    out: dict[str, tuple[Path, int]] = {}
    for path in public_files(root):
        owner = None
        for i, line in enumerate(path.read_text(encoding="utf-8").splitlines()):
            if line.startswith("impl"):
                m = IMPL_RE.match(line)
                owner = m.group(1) if m else None
            elif line[:1].strip() and not line.startswith(("}", "#", "//")):
                owner = None
            f = FN_RE.match(line)
            if f:
                method = f"{owner}::{f.group(2)}" if owner else None
                name = method if f.group(1) else f.group(2)
                if name:
                    out[name] = (path, i)
    return out


def slug(heading: str) -> str:
    """Return the anchor of a heading (the GitHub form)."""
    return re.sub(r"[^\w\- ]", "", heading.strip().lower().replace("`", "")).replace(" ", "-")


def headings(path: Path) -> set[str]:
    """Return the anchors of the headings of a markdown file."""
    if not path.is_file():
        return set()
    text = path.read_text(encoding="utf-8")
    return {slug(m.group(1)) for m in re.finditer(r"^#+\s+(.*)$", text, re.MULTILINE)}


def load(root: Path) -> tuple[dict, dict, dict[str, str], set[str]]:
    """Load the register files."""
    b = root / "docs" / "bibliography"
    works = tomllib.loads((b / "works.toml").read_text(encoding="utf-8"))
    funcs = tomllib.loads((b / "functions.toml").read_text(encoding="utf-8"))
    gaps: dict[str, str] = {}
    for line in (root / "docs" / "missing-citations.txt").read_text(encoding="utf-8").splitlines():
        if line.strip():
            n, _, why = line.partition("\t")
            gaps[n] = why
    first = {x.strip() for x in (b / "first-gaps.txt").read_text(encoding="utf-8").splitlines()
             if x.strip()}
    return works, funcs, gaps, first


def entry_of(funcs: dict, name: str) -> tuple[str, dict] | None:
    """Return the entry key and entry for a function name."""
    if name in funcs:
        return name, funcs[name]
    star = name.split("::", maxsplit=1)[0] + "::*" if "::" in name else None
    if star and star in funcs:
        return star, funcs[star]
    return None


def is_complete(funcs: dict, name: str, seen: frozenset = frozenset()) -> bool:
    """Say whether a function is complete (the rule of the README)."""
    got = entry_of(funcs, name)
    if got is None or name in seen:
        return False
    e = got[1]
    kind = e.get("kind")
    if kind == "same-as":
        return e.get("of") is not None and is_complete(funcs, e["of"], seen | {name})
    if kind in OWN_KINDS:
        return True
    return any(r.get("read") in ("direct", "via") and r.get("locator") not in (None, "", "missing")
               for r in e.get("refs", []))


def check_ref(key: str, r: dict, works: dict, errors: list[str]) -> None:
    """Check one ref of an entry."""
    where = f"functions.toml: [{key!r}]"
    if r.get("work") not in works:
        errors.append(f"{where} ref names the work {r.get('work')!r} that is not in works.toml")
    if r.get("read") not in READS:
        errors.append(f"{where} ref read must be direct, via or none")
    if r.get("role") not in ROLES:
        errors.append(f"{where} ref role must be one of {sorted(ROLES)}")
    if r.get("read") == "via" and r.get("via") not in works:
        errors.append(f"{where} read via needs via = <key of a work>")
    if r.get("read") in ("direct", "via") and r.get("locator") in (None, "", "missing"):
        errors.append(f"{where} a direct or via ref needs a locator")
    if r.get("read") == "none" and r.get("locator") != "missing":
        errors.append(f'{where} a ref that was not read has locator "missing"')


def check_entry(root: Path, key: str, e: dict, names: set[str], works: dict) -> list[str]:
    """Check one entry of functions.toml; return the errors."""
    errors: list[str] = []
    where = f"functions.toml: [{key!r}]"
    base = key.split("::", maxsplit=1)[0]
    known = any(n.startswith(base + "::") for n in names) if key.endswith("::*") else key in names
    if not known:
        errors.append(f"{where} is not a public function in src/")
    kind = e.get("kind")
    if kind not in KINDS:
        return [f"{where} kind {kind!r} is not one of {sorted(KINDS)}"]
    if kind == "same-as":
        if e.get("of") not in names:
            errors.append(f"{where} of = {e.get('of')!r} is not a function")
        if e.get("refs"):
            errors.append(f"{where} same-as takes no refs")
        return errors
    path, _, head = e.get("method", "").partition("#")
    if not path or not head:
        errors.append(f'{where} needs method = "docs/methods/<module>.md#<heading>"')
    elif head not in headings(root / path):
        errors.append(f"{where} heading #{head} is missing in {path}: write a section for it")
    for r in e.get("refs", []):
        check_ref(key, r, works, errors)
    return errors


def check_entries(root: Path, works: dict, funcs: dict, names: set[str], errors: list[str]) -> None:
    """Check each entry of functions.toml and each work."""
    for key, e in funcs.items():
        errors.extend(check_entry(root, key, e, names, works))
    for k, w in works.items():
        if w.get("kind") not in WORK_KINDS or not w.get("authors") or not w.get("title") \
                or not w.get("year") or not w.get("checked"):
            errors.append(f"works.toml: [{k}] needs kind, authors, title, year and checked")


def check_spec_citations(root: Path, works: dict, funcs: dict, errors: list[str]) -> None:
    """Check that a spec citation with work: does not say more than the register."""
    rank = {"none": 0, "via": 1, "direct": 2}
    best: dict[str, int] = {}
    for e in funcs.values():
        for r in e.get("refs", []):
            best[r["work"]] = max(best.get(r["work"], 0), rank.get(r.get("read"), 0))
    for spec in sorted((root / "spec").glob("*.yaml")):
        cur = None
        for line in spec.read_text(encoding="utf-8").splitlines():
            m = re.match(r"\s+work:\s*(\S+)", line)
            if m:
                cur = m.group(1)
                if cur not in works:
                    errors.append(f"{spec.name}: work: {cur} is not in works.toml")
                    cur = None
                continue
            m = re.match(r"\s+read:\s*(\S+)", line)
            if m and cur is not None and rank.get(m.group(1), 0) > best.get(cur, 0):
                errors.append(f"{spec.name}: read: {m.group(1)} for {cur}"
                              f" says more than the register")
            if line.startswith("  - source"):
                cur = None


def author_text(w: dict) -> str:
    """Return the authors as one text."""
    return "; ".join(w["authors"])


def work_bib(k: str, w: dict) -> str:
    """Return the BibTeX entry of a work."""
    typ = {"paper": "article", "book": "book", "report": "techreport"}.get(w["kind"], "misc")
    lines = [f"@{typ}{{{k},", f"  author = {{{' and '.join(w['authors'])}}},",
             f"  title = {{{w['title']}}},", f"  year = {{{w['year']}}},"]
    for src, dst in (("container", "journal"), ("volume", "volume"), ("issue", "number"),
                     ("pages", "pages"), ("publisher", "publisher"), ("edition", "edition"),
                     ("doi", "doi"), ("url", "url")):
        if w.get(src):
            lines.append(f"  {dst} = {{{w[src]}}},")
    return "\n".join(lines) + "\n}\n"


def read_state(refs: list[dict]) -> str:
    """Return the read state of a work in plain words (the best state among its refs)."""
    states = {r["read"] for r in refs}
    if "direct" in states:
        return READ_WORDS["direct"]
    if "via" in states:
        return READ_WORDS["via"]
    return READ_WORDS["none"] + " (the formula is not checked against the text)"


def users(funcs: dict) -> dict[str, list[dict]]:
    """Return work -> list of {fn, ref}."""
    out: dict[str, list[dict]] = {}
    for fn, e in funcs.items():
        for r in e.get("refs", []):
            out.setdefault(r["work"], []).append({"fn": fn, **r})
    return out


def bib_page(works: dict, funcs: dict) -> str:
    """Return docs/pages/bibliography.md."""
    use = users(funcs)
    out = ["# Bibliography", "",
           "Generated by `python3 -I tools/bibliography.py --write`. Do not edit by hand.", "",
           "Each work lists the functions that use it and whether the authors of the code read it.",
           "A work that was not read is a pointer only: the function stays in",
           ("`docs/missing-citations.txt` until the text is read or the method is derived in"
            " full."), ""]
    for k in sorted(works):
        w = works[k]
        out += [f"## {k}", "", f"{author_text(w)} ({w['year']}). {w['title']}."
                + (f" {w['container']}" if w.get("container") else "")
                + (f" DOI: {w['doi']}." if w.get("doi") else ""),
                "", f"Data checked: {w['checked']}", ""]
        refs = use.get(k, [])
        state = read_state(refs) if refs else "not used by a function of this part"
        out.extend(("Read state: " + state, ""))
        if refs:
            out.extend(("Functions: " + ", ".join(f"`{r['fn']}` ({r['role']})" for r in refs), ""))
    return "\n".join(out)


def ref_lines(e: dict, works: dict) -> list[str]:
    """Return the body lines of the `# References` part of a function."""
    out = []
    if e["kind"] == "same-as":
        return [f"/// - Same method as [`{e['of'].split('::')[-1]}`]; see its references."]
    out.append(f"/// - Method: `{e['method']}`.")
    for r in e.get("refs", []):
        w = works[r["work"]]
        state = READ_WORDS[r["read"]] + (f" ({r['via']})" if r["read"] == "via" else "")
        loc = "" if r["locator"] == "missing" else f", {r['locator']}"
        out.append(f"/// - {author_text(w)} ({w['year']}), {w['title']}{loc}; {r['role']};"
                   f" {state}.")
    return out


def rewrite_doc(lines: list[str], i: int, e: dict, works: dict) -> None:
    """Rewrite the `# References` part of the doc block above line `i` (in place)."""
    ind = lines[i][: len(lines[i]) - len(lines[i].lstrip())]
    end = i
    while end > 0 and lines[end - 1].lstrip().startswith("#["):
        end -= 1
    start = end
    while start > 0 and lines[start - 1].lstrip().startswith("///"):
        start -= 1
    if start == end:
        return
    doc = lines[start:end]
    for n, d in enumerate(doc):
        if d.strip() == MARK:
            doc = doc[:n]
            break
    while doc and doc[-1].strip() == "///":
        doc.pop()
    body = [ind + x for x in ref_lines(e, works)]
    lines[start:end] = [*doc, ind + "///", ind + MARK, ind + "///", *body]


def write_rustdoc(works: dict, funcs: dict, fns: dict) -> dict[Path, str]:
    """Return each source file whose `# References` parts change, with its new text."""
    by_file: dict[Path, list[tuple[int, str]]] = {}
    for name, (path, i) in fns.items():
        if entry_of(funcs, name):
            by_file.setdefault(path, []).append((i, name))
    changed = {}
    for path, items in by_file.items():
        text = path.read_text(encoding="utf-8")
        lines = text.split("\n")
        for i, name in sorted(items, reverse=True):
            found = entry_of(funcs, name)
            if found:
                rewrite_doc(lines, i, found[1], works)
        if "\n".join(lines) != text:
            changed[path] = "\n".join(lines)
    return changed


def functions_page(root: Path, funcs: dict, works: dict) -> str | None:
    """Return docs/pages/functions.md with a Sources line for each function that has an entry."""
    p = root / "docs" / "pages" / "functions.md"
    if not p.is_file():
        return None
    out: list[str] = []
    sec: str | None = None
    for line in p.read_text(encoding="utf-8").split("\n"):
        if line.startswith("Sources: "):
            continue
        if line.startswith("#") and sec and sec in funcs:
            while out and out[-1] == "":
                out.pop()
            out += ["", sources_line(funcs[sec], works), ""]
        if line.startswith("#"):
            m = re.match(r"^### (\w+)\s*$", line)
            sec = m.group(1) if m else None
        out.append(line)
    if sec and sec in funcs:
        while out and out[-1] == "":
            out.pop()
        out += ["", sources_line(funcs[sec], works), ""]
    return "\n".join(out)


def sources_line(e: dict, works: dict) -> str:
    """Return the Sources line of a function."""
    if e["kind"] == "same-as":
        return f"Sources: the same method as {e['of']}."
    names = ", ".join(f"{author_text(works[r['work']])} ({works[r['work']]['year']})"
                      for r in e.get("refs", []))
    how = {"derived": "derived in this repository", "definition": "a definition"}.get(e["kind"])
    base = f"Sources: {how}" if how else f"Sources: {names or 'none'}"
    return base + f". Method: {e['method']}."


def counts(funcs: dict, names: set[str]) -> tuple[int, int]:
    """Return (complete, total)."""
    return sum(is_complete(funcs, n) for n in names), len(names)


def readme_line(funcs: dict, works: dict, names: set[str]) -> str:
    """Return the README line."""
    done, total = counts(funcs, names)
    return (f"<!-- bib --> Sources: {done} of {total} public functions have a complete source and"
            f" method; the others are listed in docs/missing-citations.txt."
            f" See [the bibliography]({README_BASE}docs/pages/bibliography.md)"
            f" ({len(works)} works).")


def readme_text(root: Path, line: str) -> str:
    """Return README.md with the bibliography line."""
    text = (root / "README.md").read_text(encoding="utf-8").split("\n")
    for n, x in enumerate(text):
        if x.startswith("<!-- bib -->"):
            del text[n:n + (2 if text[n + 1:n + 2] == [""] else 1)]
            break
    k = next((n for n, x in enumerate(text) if x.startswith("# ")), -1)
    text[k + 1:k + 1] = ["", line]
    if text[k + 3:k + 4] != [""]:
        text.insert(k + 3, "")
    return "\n".join(text)


def generated(root: Path, works: dict, funcs: dict, fns: dict) -> dict[Path, str]:
    """Return each generated file with its text."""
    names = set(fns)
    bib = "\n".join(work_bib(k, works[k]) for k in sorted(works))
    out = {root / "docs/bibliography/works.bib": bib,
           root / "docs/pages/bibliography.md": bib_page(works, funcs) + "\n",
           root / "README.md": readme_text(root, readme_line(funcs, works, names))}
    fp = functions_page(root, funcs, works)
    if fp is not None:
        out[root / "docs/pages/functions.md"] = fp
    out.update(write_rustdoc(works, funcs, fns))
    return out


def check_functions(funcs: dict, gaps: dict[str, str], names: set[str]) -> list[str]:
    """Check each public function against the gap list."""
    errors = []
    for n in sorted(names):
        complete = is_complete(funcs, n)
        has = entry_of(funcs, n) is not None
        if not has and n not in gaps:
            errors.append(f'{n}: no entry. Add ["{n}"] to docs/bibliography/functions.toml and a'
                          f' section to docs/methods/, or add "{n}<TAB>reason" to'
                          f" docs/missing-citations.txt")
        elif has and not complete and n not in gaps:
            errors.append(f"{n}: not complete (no locator with read direct or via, and no full"
                          f' derivation). Add "{n}<TAB>reason" to docs/missing-citations.txt')
        elif complete and n in gaps:
            errors.append(f"{n}: is complete; remove it from docs/missing-citations.txt")
    return errors


def check_gaps(gaps: dict[str, str], first: set[str], names: set[str]) -> list[str]:
    """Check the gap list against src/ and first-gaps.txt."""
    errors = []
    for g in sorted(gaps):
        if g not in names:
            errors.append(f"{g}: a gap name that is not a public function in src/")
        if g not in first:
            errors.append(f"{g}: a gap that is not in docs/bibliography/first-gaps.txt (the list"
                          f" only gets shorter; write the entry instead)")
    return errors


def run_check(root: Path) -> list[str]:
    """Return the errors of the check."""
    errors: list[str] = []
    works, funcs, gaps, first = load(root)
    fns = public_functions(root)
    names = set(fns)
    check_entries(root, works, funcs, names, errors)
    check_spec_citations(root, works, funcs, errors)
    errors += check_functions(funcs, gaps, names)
    errors += check_gaps(gaps, first, names)
    if errors:
        return errors  # the register is wrong: the generated files cannot be compared yet
    for path, text in generated(root, works, funcs, fns).items():
        if not path.is_file() or path.read_text(encoding="utf-8") != text:
            errors.append(f"{path.relative_to(root)}: differs from the generated text; run"
                          f" python3 -I tools/bibliography.py --write")
    return errors


def main(argv: list[str]) -> int:
    """Run the tool."""
    root = Path(__file__).resolve().parent.parent
    if "--root" in argv:
        root = Path(argv[argv.index("--root") + 1]).resolve()
    if "--write" in argv:
        works, funcs, _, _ = load(root)
        for path, text in generated(root, works, funcs, public_functions(root)).items():
            path.write_text(text, encoding="utf-8")
        print("bibliography: written")
        return 0
    if "--check" in argv:
        errors = run_check(root)
        for e in errors:
            print(f"bibliography: {e}")
        if errors:
            return 1
        print("bibliography: ok")
        return 0
    print("usage: bibliography.py --check | --write [--root DIR]")
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
