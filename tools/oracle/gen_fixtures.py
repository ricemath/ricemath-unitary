"""Write the fixtures of ricemath-unitary and their MANIFEST.

Run from the repository root with the oracle Python (mpmath, numpy, scipy):

    nice -n 10 <python> -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD

Writes tests/fixtures/values.tsv (f64), tests/fixtures/values_f32.tsv (f32) and
tests/fixtures/MANIFEST. Both files hold the same inputs (every argument is an f32 value).
Stops (exit 1) when routes O and S differ, when the float mirror of a stated method gives an
error where the oracle has a value (or the other way), when an error row of the mirror has
another kind or name, or when the mirror is farther than 1e-2 from the oracle (a branch of a
method differs: the case sits on a discontinuity and must change).
"""

import argparse
import hashlib
import importlib.util
import math
import pathlib
import platform
import sys
import types
from dataclasses import dataclass

import mpmath as mp
import numpy as np
import scipy

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parent.parent
FIX = ROOT / "tests" / "fixtures"
VERSION = "1.0"
SOURCES = ["tools/oracle/formulas.py", "tools/oracle/mirror.py", "tools/oracle/gen_fixtures.py"]
COLUMNS = ["function", "variant", "case", "ints", "args", "error", "o", "scale", "k", "x"]
S_TOL = mp.mpf(10) ** -35
X_TOL = 1e-6
K_FACTOR = 8
K_FLOOR = 32
BRANCH = 1e-2
REL = {"average_gate_infidelity"}
# Route S tolerances other than S_TOL: the block norms of kron_factor agree only up to the
# non-local part of the polar factor of an f32 input; the expanded form of the Frobenius distance
# is the square root of a difference that cancels for u = v (half the 60 digits).
LOOSE_S = {"kron_factor": mp.mpf(10) ** -6, "frobenius_distance": mp.mpf(10) ** -25}
TYPES = {"f64": np.float64, "f32": np.float32}


def _load(name: str) -> types.ModuleType:
    spec = importlib.util.spec_from_file_location(name, HERE / f"{name}.py")
    if spec is None or spec.loader is None:
        msg = f"cannot load {name}.py"
        raise SystemExit(msg)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


F = _load("formulas")
M = _load("mirror")
RNG = np.random.default_rng(20261201)


@dataclass
class Case:
    """One input row."""

    fn: str
    case: str
    args: list
    ints: tuple = ()
    variant: str = "-"
    error: str = "-"


CASES: list[Case] = []


def r32(v: float) -> float:
    """Return the nearest f32 value."""
    return float(np.float32(v))


def add(fn: str, case: str, args: list, ints: tuple = (), error: str = "-") -> None:
    """Add a row; every argument is rounded to f32 (NaN and infinity stay)."""
    CASES.append(Case(fn, case, [r32(float(a)) for a in args], ints, "-", error))


def mflat(m: object) -> list:
    """Re, im pairs of a numpy or mpmath matrix."""
    rows = m.tolist() if isinstance(m, np.ndarray) else m
    return [float(w) for row in rows for z in row for w in (complex(z).real, complex(z).imag)]


def haar(n: int) -> np.ndarray:
    """Return a Haar random unitary (numpy QR of complex normal samples, phases fixed)."""
    z = (RNG.standard_normal((n, n)) + 1j * RNG.standard_normal((n, n))) / math.sqrt(2)
    q, r = np.linalg.qr(z)
    return q * (np.diag(r) / abs(np.diag(r)))


def su2() -> np.ndarray:
    """Return a random SU(2) operator."""
    u = haar(2)
    return u / np.sqrt(np.linalg.det(u))


def npc(m: list) -> np.ndarray:
    """Return a numpy matrix of an mpmath matrix."""
    return np.array([[complex(z) for z in row] for row in m])


def can(a: float, b: float, c: float) -> np.ndarray:
    """Can(a, b, c) in float64 (the closed form at 60 digits, rounded)."""
    return npc(F.g_can(mp.mpf(a), mp.mpf(b), mp.mpf(c)))


