#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""Compute gates, decompositions, fidelity, and a caller-owned error."""

import sys

import pyrmathunitary as unitary

x = unitary.rx(0.5)
y = unitary.ry(0.5)
gate = unitary.canonical_gate(0.1, 0.2, 0.3)
c = unitary.weyl_coordinates(gate)
kak = unitary.kak_decompose(gate)
u = x[0] + x[1]
v = y[0] + y[1]
fidelity = unitary.process_fidelity(2, u, v)
c32 = unitary.weyl_coordinates_f32(unitary.canonical_gate_f32(0.1, 0.2, 0.3))
sys.stdout.write(
    f"rx: {x[0][0].real:.17g} {x[0][0].imag:.17g} {x[0][1].real:.17g} {x[0][1].imag:.17g}\n",
)
sys.stdout.write(f"weyl: {c[0]:.17g} {c[1]:.17g} {c[2]:.17g}\n")
sys.stdout.write(
    f"kak: {kak.phase:.17g} {kak.c[0]:.17g} {kak.c[1]:.17g} {kak.c[2]:.17g}\n"
)
sys.stdout.write(f"process fidelity: {fidelity:.17g}\n")
sys.stdout.write(f"weyl f32: {c32[0]:.9g} {c32[1]:.9g} {c32[2]:.9g}\n")
try:
    unitary.process_fidelity(17, u, v)
except unitary.InvalidInputError as error:
    sys.stdout.write(
        f"error: {error.code} {error.status} {error.code >> 8} "
        f"{error.status_name} {error.name} {error.reason}\n",
    )
