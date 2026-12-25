# Copyright 2026 Kevin J. Rice
"""Prove 4 threads give the bits of one thread, and the import keeps a disabled GIL disabled."""

import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

from test_replay import equal, fixture_rows
from test_threads import outcome

THREADS = 4


def test_four_threads_match_one_thread_bits() -> None:
    """Given the replay rows, when 4 threads run them, then each result has the serial bits."""
    rows = fixture_rows()
    serial = [outcome(line) for line in rows]
    with ThreadPoolExecutor(max_workers=THREADS) as pool:
        threaded = list(pool.map(outcome, rows))
    equal(threaded, serial)


def test_import_keeps_a_disabled_gil_disabled() -> None:
    """Given a GIL that is off before the import, when the package loads, then it stays off."""
    done = subprocess.run(
        [
            sys.executable,
            "-c",
            (
                "import sys; g = lambda: getattr(sys, '_is_gil_enabled', lambda: True)();"
                "b = g(); import pyrmathunitary;"
                "sys.exit(1 if b is False and g() is not False else 0)"
            ),
        ],
        check=False,
        capture_output=True,
        timeout=30,
    )
    equal(done.returncode, 0)