def gate2(name: str) -> np.ndarray:
    """Named one-qubit gates."""
    h = 1 / math.sqrt(2)
    return np.array(
        {
            "I": [[1, 0], [0, 1]],
            "X": [[0, 1], [1, 0]],
            "Y": [[0, -1j], [1j, 0]],
            "Z": [[1, 0], [0, -1]],
            "H": [[h, h], [h, -h]],
            "S": [[1, 0], [0, 1j]],
            "T": [[1, 0], [0, (1 + 1j) * h]],
            "SX": [[(1 + 1j) / 2, (1 - 1j) / 2], [(1 - 1j) / 2, (1 + 1j) / 2]],
        }[name],
        dtype=complex,
    )


def gate4(name: str) -> np.ndarray:
    """Named two-qubit gates."""
    i4 = np.eye(4, dtype=complex)
    if name == "I":
        return i4
    if name == "CNOT":
        return i4[[0, 1, 3, 2]]
    if name == "CZ":
        return np.diag([1, 1, 1, -1]).astype(complex)
    if name == "SWAP":
        return i4[[0, 2, 1, 3]]
    if name == "ISWAP":
        m = i4[[0, 2, 1, 3]].copy()
        m[1, 2] = m[2, 1] = 1j
        return m
    q = math.pi / 4
    return {"SQSWAP": can(q / 2, q / 2, q / 2), "B": can(q, q / 2, 0.0), "DCNOT": can(q, q, 0.0)}[
        name
    ]


def with_nan(args: list, i: int) -> list:
    """Return the args with a NaN at i."""
    a = list(args)
    a[i] = float("nan")
    return a


def scaled(m: np.ndarray, s: float) -> list:
    """Return the flat args of s m (outside the unitarity rule for s far from 1)."""
    return mflat(m * s)


# ---- inputs -----------------------------------------------------------------------------------


def gate_cases() -> None:
    """rx, ry, rz, u3, canonical_gate, kron."""
    pi = math.pi
    for fn in ("rx", "ry", "rz"):
        for c, t in (
            ("zero", 0.0),
            ("pi", pi),
            ("generic", 0.5),
            ("generic", -1.25),
            ("generic", 3.0),
            ("large", 100.0),
            ("large", -7.5e3),
            ("small", 1e-6),
        ):
            add(fn, c, [t])
        add(fn, "error", [float("nan")], error="InvalidInput:theta")
        add(fn, "error", [float("inf")], error="InvalidInput:theta")
    for c, a in (
        ("hadamard", (pi / 2, 0.0, pi)),
        ("generic", (0.4, -1.1, 2.3)),
        ("generic", (2.9, 0.7, 0.2)),
        ("zero", (0.0, 0.0, 0.0)),
        ("large", (40.0, -300.0, 125.5)),
        ("generic", (-0.6, 3.1, -3.1)),
    ):
        add("u3", c, list(a))
    for i, name in enumerate(("theta", "phi", "lambda")):
        add("u3", "error", with_nan([0.1, 0.2, 0.3], i), error=f"InvalidInput:{name}")
    q = pi / 4
    for c, a in (
        ("swap", (q, q, q)),
        ("cnot", (q, 0.0, 0.0)),
        ("generic", (0.3, -0.2, 1.7)),
        ("generic", (0.5, 0.25, -0.125)),
        ("large", (12.0, -30.0, 7.0)),
        ("zero", (0.0, 0.0, 0.0)),
    ):
        add("canonical_gate", c, list(a))
    for i, name in enumerate(("a", "b", "c")):
        add("canonical_gate", "error", with_nan([0.1, 0.2, 0.3], i), error=f"InvalidInput:{name}")
    for _ in range(4):
        add("kron", "generic", mflat(haar(2)) + mflat(haar(2)))
    add("kron", "named", mflat(gate2("H")) + mflat(gate2("T")))
    add("kron", "error", with_nan(mflat(gate2("X")), 3) + mflat(gate2("I")), error="InvalidInput:a")
    add("kron", "error", mflat(gate2("X")) + with_nan(mflat(gate2("I")), 0), error="InvalidInput:b")


