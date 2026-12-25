"""Generate tests/data/gates2.tsv and gates2_f32.tsv (two-qubit parametric gates).

Run: nice -n 10 python -I tools/oracle/gen_gates2.py --date YYYY-MM-DD

Route O: mpmath at 60 digits of the closed forms. Route S: mpmath expm of the generators.
Route X: scipy.linalg.expm and numpy.kron in float64. The scale and k follow design point C9 of
PLAN.md, from the numpy mirror of the stated method in this file. The columns and the rules are
those of tests/fixtures/values.tsv.
"""

import argparse
import math
import pathlib
import platform
import sys

import mpmath as mp
import numpy as np
import scipy
import scipy.linalg

mp.mp.dps = 60
ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
DATA = ROOT / "tests" / "data"
FIXTURE = ROOT / "tests" / "fixtures" / "values.tsv"
COLUMNS = ["function", "variant", "case", "ints", "args", "error", "o", "scale", "k", "x"]
TYPES = {"f64": np.float64, "f32": np.float32}
S_TOL = mp.mpf(10) ** -35
X_TOL = 1e-6
K_FLOOR = 32
UNITARY_TOL = 2.0**-10
OPERATOR = "u"
ANGLES = [
    ("zero", 0.0),
    ("small", 1e-7),
    ("generic", 0.3),
    ("pi2", math.pi / 2),
    ("pi", math.pi),
    ("negpi", -math.pi),
    ("twopi", 2 * math.pi),
    ("large", 1e3),
]
PAIRS = [
    (0.0, 0.0),
    (1e-7, 0.3),
    (0.3, 1e-7),
    (math.pi / 2, math.pi),
    (-math.pi, 0.3),
    (0.3, -math.pi),
    (2 * math.pi, 0.0),
    (1e3, 1e3),
    (0.5, 1.25),
    (-1.25, 3.0),
]
SIGMA = {"x": [[0, 1], [1, 0]], "y": [[0, -1j], [1j, 0]], "z": [[1, 0], [0, -1]]}


def r32(v: float) -> float:
    """Return the nearest f32 value."""
    return float(np.float32(v))


def mpm(rows: list) -> mp.matrix:
    """Return an mpmath matrix of complex numbers."""
    return mp.matrix([[mp.mpc(complex(z)) for z in r] for r in rows])


def mkron(a: mp.matrix, b: mp.matrix) -> mp.matrix:
    """Return the Kronecker product of two 2 x 2 mpmath matrices (first factor most significant)."""
    m = mp.zeros(4, 4)
    for p in range(2):
        for q in range(2):
            for r in range(2):
                for s in range(2):
                    m[2 * p + r, 2 * q + s] = a[p, q] * b[r, s]
    return m


def flat(m: object) -> list:
    """Return the re, im pairs of a matrix in row-major order."""
    rows = m.tolist() if isinstance(m, (np.ndarray, mp.matrix)) else m
    return [w for row in rows for z in row for w in (mp.re(z), mp.im(z))]


def unitary_error(u: np.ndarray, name: str) -> str:
    """Return the error text of a matrix that breaks the unitarity rule, else '-'."""
    if not np.all(np.isfinite(u)):
        return f"InvalidInput:{name}"
    d = u.conj().T @ u - np.eye(2)
    return f"InvalidInput:{name}" if np.max(np.abs(d)) > UNITARY_TOL else "-"


def oracle(fn: str, a: list, route: str) -> list:
    """Return the oracle values (mpmath) of one function; route S uses expm of generators."""
    t = [mp.mpf(v) for v in a[:2]]
    one = mp.eye(4)
    if fn in ("rxx", "ryy", "rzz"):
        p = mpm(SIGMA[fn[1]])
        pp = mkron(p, p)
        if route == "S":
            return flat(mp.expm(-1j * t[0] / 2 * pp))
        return flat(mp.cos(t[0] / 2) * one - 1j * mp.sin(t[0] / 2) * pp)
    if fn == "cphase":
        m = mp.eye(4)
        m[3, 3] = mp.expj(t[0]) if route == "O" else mp.expm(mp.matrix([[1j * t[0]]]))[0, 0]
        return flat(m)
    if fn == "fsim":
        m = mp.eye(4)
        c, s = mp.cos(t[0]), mp.sin(t[0])
        if route == "S":
            blk = mp.expm(-1j * t[0] * mpm(SIGMA["x"]))
            c, s = blk[0, 0], 1j * blk[0, 1]
            m[3, 3] = mp.expm(mp.matrix([[-1j * t[1]]]))[0, 0]
        else:
            m[3, 3] = mp.expj(-t[1])
        m[1, 1] = m[2, 2] = c
        m[1, 2] = m[2, 1] = -1j * s
        return flat(m)
    u = mpm(
        [[complex(a[0], a[1]), complex(a[2], a[3])], [complex(a[4], a[5]), complex(a[6], a[7])]]
    )
    p0, p1 = mpm([[1, 0], [0, 0]]), mpm([[0, 0], [0, 1]])
    return flat(mkron(p0, mp.eye(2)) + mkron(p1, u))


