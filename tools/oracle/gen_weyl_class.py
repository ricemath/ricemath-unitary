"""Generate the CNOT count and perfect-entangler rows, independently of the Rust code.

Route O (mpmath, 60 digits): the stated rules on the inputs; the hull test by the largest gap
of the sorted angles. Route S: the distance of 0 to the hull by its edges and triangles; the
Makhlin invariants for the count. Route X: numpy eigvals of U_B^T U_B (float64).
"""
import argparse
import itertools
import pathlib
import platform
import sys

import numpy as np

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import formulas as f

mp = f.mp
scipy = f.scipy
Q = mp.pi / 4
FACE = mp.mpf("1e-6")  # |margin| below this: a named point on a face, up to input rounding
NAMED = {"I": (0, 0, 0), "CNOT": (Q, 0, 0), "CZ": (Q, 0, 0), "SWAP": (Q, Q, Q),
         "iSWAP": (Q, Q, 0), "sqrtSWAP": (Q/2, Q/2, Q/2), "B": (Q, Q/2, 0), "DCNOT": (Q, Q, 0)}


def phases(c: list) -> list:
    """Return l_k of Can(c): U_B^T U_B has the eigenvalues e^(2 i l_k)."""
    a, b, d = c
    return [a - b + d, a + b - d, -a - b - d, -a + b + d]


def gap_margin(angles: list) -> mp.mpf:
    """Return pi minus the largest gap of the angles on the circle."""
    s = sorted(mp.atan2(mp.sin(t), mp.cos(t)) for t in angles)
    return mp.pi - max([*(q - p for p, q in itertools.pairwise(s)), s[0] + 2*mp.pi - s[-1]])


def hull_distance(points: list) -> mp.mpf:
    """Route S: the distance of 0 to the convex hull (0 inside a triangle, else to an edge)."""
    def cross(p: mp.mpc, q: mp.mpc) -> mp.mpf:
        return mp.im(mp.conj(p) * q)

    for a, b, c in itertools.combinations(points, 3):
        s = [cross(a, b), cross(b, c), cross(c, a)]
        if min(s) > FACE or max(s) < -FACE:
            return mp.mpf(0)
    best = mp.mpf(1)
    for p, q in itertools.combinations_with_replacement(points, 2):
        d = q - p
        n = abs(d) ** 2
        t = 0 if n == 0 else min(1, max(0, -mp.re(mp.conj(d) * p) / n))
        best = min(best, abs(p + t * d))
    return best


def count(c: list, tol: mp.mpf, quarter: mp.mpf) -> int:
    """Route O of the count rules."""
    if all(abs(x) <= tol for x in c):
        return 0
    if abs(c[0] - quarter) <= tol and abs(c[1]) <= tol and abs(c[2]) <= tol:
        return 1
    return 2 if abs(c[2]) <= tol else 3


def count_invariants(eig: list, thr: float) -> int:
    """Routes S and X: the count from tr M and G2 of the eigenvalues of M (det U = 1)."""
    t = sum(eig)
    g2 = (t*t - sum(z*z for z in eig)) / 4
    if abs(abs(t) - 4) <= thr and abs(g2 - 3) <= thr:
        return 0
    if abs(t) <= thr and abs(g2 - 1) <= thr:
        return 1
    return 2 if abs(t.imag) <= thr else 3


def eig_s(u: list) -> list:
    """Route S: the eigenvalues of M of a matrix of determinant 1, by mpmath eig."""
    y = f.to_magic(u)
    return list(mp.eig(mp.matrix(f.mul(f.tr(y), y)), left=False, right=False))


def eig_x(u: np.ndarray) -> list:
    """Route X: numpy eigvals of U_B^T U_B of the polar factor with determinant 1."""
    u, _ = scipy.linalg.polar(u)
    u = u / np.linalg.det(u) ** 0.25
    q = np.array(f.P_MAGIC) / np.sqrt(2)
    y = q.conj().T @ u @ q
    return [complex(z) for z in np.linalg.eigvals(y.T @ y)]