def special_cases() -> None:
    """special_unitary, magic_basis, from_magic_basis."""
    for _ in range(5):
        add("special_unitary", "generic", mflat(haar(4)))
    for name in ("I", "CNOT", "SWAP", "ISWAP", "SQSWAP"):
        add("special_unitary", "named", mflat(gate4(name)))
    add("special_unitary", "phase", mflat(haar(4) * np.exp(1j * 2.1)))
    add("special_unitary", "error", with_nan(mflat(gate4("I")), 5), error="InvalidInput:u")
    add("special_unitary", "error", scaled(gate4("CZ"), 1.01), error="InvalidInput:u")
    for fn in ("magic_basis", "from_magic_basis"):
        for _ in range(2):
            add(fn, "generic", mflat(haar(4)))
        add(fn, "general", list(RNG.standard_normal(32)))
        add(fn, "named", mflat(gate4("CNOT")))
        add(
            fn,
            "error",
            with_nan(mflat(gate4("I")), 7),
            error="InvalidInput:" + ("u" if fn == "magic_basis" else "y"),
        )


def orth4() -> np.ndarray:
    """Return a random real orthogonal 4 x 4 matrix."""
    q, r = np.linalg.qr(RNG.standard_normal((4, 4)))
    return q * np.sign(np.diag(r))


def sym_args(phases: list, o: np.ndarray | None = None) -> list:
    """Return the args of O diag(e^(i phases)) O^T, the lower triangle rounded and mirrored."""
    o = orth4() if o is None else o
    m = o @ np.diag(np.exp(1j * np.array(phases))) @ o.T
    low = np.tril(m)
    m = low + np.tril(m, -1).T
    return mflat(m)


def symunitary_cases() -> None:
    """symmetric_unitary_eigen."""
    fn = "symmetric_unitary_eigen"
    for _ in range(4):
        add(fn, "generic", sym_args(list(RNG.uniform(-3.0, 3.0, 4))))
    add(fn, "degenerate", sym_args([math.pi / 2, math.pi / 2, -math.pi / 2, -math.pi / 2]))
    add(fn, "degenerate", sym_args([0.7, 0.7, 0.7, -2.1]))
    add(fn, "degenerate", sym_args([0.4] * 4))
    add(fn, "near", sym_args([1.0, 1.0 + 1e-5, -0.5, -1.5]))
    add(fn, "near", sym_args([0.3, 0.3 + 1e-3, 0.3 - 1e-3, -0.9]))
    add(fn, "diagonal", sym_args([0.0, 0.5, -0.25, 1.0], np.eye(4)))
    for _ in range(2):
        u = haar(4)
        u = u / np.linalg.det(u) ** 0.25
        q = np.array(F.P_MAGIC, dtype=complex) / math.sqrt(2)
        y = q.conj().T @ u @ q
        m = y.T @ y
        add(fn, "weyl", mflat(np.tril(m) + np.tril(m, -1).T))
    bad = sym_args([0.1, 0.2, 0.3, -0.6])
    bad[2] += 0.01
    add(fn, "error", bad, error="InvalidInput:m")
    add(fn, "error", with_nan(sym_args([0.1, 0.2, 0.3, -0.6]), 0), error="InvalidInput:m")
    add(fn, "error", scaled(np.eye(4), 1.01), error="InvalidInput:m")


def phases_of(a: float, b: float, c: float, perm: tuple = (0, 1, 2, 3)) -> list:
    """2 t_k of Can(a, b, c), in the order perm, each into (-pi, pi]."""
    t = [a - b + c, a + b - c, -a - b - c, -a + b + c]
    out = []
    for k in perm:
        x = 2 * t[k]
        x = (x + math.pi) % (2 * math.pi) - math.pi
        out.append(math.pi if x == -math.pi else x)
    return out


def chamber_cases() -> None:
    """weyl_chamber."""
    fn = "weyl_chamber"
    q = math.pi / 4
    add(fn, "identity", [0.0, 0.0, 0.0, 0.0])
    add(fn, "cnot", [-math.pi / 2, -math.pi / 2, math.pi / 2, math.pi / 2])
    add(fn, "swap", phases_of(q, q, q))
    add(fn, "generic", phases_of(0.5, 0.25, -0.125))
    add(fn, "generic", phases_of(0.6, 0.2, 0.1, (2, 0, 3, 1)))
    add(fn, "outside", phases_of(1.1, -0.4, 0.3))
    add(fn, "outside", phases_of(-0.2, 0.7, -0.65, (3, 2, 1, 0)))
    add(fn, "outside", phases_of(2.0, 1.3, -0.9, (1, 3, 0, 2)))
    add(fn, "face", phases_of(q, 0.3, -0.2))
    add(fn, "face", phases_of(q - 1e-3, 0.3, -0.2))
    add(fn, "error", [float("nan"), 0.0, 0.0, 0.0], error="InvalidInput:phases")
    add(fn, "error", [0.5, 0.0, 0.0, 0.0], error="InvalidInput:phases")


