# Copyright 2026 Kevin J. Rice
"""Compute gates, decompositions, fidelity, and a caller-owned error."""

import sys

import ricemath_unitary as unitary

x = unitary.rx(0.5)
y = unitary.ry(0.5)
gate = unitary.canonical_gate(0.1, 0.2, 0.3)
c = unitary.weyl_coordinates(gate)
kak = unitary.kak_decompose(gate)
u = tuple(entry for row in x for entry in row)
v = tuple(entry for row in y for entry in row)
fidelity = unitary.process_fidelity(2, u, v)
c32 = unitary.weyl_coordinates_f32(unitary.canonical_gate_f32(0.1, 0.2, 0.3))
sys.stdout.write("rx: %.17g %.17g %.17g %.17g\n" % (x[0][0].real, x[0][0].imag, x[0][1].real, x[0][1].imag))
sys.stdout.write("weyl: %.17g %.17g %.17g\n" % c)
sys.stdout.write("kak: %.17g %.17g %.17g %.17g\n" % (kak.phase, *kak.c))
sys.stdout.write("process fidelity: %.17g\n" % fidelity)
sys.stdout.write("weyl f32: %.9g %.9g %.9g\n" % c32)
try:
    unitary.process_fidelity(17, u, v)
except unitary.InvalidInputError as error:
    sys.stdout.write(
        "error: %d %d %d %s %s %s\n"
        % (error.code, error.status, error.code >> 8, error.status_name, error.name, error.reason)
    )
