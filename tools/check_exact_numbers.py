# Exact numbers use integer fractions; cited marks measured values, exact-ok marks limits or tables.
"""Check Rust decimal literals without rounding them to binary floats."""

import sys


def check_text(path: str, text: str) -> list[str]:
    """Return exact-number diagnostics for Rust source text."""
    return []


def self_test() -> None:
    """Check rejection of rounded decimal text before implementing the scanner."""
    expected = "case.rs:1: literal 0.3333333333333333 is not exact; use a fraction or mark"
    if check_text("case.rs", "0.3333333333333333") != [expected]:
        raise SystemExit("self-test failed: rounded fraction accepted")
    print("check_exact_numbers self-test: ok")


if __name__ == "__main__":
    if sys.argv[1:] == ["--self-test"]:
        self_test()