def overlap_cases() -> None:
    """unitarity_defect, trace_overlap."""
    for d in (1, 2, 3, 4, 8):
        add("unitarity_defect", "unitary", mflat(haar(d)), (d,))
    add("unitarity_defect", "scaled", scaled(haar(3), 1.5), (3,))
    add("unitarity_defect", "general", list(RNG.standard_normal(8)), (2,))
    add("unitarity_defect", "error", mflat(haar(2)), (0,), error="InvalidInput:d")
    add("unitarity_defect", "error", mflat(haar(2)), (17,), error="InvalidInput:d")
    add("unitarity_defect", "error", mflat(haar(2)), (3,), error="InvalidInput:u")
    add("unitarity_defect", "error", with_nan(mflat(haar(2)), 1), (2,), error="InvalidInput:u")
    slice_pairs("trace_overlap")


def near(u: np.ndarray, eps: float) -> np.ndarray:
    """U exp(i eps H) for a random Hermitian H of norm about 1."""
    d = u.shape[0]
    h = RNG.standard_normal((d, d)) + 1j * RNG.standard_normal((d, d))
    h = (h + h.conj().T) / 4
    w, v = np.linalg.eigh(h)
    return u @ (v @ np.diag(np.exp(1j * eps * w)) @ v.conj().T)


def slice_pairs(fn: str) -> None:
    """Return the (u, v) pairs of the slice functions."""
    for d in (2, 4, 8):
        add(fn, "generic", mflat(haar(d)) + mflat(haar(d)), (d,))
    for d in (2, 4):
        u = haar(d)
        add(fn, "equal", mflat(u) + mflat(u), (d,))
        add(fn, "phase", mflat(u) + mflat(u * np.exp(0.7j)), (d,))
        add(fn, "near", mflat(u) + mflat(near(u, 1e-5)), (d,))
        add(fn, "near", mflat(u) + mflat(near(u, 3e-3) * np.exp(-1.3j)), (d,))
    add(fn, "orthogonal", mflat(gate2("X")) + mflat(gate2("Z")), (2,))
    add(fn, "dim1", [r32(math.cos(0.3)), r32(math.sin(0.3)), 1.0, 0.0], (1,))
    u2 = mflat(haar(2))
    add(fn, "error", u2 + u2, (0,), error="InvalidInput:d")
    add(fn, "error", with_nan(u2, 2) + u2, (2,), error="InvalidInput:u")
    add(fn, "error", u2 + scaled(gate2("H"), 1.01), (2,), error="InvalidInput:v")
    add(fn, "error", u2 + u2[:6], (2,), error="InvalidInput:v")


def euler_cases() -> None:
    """zyz_angles, u3_angles, zxz_angles."""
    for fn in ("zyz_angles", "u3_angles", "zxz_angles"):
        for name in ("I", "X", "Y", "Z", "H", "S", "T", "SX"):
            add(fn, "named", mflat(gate2(name)))
        for _ in range(6):
            add(fn, "generic", mflat(haar(2)))
        for t in (1e-3, 1e-5, 1e-7):
            m = npc(F.g_u3(mp.mpf(t), mp.mpf(0.3), mp.mpf(-1.2))) * np.exp(0.4j)
            add(fn, "small", mflat(m))
        for t in (math.pi - 1e-4, math.pi - 1e-6):
            m = npc(F.g_u3(mp.mpf(t), mp.mpf(-0.8), mp.mpf(0.5))) * np.exp(-1.1j)
            add(fn, "nearpi", mflat(m))
        add(fn, "diagonal", mflat(npc(F.g_rz(mp.mpf(0.9))) * np.exp(0.2j)))
        add(fn, "error", with_nan(mflat(gate2("H")), 0), error="InvalidInput:u")
        add(fn, "error", scaled(gate2("H"), 1.01), error="InvalidInput:u")


