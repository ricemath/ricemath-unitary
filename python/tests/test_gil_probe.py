#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""Prove that the import of the package does not switch the global lock on."""

import subprocess
import sys
import sysconfig
from pathlib import Path

from gil_probe import same_or_free

FREE = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))


def test_import_keeps_the_lock_state() -> None:
    """Run the probe in a fresh process: the two values agree, and are False on a free build."""
    probe = Path(__file__).with_name("gil_probe.py")
    done = subprocess.run(
        [sys.executable, str(probe)], capture_output=True, text=True, check=True, timeout=30
    )
    before, after = (word == "True" for word in done.stdout.split())
    assert same_or_free(before, after, FREE)


def test_compare_rejects_a_wrong_pair() -> None:
    """A switch of the lock on, or a lock on a free build, fails the compare."""
    assert not same_or_free(False, True, False)
    assert not same_or_free(True, False, False)
    assert not same_or_free(True, True, True)
    assert not same_or_free(False, True, True)
    assert same_or_free(True, True, False)
    assert same_or_free(False, False, True)