def x_route(fn: str, a: list) -> list:
    """Return the float64 values of numpy and scipy."""
    p = {k: np.array(v, dtype=complex) for k, v in SIGMA.items()}
    if fn in ("rxx", "ryy", "rzz"):
        pp = np.kron(p[fn[1]], p[fn[1]])
        return flat_np(scipy.linalg.expm(-0.5j * a[0] * pp))
    if fn == "cphase":
        return flat_np(np.diag([1, 1, 1, np.exp(1j * a[0])]))
    if fn == "fsim":
        blk = scipy.linalg.expm(-1j * a[0] * p["x"])
        m = np.eye(4, dtype=complex)
        m[1:3, 1:3] = blk
        m[3, 3] = np.exp(-1j * a[1])
        return flat_np(m)
    u = np.array(
        [[complex(a[0], a[1]), complex(a[2], a[3])], [complex(a[4], a[5]), complex(a[6], a[7])]]
    )
    return flat_np(np.kron(np.diag([1, 0]), np.eye(2)) + np.kron(np.diag([0, 1]), u))


def flat_np(m: np.ndarray) -> list:
    """Return the re, im pairs of a numpy matrix."""
    return [float(w) for z in m.ravel() for w in (z.real, z.imag)]


def bad(name: str) -> ValueError:
    """Return the error of the argument `name`."""
    return ValueError(name)


def check_angles(names: tuple, a: list, t: type) -> None:
    """Raise bad(name) for the first angle that is not finite."""
    for name, v in zip(names, a, strict=False):
        if not np.isfinite(t(v)):
            raise bad(name)


def mirror_pauli(fn: str, a: list, t: type, m: np.ndarray) -> None:
    """Fill m with c I - i s P P (the stated method, in the type t)."""
    h = t(a[0]) * t(0.5)
    c, s = np.cos(h), np.sin(h)
    sg = {"rxx": [1, 1, 1, 1], "ryy": [-1, 1, 1, -1], "rzz": [1, -1, -1, 1]}[fn]
    for i in range(4):
        if fn == "rzz":
            m[i, i] = (c, -s * t(sg[i]))
        else:
            m[i, i] = (c, t(0))
            m[i, 3 - i] = (t(0), -s * t(sg[i]))


def mirror_fsim(a: list, t: type, m: np.ndarray) -> None:
    """Fill m with fSim (the stated method, in the type t)."""
    z = t(0)
    c, s = np.cos(t(a[0])), np.sin(t(a[0]))
    m[0, 0] = (t(1), z)
    m[1, 1] = m[2, 2] = (c, z)
    m[1, 2] = m[2, 1] = (z, -s)
    m[3, 3] = (np.cos(-t(a[1])), np.sin(-t(a[1])))


def mirror(fn: str, a: list, t: type) -> list:
    """Return the values of the stated method in the float type t, or raise ValueError(name)."""
    z, one = t(0), t(1)
    m = np.zeros((4, 4, 2), dtype=t)
    if fn in ("rxx", "ryy", "rzz"):
        check_angles(("theta",), a, t)
        mirror_pauli(fn, a, t, m)
    elif fn == "cphase":
        check_angles(("phi",), a, t)
        m[0, 0] = m[1, 1] = m[2, 2] = (one, z)
        m[3, 3] = (np.cos(t(a[0])), np.sin(t(a[0])))
    elif fn == "fsim":
        check_angles(("theta", "phi"), a, t)
        mirror_fsim(a, t, m)
    else:
        v = np.array([t(w) for w in a])
        u = (v[0::2] + 1j * v[1::2]).reshape(2, 2)
        if unitary_error(u.astype(np.complex128), "u") != "-":
            raise bad(OPERATOR)
        m[0, 0] = m[1, 1] = (one, z)
        for p in range(2):
            for q in range(2):
                m[2 + p, 2 + q] = (v[4 * p + 2 * q], v[4 * p + 2 * q + 1])
    return [float(w) for w in m.ravel()]


def controlled_inputs() -> list:
    """Return the one-qubit operators of the 0.1 rows rx, ry, rz and u3 (route O values)."""
    out = []
    for line in FIXTURE.read_text(encoding="utf-8").splitlines():
        f = line.split("\t")
        if f[0] in ("rx", "ry", "rz", "u3") and f[5] == "-":
            out.append((f"{f[0]}_{f[2]}", [r32(float(v)) for v in f[6].split(";")]))
    return out


def cases() -> list:
    """Return (function, case, args, error) rows; every argument is an f32 value."""
    rows = []
    for fn in ("rxx", "ryy", "rzz", "cphase"):
        name = "phi" if fn == "cphase" else "theta"
        rows += [(fn, c, [r32(v)], "-") for c, v in ANGLES]
        rows += [(fn, "error", [float(v)], f"InvalidInput:{name}") for v in ("nan", "inf")]
    rows += [("fsim", "pair", [r32(p), r32(q)], "-") for p, q in PAIRS]
    rows += [
        ("fsim", "error", [float("nan"), 0.0], "InvalidInput:theta"),
        ("fsim", "error", [0.0, float("inf")], "InvalidInput:phi"),
    ]
    rows += [("controlled", c, v, "-") for c, v in controlled_inputs()]
    rows += [
        ("controlled", "error", [float("nan")] + [0.0] * 7, "InvalidInput:u"),
        ("controlled", "error", [2.0, 0, 0, 0, 0, 0, 2.0, 0], "InvalidInput:u"),
    ]
    return rows