def local(a: np.ndarray, b: np.ndarray, phase: float = 0.0) -> np.ndarray:
    """e^(i phase) kron(a, b)."""
    return np.exp(1j * phase) * np.kron(a, b)


def two_qubit_inputs() -> list:
    """(case, args) of the two-qubit class functions."""
    q = math.pi / 4
    names = ("I", "CNOT", "CZ", "SWAP", "ISWAP", "SQSWAP", "B", "DCNOT")
    rows = [("named", mflat(gate4(name))) for name in names]
    rows.extend(("generic", mflat(haar(4))) for _ in range(5))
    for c in (
        (0.5, 0.25, -0.125),
        (0.7, 0.1, 0.05),
        (0.3, 0.3 - 1e-5, 0.1),
        (q - 1e-3, 0.3, -0.2),
        (0.6, 0.2, -0.2),
    ):
        m = local(haar(2), haar(2), 0.3) @ can(*c) @ local(haar(2), haar(2))
        rows.append(("canonical", mflat(m)))
    rows.append(("local", mflat(local(haar(2), haar(2), 1.0))))
    return rows


def class_cases() -> None:
    """weyl_coordinates, kak_decompose, makhlin_invariants, makhlin_from_weyl, kron_factor."""
    for fn in ("weyl_coordinates", "kak_decompose", "makhlin_invariants"):
        for case, args in two_qubit_inputs():
            add(fn, case, args)
        add(fn, "error", with_nan(mflat(gate4("CNOT")), 9), error="InvalidInput:u")
        add(fn, "error", scaled(gate4("SWAP"), 0.99), error="InvalidInput:u")
    q = math.pi / 4
    for c in (
        (0.0, 0.0, 0.0),
        (q, 0.0, 0.0),
        (q, q, q),
        (0.5, 0.25, -0.125),
        (1.3, -0.7, 2.2),
        (q / 2, q / 2, q / 2),
    ):
        add("makhlin_from_weyl", "generic", list(c))
    for i in range(3):
        add("makhlin_from_weyl", "error", with_nan([0.1, 0.2, 0.3], i), error="InvalidInput:c")
    fn = "kron_factor"
    for _ in range(4):
        add(fn, "generic", mflat(local(haar(2), haar(2), RNG.uniform(-2.0, 2.0))))
    for a, b in (("I", "I"), ("X", "Z"), ("H", "H"), ("S", "T"), ("SX", "Y")):
        add(fn, "named", mflat(local(gate2(a), gate2(b))))
    add(fn, "error", mflat(gate4("CNOT")), error="NoValue")
    add(fn, "error", mflat(haar(4)), error="NoValue")
    add(fn, "error", with_nan(mflat(gate4("I")), 4), error="InvalidInput:u")
    add(fn, "error", scaled(gate4("I"), 1.01), error="InvalidInput:u")


# ---- routes -----------------------------------------------------------------------------------


def _o_gate(c: Case, _eps: float, route: str) -> list:
    a = [mp.mpf(v) for v in c.args]
    return F.o_gate(c.fn, a) if route == "O" else F.s_gate(c.fn, a)


def _o_special(c: Case, _eps: float, route: str) -> list:
    x, g = F.special(F.check_unitary("u", [mp.mpf(v) for v in c.args], 4), route)
    return [*F.flat(x), g]


def _o_magic(c: Case, _eps: float, route: str) -> list:
    fn, a = c.fn, [mp.mpf(v) for v in c.args]
    F.check_finite("u" if fn == "magic_basis" else "y", a)
    m = F.to_mat(a, 4)
    if route == "S":
        p = mp.matrix(F.P_MAGIC)
        mm = mp.matrix(m)
        r = (p.H * mm * p) / 2 if fn == "magic_basis" else (p * mm * p.H) / 2
        return F.flat([[r[i, j] for j in range(4)] for i in range(4)])
    return F.flat(F.to_magic(m) if fn == "magic_basis" else F.from_magic(m))


