#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""Prove serial and concurrent calls preserve result bits and per-call errors."""

import struct
from concurrent.futures import ThreadPoolExecutor
from time import monotonic

import pyrmathunitary as unitary
from pyrmathunitary import _native as native
from test_replay import FUNCTIONS, arguments_for, equal, fixture_rows, flatten

MAX_SECONDS = 20


def outcome(line: str) -> tuple:
    """Decode a replay row and capture either exact result bits or error identity."""
    _, precision, name, _, arguments, *_ = line.split("\t")
    wide, narrow, layout = FUNCTIONS[name]
    function = narrow if precision == "f32" else wide
    values = (
        []
        if arguments == "-"
        else [
            struct.unpack("<d", bytes.fromhex(x)[::-1])[0] for x in arguments.split(",")
        ]
    )
    args = arguments_for(layout, values)
    try:
        result = function(*args)
    except unitary.UnitaryError as error:
        return (type(error), error.code, error.name)
    return (type(result), tuple(struct.pack("<d", v) for v in flatten(result)))


def test_concurrent_calls_match_serial_bits() -> None:
    """Given 8 threads and four passes, when called, then all bits and errors match."""
    start = monotonic()
    rows = fixture_rows()
    expected = [outcome(line) for line in rows]
    # docs/c-api.md permits concurrent calls on any threads: the C library has no
    # stored state. Each call owns its detail struct; ctypes releases the Python
    # lock during the C call, so the executor exercises concurrent native calls.
    with ThreadPoolExecutor(max_workers=8) as pool:
        actual = list(pool.map(outcome, rows * 4))
    equal(actual, expected * 4)
    equal(monotonic() - start < MAX_SECONDS, expected=True)


def null_detail_failure() -> int:
    """Return only the encoded status from a worker call with no detail struct."""
    return native.LIB.rm_unitary_rx(0.5, None, None)


def test_status_survives_another_threads_error() -> None:
    """Given a worker error, when main fails differently, then its code still decodes."""
    with ThreadPoolExecutor(max_workers=1) as pool:
        code = pool.submit(null_detail_failure).result(timeout=5)
    try:
        unitary.rx(float("nan"))
    except unitary.InvalidInputError as error:
        equal(error.position, 0)
        equal(error.name, "theta")
        equal(error.code != code, expected=True)
    else:
        message = "Main-thread call must fail for the nonfinite angle"
        raise AssertionError(message)
    equal(native.LIB.rm_unitary_error_kind(code), 3)
    equal(code >> 8, 2)