def fmt(v: float) -> str:
    """Return the shortest round-trip text of a float64."""
    return repr(float(v))


def pow2_at_least(v: float) -> int:
    """Return the smallest power of two >= v."""
    k = 1
    while k < v:
        k *= 2
    return k


def checked(ty: str, row: tuple) -> tuple:
    """Run the mirror and routes O and S of one row; return (row, None or (o, scale, error))."""
    fn, case, a, error = row
    t = TYPES[ty]
    eps = float(np.finfo(t).eps)
    try:
        y, err = mirror(fn, a, t), "-"
    except ValueError as e:
        y, err = None, f"InvalidInput:{e}"
    if err != error:
        sys.exit(f"{ty} {fn} {case} {a}: mirror says {err}, the row says {error}")
    if err != "-":
        return row, None
    o, s = oracle(fn, a, "O"), oracle(fn, a, "S")
    gap = max(abs(p - q) for p, q in zip(o, s, strict=True))
    if gap > S_TOL * max(1, *(abs(v) for v in o)):
        sys.exit(f"{ty} {fn} {case} {a}: routes O and S differ by {mp.nstr(gap, 5)}")
    of = [float(v) for v in o]
    sc = max(1.0, *(abs(v) for v in of), *(abs(v) for v in a))
    diff = max(abs(p - q) for p, q in zip(y, of, strict=True))
    return row, (of, sc, diff / (eps * sc))


def line_of(ty: str, row: tuple, v: tuple | None, k: int) -> str:
    """Return the data line of one row."""
    fn, case, a, error = row
    args = ";".join(fmt(w) for w in a)
    if v is None:
        return f"{fn}\t-\t{case}\t-\t{args}\t{error}\t-\t-\t-\t-"
    of, sc, _ = v
    xv = x_route(fn, a) if ty == "f64" else None
    xt = "-"
    if xv and max(abs(p - q) for p, q in zip(xv, of, strict=True)) <= X_TOL * sc:
        xt = ";".join(fmt(w) for w in xv)
    return "\t".join(
        [fn, "-", case, "-", args, "-", ";".join(fmt(w) for w in of), fmt(sc), str(k), xt]
    )


def build(ty: str, rows: list) -> list:
    """Return the data lines of one type."""
    done = [checked(ty, r) for r in rows]
    kmax: dict = {}
    for row, v in done:
        if v:
            kmax[row[:2]] = max(kmax.get(row[:2], 0.0), v[2])
    return [
        line_of(ty, row, v, max(K_FLOOR, pow2_at_least(8 * kmax.get(row[:2], 0.0))))
        for row, v in done
    ]


def header(ty: str, n: int, date: str) -> list:
    """Return the header lines (the rules are those of tests/fixtures/values.tsv)."""
    eps = "2^-52" if ty == "f64" else "2^-23"
    return [
        (
            f"# generator: tools/oracle/gen_gates2.py 1.0; python {platform.python_version()};"
            f" mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__};"
            f" date {date}"
        ),
        f"# file: {ty} values of the two-qubit parametric gates; {n} rows; eps = {eps}",
        (
            "# inputs: every argument is an f32 value (both files hold the same inputs); route O: "
            "mpmath at 60 digits of the closed forms; an oracle value is the nearest binary64 value"
        ),
        (
            "# columns: ints: '-'; args: the float arguments in the order of the signature, a complex "
            "matrix as re;im pairs in row-major order; case: the kind of input"
        ),
        (
            "# error: '-' (a value) or InvalidInput:<name>; o: the oracle values (';' between them; "
            "a complex matrix as re;im pairs)"
        ),
        (
            "# route O check: max over i of |y_i - o_i| <= k * eps * scale. scale: max(1, max |o_i|,"
            " max |arg|)"
        ),
        (
            "# k: the smallest power of two >= 8 * (largest error of the float mirror of the stated "
            "method in this type, in units of eps * scale) per function and case, at least 32"
        ),
        (
            f"# x (route X): numpy and scipy in float64 ('-': none, or dropped: farther than {X_TOL} "
            "* scale from o); check max |y_i - x_i| <= k * eps * scale + max |x_i - o_i|"
        ),
    ]


def main() -> int:
    """Write the two data files."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    date = ap.parse_args().date
    rows = cases()
    DATA.mkdir(parents=True, exist_ok=True)
    for ty, name in (("f64", "gates2.tsv"), ("f32", "gates2_f32.tsv")):
        lines = [*header(ty, len(rows), date), "\t".join(COLUMNS), *build(ty, rows)]
        (DATA / name).write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"{len(rows)} rows per file")
    return 0


if __name__ == "__main__":
    sys.exit(main())