def _o_sym(c: Case, _eps: float, route: str) -> list:
    m = F.check_unitary("m", [mp.mpf(v) for v in c.args], 4)
    if any(
        max(abs(mp.re(m[i][j] - m[j][i])), abs(mp.im(m[i][j] - m[j][i]))) > F.UNITARY_TOL
        for i in range(4)
        for j in range(i)
    ):
        msg = "InvalidInput"
        raise F.OracleError(msg, "m")
    return F.sym_phases(m, route)


def _o_chamber(c: Case, eps: float, route: str) -> list:
    a = [mp.mpf(v) for v in c.args]
    cc = F.chamber(a, eps)
    if route == "S":
        t = [v / 2 for v in a]
        raw = [(t[0] + t[1]) / 2, (t[1] + t[3]) / 2, (t[0] + t[3]) / 2]
        gap = max(
            abs(p - q)
            for p, q in zip(F.makhlin_s(F.g_can_s(*raw)), F.makhlin_s(F.g_can_s(*cc)), strict=True)
        )
        ok = cc[0] <= F.PI / 4 + F.SNAP_ULPS * eps and cc[0] >= cc[1] >= abs(cc[2])
        if gap > mp.mpf(10) ** -40 or not ok:
            msg = f"route S: chamber check fails for {c}"
            raise SystemExit(msg)
    return cc


def _o_weyl(c: Case, eps: float, route: str) -> list:
    u = F.check_unitary("u", [mp.mpf(v) for v in c.args], 4)
    cc = F.weyl_of(u, eps, route)
    if route == "S" and F.weyl_check(u, cc) > mp.mpf(10) ** -40:
        msg = f"route S: invariants differ for {c}"
        raise SystemExit(msg)
    return cc


def _o_makhlin(c: Case, _eps: float, route: str) -> list:
    u = F.check_unitary("u", [mp.mpf(v) for v in c.args], 4)
    return F.makhlin_of(u) if route == "O" else F.makhlin_s(u)


def _o_makhlin_weyl(c: Case, _eps: float, route: str) -> list:
    a = [mp.mpf(v) for v in c.args]
    F.check_finite("c", a)
    return F.makhlin_weyl(a) if route == "O" else F.makhlin_s(F.g_can_s(*a))


def _o_euler(c: Case, _eps: float, route: str) -> list:
    a = [mp.mpf(v) for v in c.args]
    ang = F.euler(c.fn, a, route)
    if route == "S":
        u = F.to_mat(a, 2)
        back = F.euler_rebuild(c.fn, ang)
        gap = max(abs(back[i][j] - u[i][j]) for i in range(2) for j in range(2))
        if gap > mp.mpf(10) ** -6:
            msg = f"route S: the angles do not rebuild u for {c}: {gap}"
            raise SystemExit(msg)
    return ang


def _o_kron(c: Case, _eps: float, route: str) -> list:
    a = [mp.mpf(v) for v in c.args]
    F.check_unitary("u", a, 4)
    return F.kron_mags(F.to_mat(a, 4), route)


_ORACLES = {
    **dict.fromkeys(("rx", "ry", "rz", "u3", "canonical_gate", "kron"), _o_gate),
    "special_unitary": _o_special,
    **dict.fromkeys(("magic_basis", "from_magic_basis"), _o_magic),
    "symmetric_unitary_eigen": _o_sym,
    "weyl_chamber": _o_chamber,
    **dict.fromkeys(("weyl_coordinates", "kak_decompose"), _o_weyl),
    "makhlin_invariants": _o_makhlin,
    "makhlin_from_weyl": _o_makhlin_weyl,
    **dict.fromkeys(("zyz_angles", "u3_angles", "zxz_angles"), _o_euler),
    "kron_factor": _o_kron,
}


def oracle(c: Case, eps: float, route: str) -> list:
    """Route O or S of a row (OracleError for an error)."""
    if c.fn in _ORACLES:
        return _ORACLES[c.fn](c, eps, route)
    return F.o_slice(c.fn, c.ints[0], [mp.mpf(v) for v in c.args], route)


@dataclass
class Row:
    """A computed row for one type."""

    c: Case
    o: list
    err: float
    x: list | None
    error: str