def matrix_of(name: str) -> list:
    """Return a named two-qubit gate."""
    s, h = 1j, (1 + 1j) / 2
    perm = {"I": (0, 1, 2, 3), "CNOT": (0, 1, 3, 2), "SWAP": (0, 2, 1, 3), "DCNOT": (0, 3, 1, 2)}
    if name in perm:
        return [[mp.mpc(int(perm[name][k] == i)) for k in range(4)] for i in range(4)]
    if name == "B":
        return f.g_can(Q, Q/2, mp.mpf(0))
    rows = {"CZ": [[1, 0, 0, 0], [0, 1, 0, 0], [0, 0, 1, 0], [0, 0, 0, -1]],
            "iSWAP": [[1, 0, 0, 0], [0, 0, s, 0], [0, s, 0, 0], [0, 0, 0, 1]],
            "sqrtSWAP": [[1, 0, 0, 0], [0, h, h.conjugate(), 0], [0, h.conjugate(), h, 0],
                         [0, 0, 0, 1]]}
    return [[mp.mpc(z) for z in row] for row in rows[name]]


def points() -> list:
    """Return (case, c): named points, points 1e-6 from the entangler faces, random points."""
    out = [(n, [mp.mpf(x) for x in c]) for n, c in NAMED.items()]
    d = mp.mpf("1e-6")
    for a, c2, sign in itertools.product((0.5, 0.65), (0.1, -0.12), (1, -1)):
        out.append(("face_sum01", [mp.mpf(a), Q - a + sign*d, mp.mpf(c2)]))
    for b, s2, sign in itertools.product((0.45, 0.6), (1, -1), (1, -1)):
        out.append(("face_sum12", [mp.mpf(b + 0.1), mp.mpf(b), s2 * (Q - b + sign*d)]))
    rng = np.random.default_rng(733)
    for i in range(24):
        a = rng.uniform(0.15, 0.73)
        b = rng.uniform(0.07, a - 0.02)
        c = 0 if i % 3 == 0 else rng.uniform(0.03, b) * rng.choice((-1, 1))
        out.append(("random", [mp.mpf(a), mp.mpf(b), mp.mpf(float(c))]))
    return out


def matrices() -> list:
    """Return (case, matrix): named gates and local * Can(c) * local."""
    out = [(n, matrix_of(n)) for n in NAMED]
    rng = np.random.default_rng(911)

    def local() -> list:
        a, b = (f.g_u3(*map(mp.mpf, map(float, rng.uniform(-3, 3, 3)))) for _ in range(2))
        return f.kron(a, b)

    for name, c in points()[-24:] + points()[8:16]:
        out.append((name, f.mul(local(), f.mul(f.g_can(*c), local()))))
    return out


def join(vals: list) -> str:
    """Join numbers with ';'."""
    return ";".join(repr(float(v)) for v in vals)


