# Copyright 2026 Kevin J. Rice
"""Print the state of the GIL before and after the import of the package, in a fresh process."""

import importlib
import sys


def gil_enabled() -> bool:
    """Return True when the interpreter runs with a global lock."""
    check = getattr(sys, "_is_gil_enabled", None)
    return True if check is None else bool(check())


def same_or_free(pair: tuple[bool, bool], *, free_threaded: bool) -> bool:
    """Return True when the import did not switch the lock on, and a free build has no lock."""
    before, after = pair
    if free_threaded:
        return not before and not after
    return before == after


def main() -> None:
    """Print `before after` as two words, each `True` or `False`."""
    before = gil_enabled()
    importlib.import_module("pyrmathunitary")

    print(before, gil_enabled())


if __name__ == "__main__":
    main()