def outcome(f: object) -> tuple:
    """(value, error text) of a call."""
    try:
        return f(), "-"
    except (F.OracleError, M.MirrorError) as e:
        return None, (e.kind if e.kind == "NoValue" else f"InvalidInput:{e.name}")


def scale_of(c: Case, o: list, eps: float) -> float:
    """Return the scale of a value row."""
    top = max(abs(float(v)) for v in o)
    if c.fn in REL:
        return max(top, eps)
    return max(1.0, top, *(abs(v) for v in c.args))


GAPS: dict = {}


def run_case(c: Case, ty: str) -> Row:
    """Oracle, route S, mirror and route X of one row in one type."""
    eps = float(np.finfo(TYPES[ty]).eps)
    o, err_o = outcome(lambda: oracle(c, eps, "O"))
    if err_o != c.error:
        msg = f"{ty} {c}: oracle gives {err_o}, the row says {c.error}"
        raise SystemExit(msg)
    y, err_m = outcome(lambda: M.run(c.fn, list(c.ints), c.args, TYPES[ty]))
    if err_m != err_o:
        msg = f"{ty} {c}: mirror gives {err_m}, oracle {err_o}"
        raise SystemExit(msg)
    if err_o != "-":
        return Row(c, [], 0.0, None, err_o)
    s = oracle(c, eps, "S")
    tol = LOOSE_S.get(c.fn, S_TOL) * max(1, *(abs(v) for v in o))
    gap = max(abs(p - q) for p, q in zip(o, s, strict=True)) if len(s) == len(o) else math.inf
    if gap > tol:
        msg = f"{ty} {c}: routes O and S differ by {mp.nstr(gap, 5)}"
        raise SystemExit(msg)
    GAPS[c.fn] = max(GAPS.get(c.fn, mp.mpf(0)), gap / max(1, *(abs(v) for v in o)))
    of = [float(v) for v in o]
    if len(y) != len(of):
        msg = f"{ty} {c}: mirror length {len(y)}, oracle {len(of)}"
        raise SystemExit(msg)
    diff = max(abs(float(p) - q) for p, q in zip(y, of, strict=True))
    if not diff < BRANCH:
        msg = f"{ty} {c}: the mirror differs by {diff} (a branch differs)"
        raise SystemExit(msg)
    sc = scale_of(c, of, eps)
    x = F.x_route(c.fn, list(c.ints), c.args, eps) if ty == "f64" else None
    return Row(c, of, diff / (eps * sc), x, "-")


def pow2_at_least(v: float) -> int:
    """Return the smallest power of two >= v."""
    k = 1
    while k < v:
        k *= 2
    return k


def fmt(v: float) -> str:
    """Shortest round-trip text of a float64."""
    return repr(float(v)).replace("inf", "inf")