def rows_of(dtype: type) -> list:
    """Return the rows of one table, with the three routes checked against each other."""
    eps = float(np.finfo(dtype).eps)
    thr = 1e-12 if dtype is np.float64 else 1e-6
    quarter = mp.mpf(float(dtype(np.pi / 4)))
    out = []

    def add(key: tuple, args: list, o: int, x: int) -> None:
        fn, case, tol = key
        assert o == x, (key, args, o, x)
        out.append((fn, case, join(args), tol, "-", str(o), "1", "32", str(x)))

    for case, point in points():
        c = [float(dtype(float(v))) for v in point]
        mc = [mp.mpf(v) for v in c]
        assert Q + FACE > mc[0] >= mc[1] >= abs(mc[2]), (case, c)
        eig = eig_s(f.g_can(*mc))
        eigx = eig_x(np.array(f.g_can(*mc), dtype=complex))
        margin = gap_margin([2 * v for v in phases(mc)])
        face = abs(margin) < FACE
        assert not face or case in NAMED, (case, margin)
        o = int(face or margin > 0)
        assert o == int(hull_distance([f.cis(2 * v) for v in phases(mc)]) < FACE), (case, c)
        x = float(gap_margin([mp.mpf(float(np.angle(z))) for z in eigx]))
        add(("is_perfect_entangler", case, "-"), c, o, int(x > -float(FACE)))
        for tol in (0.0, 1e-9) if case in NAMED else ((0.0,) if len(out) % 2 else (1e-9,)):
            t = float(dtype(tol))
            o = count(mc, mp.mpf(t), quarter)
            assert o == count_invariants(eig, thr), (case, c, o)
            add(("cnot_count_from_weyl", case, repr(t)), c, o, count_invariants(eigx, thr))
    for i, (case, m) in enumerate(matrices()):
        args = [float(dtype(float(v))) for v in f.flat(m)]
        u = f.to_mat(args, 4)
        coords = f.weyl_of(u, eps)
        generic3 = case not in NAMED and count(coords, 0, Q) == 3 and abs(coords[2]) > FACE
        tol = 0.0 if generic3 and i % 2 else float(dtype(1e-9 if eps < 1e-10 else 1024 * eps))
        o = count(coords, mp.mpf(tol), Q)
        if tol:
            assert o == count(coords, mp.mpf(tol) / 4, Q) == count(coords, mp.mpf(tol) * 4, Q)
        polar = f.polar(u)
        root = mp.root(f.det(polar), 4)
        assert o == count_invariants(eig_s([[z / root for z in r] for r in polar]), thr), case
        xm = (np.array(args).reshape(16, 2) @ np.array([1, 1j])).reshape(4, 4)
        add(("cnot_count", case, repr(tol)), args, o, count_invariants(eig_x(xm), thr))
    return out


def error_rows(dtype: type) -> list:
    """Return the error rows."""
    eps = float(np.finfo(dtype).eps)
    q, nan, inf = float(np.pi / 4), float("nan"), float("inf")
    out_c = ([nan, 0, 0], [inf, 0, 0], [q + 8192*eps, 0, 0], [0.2, 0.3, 0], [0.3, 0.2, -0.25],
             [0.3, -0.1, 0])
    rows = []
    for c in out_c:
        rows.append(("cnot_count_from_weyl", join(c), "0.0", "c"))
        rows.append(("is_perfect_entangler", join(c), "-", "c"))
    identity = f.flat(f.eye(4))
    bad_u = [[nan, *identity[1:]], [1.01, *identity[1:]]]
    rows.extend(("cnot_count", join(u), "0.0", "u") for u in bad_u)
    for tol in (-1e-9, nan, inf):
        rows.append(("cnot_count_from_weyl", join([0.3, 0.2, 0.1]), repr(tol), "tol"))
        rows.append(("cnot_count", join(identity), repr(tol), "tol"))
    return [(fn, "error", a, t, "InvalidInput:" + n, "-", "-", "-", "-") for fn, a, t, n in rows]


def main() -> None:
    """Write both tables."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    root = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data"
    root.mkdir(parents=True, exist_ok=True)
    for dtype, suffix in ((np.float64, ""), (np.float32, "_f32")):
        lines = [(f"# generator: tools/oracle/gen_weyl_class.py v1; date {date}; "
                  f"python {platform.python_version()}; mpmath {mp.__version__}; "
                  f"numpy {np.__version__}; scipy {scipy.__version__}"),
                 f"# precision: {mp.mp.dps} digits; eps {np.finfo(dtype).eps}.",
                 "# args: c0;c1;c2, or a row-major re;im matrix (cnot_count); tol: - if none.",
                 "# o: the exact count, or 0/1 for the perfect entangler; error: kind:name or -.",
                 "# scale 1 and k 32 are not used: every value is exact. x: route X value.",
                 "function\tcase\targs\ttol\terror\to\tscale\tk\tx"]
        lines.extend("\t".join(r) for r in rows_of(dtype) + error_rows(dtype))
        (root / f"weyl_class{suffix}.tsv").write_text("\n".join(lines)+"\n", encoding="utf-8")


if __name__ == "__main__":
    main()
