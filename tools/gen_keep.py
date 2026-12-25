# Copyright 2026 Kevin J. Rice
"""Write python/pyo3/src/keep.rs from the C header, or check that it lists every exported function.

The pyo3 module keeps one pointer to each C function of capi/, so the linker leaves the exports in
the module file. Usage: gen_keep.py (write the file), gen_keep.py --check (compare, write nothing),
gen_keep.py --self-test.
"""

import pathlib
import re
import sys

HEADER = pathlib.Path("capi/include/ricemath_unitary.h")
KEEP = pathlib.Path("python/pyo3/src/keep.rs")
FUNCTION = re.compile(r"^[A-Za-z_][\w \*]*?\b(rm_unitary_\w+)\(", re.MULTILINE)
LISTED = re.compile(r"ricemath_unitary_capi::(rm_unitary_\w+) as \*mut \(\)")


def header_names(text: str) -> list[str]:
    """Return the sorted names of the C functions declared in the header text."""
    return sorted(set(FUNCTION.findall(text)))


def listed_names(text: str) -> list[str]:
    """Return the sorted function names that the keep.rs text points to."""
    return sorted(LISTED.findall(text))


def render(names: list[str]) -> str:
    """Return the text of keep.rs for these function names."""
    lines = [
        "//! Pointers to every exported C function, written by `tools/gen_keep.py`; do not edit.",
        "//!",
        "//! The static below makes the linker keep the C exports of `capi/` in the module file,",
        "//! so the ctypes layer finds them there when no separate C library is installed.",
        "",
        "use core::sync::atomic::AtomicPtr;",
        "",
        "/// One pointer for each exported C function.",
        "#[used]",
        f"pub(crate) static KEEP: [AtomicPtr<()>; {len(names)}] = [",
    ]
    for n in names:
        one = f"    AtomicPtr::new(ricemath_unitary_capi::{n} as *mut ()),"
        if len(one) <= 100:
            lines.append(one)
        else:
            lines.append("    AtomicPtr::new(")
            lines.append(f"        ricemath_unitary_capi::{n} as *mut (),")
            lines.append("    ),")
    lines.append("];")
    return "\n".join(lines) + "\n"


def check_text(header: str, keep: str) -> list[str]:
    """Return one error for each function that the header has and keep.rs lacks, or the reverse."""
    want, have = set(header_names(header)), set(listed_names(keep))
    errors = [f"{n} is exported but missing in {KEEP}" for n in sorted(want - have)]
    errors += [f"{n} is in {KEEP} but not in the header" for n in sorted(have - want)]
    return errors


def self_test() -> int:
    """Check that a missing and an extra function are both rejected."""
    header = "int32_t rm_unitary_a(int x);\nconst char *rm_unitary_b(void);\n"
    good = render(header_names(header))
    failures = []
    if check_text(header, good):
        failures.append("good file rejected")
    if not check_text(header, good.replace("rm_unitary_b as", "rm_unitary_c as")):
        failures.append("wrong name accepted")
    if not check_text(header + "int32_t rm_unitary_d(void);\n", good):
        failures.append("missing function accepted")
    for failure in failures:
        print(f"gen_keep self-test: {failure}", file=sys.stderr)
    return 1 if failures else 0


def main() -> int:
    """Write keep.rs, or check it with --check."""
    if "--self-test" in sys.argv[1:]:
        return self_test()
    header = HEADER.read_text(encoding="utf-8")
    if "--check" in sys.argv[1:]:
        errors = check_text(header, KEEP.read_text(encoding="utf-8"))
        for error in errors:
            print(f"gate: ERROR: {error}; run tools/gen_keep.py", file=sys.stderr)
        return 1 if errors else 0
    KEEP.write_text(render(header_names(header)), encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main())