def main() -> int:
    """Generate the fixtures."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    date = ap.parse_args().date
    for f in (
        gate_cases,
        special_cases,
        symunitary_cases,
        chamber_cases,
        overlap_cases,
        lambda: slice_pairs("process_fidelity"),
        lambda: slice_pairs("average_gate_fidelity"),
        lambda: slice_pairs("average_gate_infidelity"),
        lambda: slice_pairs("frobenius_distance"),
        lambda: slice_pairs("phase_invariant_distance"),
        euler_cases,
        class_cases,
    ):
        f()
    rows = {ty: [run_case(c, ty) for c in CASES] for ty in TYPES}
    xs = [r.x for r in rows["f64"]]
    FIX.mkdir(parents=True, exist_ok=True)
    manifest = [
        (
            "# sha256 of each fixture file and of the generator sources; rows = data rows "
            "(0 for a source file). Written by tools/oracle/gen_fixtures.py; checked by "
            "tools/check_fixtures.py."
        )
    ]
    worst = {}
    for ty, name in (("f64", "values.tsv"), ("f32", "values_f32.tsv")):
        eps = float(np.finfo(TYPES[ty]).eps)
        kmax: dict = {}
        for r in rows[ty]:
            key = (r.c.fn, r.c.case)
            kmax[key] = max(kmax.get(key, 0.0), r.err)
        lines = header(ty, len(CASES), date)
        lines.append("\t".join(COLUMNS))
        for r, x in zip(rows[ty], xs, strict=True):
            c = r.c
            ints = ";".join(str(i) for i in c.ints) or "-"
            args = ";".join(fmt(v) for v in c.args)
            if r.error != "-":
                lines.append(
                    f"{c.fn}\t{c.variant}\t{c.case}\t{ints}\t{args}\t{r.error}\t-\t-\t-\t-"
                )
                continue
            k = max(K_FLOOR, pow2_at_least(K_FACTOR * kmax[(c.fn, c.case)]))
            sc = scale_of(c, r.o, eps)
            xt = "-"
            if (
                x is not None
                and len(x) == len(r.o)
                and max(abs(p - q) for p, q in zip(x, r.o, strict=True)) <= X_TOL * sc
            ):
                xt = ";".join(fmt(v) for v in x)
            lines.append(
                "\t".join(
                    [
                        c.fn,
                        c.variant,
                        c.case,
                        ints,
                        args,
                        "-",
                        ";".join(fmt(v) for v in r.o),
                        fmt(sc),
                        str(k),
                        xt,
                    ]
                )
            )
            worst[(ty, c.fn)] = max(worst.get((ty, c.fn), 0), k)
        path = FIX / name
        path.write_text("\n".join(lines) + "\n", encoding="utf-8")
        manifest.append(f"{sha(path)}  {len(CASES)}  tests/fixtures/{name}")
    manifest += [f"{sha(ROOT / s)}  0  {s}" for s in SOURCES]
    (FIX / "MANIFEST").write_text("\n".join(manifest) + "\n", encoding="utf-8")
    for (ty, fn), k in sorted(worst.items()):
        print(f"{ty} {fn}: largest k {k}")
    strict = max(g for fn, g in GAPS.items() if fn not in LOOSE_S)
    print(
        f"largest O-S gap (relative to max(1, |o|)): {mp.nstr(strict, 3)} outside LOOSE_S; "
        + ", ".join(f"{fn} {mp.nstr(GAPS[fn], 3)}" for fn in sorted(LOOSE_S))
    )
    print(f"{len(CASES)} rows per file")
    return 0


def sha(path: pathlib.Path) -> str:
    """Return the sha256 of a file."""
    return hashlib.sha256(path.read_bytes()).hexdigest()


def header(ty: str, n: int, date: str) -> list:
    """Return the header lines of a fixture file."""
    eps = "2^-52" if ty == "f64" else "2^-23"
    return [
        (
            f"# generator: tools/oracle/gen_fixtures.py {VERSION};"
            f" python {platform.python_version()}; mpmath {mp.__version__};"
            f" numpy {np.__version__}; scipy {scipy.__version__}; date {date}"
        ),
        f"# file: {ty} values of every function of the plan; {n} rows; eps = {eps}",
        (
            "# inputs: every argument is an f32 value (both files hold the same inputs); route O: "
            "mpmath at 60 digits of the definition or of the stated method; an oracle value is the "
            "nearest binary64 value; the Weyl chamber snap uses the eps of this file"
        ),
        (
            "# columns: ints: the integer arguments (';' between them, '-': none); args: the float "
            "arguments in the order of the signature, a complex matrix as re;im pairs in row-major "
            "order; case: the kind of input"
        ),
        (
            "# error: '-' (a value), NoValue or InvalidInput:<name>; o: the oracle values (';' "
            "between them; a complex matrix as re;im pairs; Euler angles as theta;phi;lambda;phase; "
            "invariants as re G1;im G1;G2; kron_factor as |a00|;|a01|;|b00|;|b01|)"
        ),
        (
            "# route O check: max over i of |y_i - o_i| <= k * eps * scale. scale: max(1, max |o_i|,"
            " max |arg|); for average_gate_infidelity max(max |o_i|, eps) (a bound relative to the "
            "value)"
        ),
        (
            "# k: the smallest power of two >= 8 * (largest error of the float mirror of the stated "
            "method in this type, tools/oracle/mirror.py, in units of eps * scale) per function and "
            "case, at least 32"
        ),
        (
            f"# x (route X): numpy and scipy in float64 ('-': none, or dropped: farther than {X_TOL} "
            "* scale from o); check max |y_i - x_i| <= k * eps * scale + max |x_i - o_i|"
        ),
    ]


if __name__ == "__main__":
    sys.exit(main())
