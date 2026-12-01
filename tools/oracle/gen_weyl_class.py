"""Generate the CNOT count and perfect-entangler rows, independently of the Rust code.

Route O: the stated rules in mpmath (hull by the largest angle gap). Route S: distance of 0 to
the hull by edges and triangles; Makhlin invariants (count). Route X: numpy eigvals.
"""
import argparse
import itertools as it
import pathlib
import platform
import sys

import numpy as np

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import formulas as f

mp, Q = f.mp, f.mp.pi / 4
FACE = mp.mpf("1e-6")  # |margin| below this: a named point on a face, up to input rounding
NAMED = {"I": (0, 0, 0), "CNOT": (Q, 0, 0), "CZ": (Q, 0, 0), "SWAP": (Q, Q, Q),
         "iSWAP": (Q, Q, 0), "sqrtSWAP": (Q/2, Q/2, Q/2), "B": (Q, Q/2, 0), "DCNOT": (Q, Q, 0)}
H = (1+1j)/2


def permutation(*p: int) -> list:
    """Return the matrix with a one in column p[i] of row i."""
    return [[int(k == j) for k in range(4)] for j in p]


GATES = {"I": permutation(0, 1, 2, 3), "CNOT": permutation(0, 1, 3, 2),
         "SWAP": permutation(0, 2, 1, 3), "DCNOT": permutation(0, 3, 1, 2),
         "CZ": [*permutation(0, 1, 2)[:3], [0, 0, 0, -1]], "B": f.g_can(Q, Q/2, mp.mpf(0)),
         "iSWAP": [[1, 0, 0, 0], [0, 0, 1j, 0], [0, 1j, 0, 0], [0, 0, 0, 1]],
         "sqrtSWAP": [[1, 0, 0, 0], [0, H, 1-H, 0], [0, 1-H, H, 0], [0, 0, 0, 1]]}


def margin_of(angles: list) -> mp.mpf:
    """Return pi minus the largest gap of the angles on the circle."""
    s = sorted(mp.atan2(mp.sin(t), mp.cos(t)) for t in angles)
    return mp.pi - max([*(q - p for p, q in it.pairwise(s)), s[0] + 2*mp.pi - s[-1]])


def hull_distance(points: list) -> mp.mpf:
    """Route S: the distance of 0 to the convex hull (0 inside a triangle, else to an edge)."""
    for tri in it.combinations(points, 3):
        s = [mp.im(mp.conj(p) * q) for p, q in zip(tri, tri[1:] + tri[:1], strict=True)]
        if min(s) > FACE or max(s) < -FACE:
            return mp.mpf(0)
    ends = []
    for p, q in it.combinations_with_replacement(points, 2):
        d = q - p
        t = 0 if d == 0 else min(1, max(0, -mp.re(mp.conj(d) * p) / abs(d) ** 2))
        ends.append(abs(p + t * d))
    return min(ends)


def count(c: list, tol: mp.mpf, quarter: mp.mpf) -> int:
    """Route O of the count rules."""
    if all(abs(x) <= tol for x in c):
        return 0
    if all(abs(x) <= tol for x in (c[0] - quarter, c[1], c[2])):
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
    u, _ = f.scipy.linalg.polar(u)
    q = np.array(f.P_MAGIC) / np.sqrt(2)
    y = q.conj().T @ (u / np.linalg.det(u) ** 0.25) @ q
    return [complex(z) for z in np.linalg.eigvals(y.T @ y)]


def points() -> list:
    """Return (case, c): named points, points 1e-6 from the entangler faces, random points."""
    out = [(n, [mp.mpf(x) for x in c]) for n, c in NAMED.items()]
    d = mp.mpf("1e-6")
    out += [("face_sum01", [mp.mpf(a), Q - a + s*d, mp.mpf(c)])
            for a, c, s in it.product((0.5, 0.65), (0.1, -0.12), (1, -1))]
    out += [("face_sum12", [mp.mpf(b + 0.1), mp.mpf(b), m * (Q - b + s*d)])
            for b, m, s in it.product((0.45, 0.6), (1, -1), (1, -1))]
    rng = np.random.default_rng(733)
    for i in range(24):
        a = rng.uniform(0.15, 0.73)
        b = rng.uniform(0.07, a - 0.02)
        c = 0 if i % 3 == 0 else rng.uniform(0.03, b) * rng.choice((-1, 1))
        out.append(("random", [mp.mpf(a), mp.mpf(b), mp.mpf(float(c))]))
    return out


def matrices() -> list:
    """Return (case, matrix): named gates and local * Can(c) * local."""
    out = [(n, [[mp.mpc(z) for z in row] for row in GATES[n]]) for n in NAMED]
    rng = np.random.default_rng(911)

    def local() -> list:
        return f.kron(*(f.g_u3(*(mp.mpf(float(v)) for v in rng.uniform(-3, 3, 3)))
                        for _ in range(2)))

    for name, c in points()[-24:] + points()[8:16]:
        out.append((name, f.mul(local(), f.mul(f.g_can(*c), local()))))
    return out


def row(fn: str, case: str, args: list, tol: str, results: tuple) -> tuple:
    """Return a value row; results are (route O, route X), which must agree."""
    o, x = results
    assert o == x, (fn, case, args, tol, o, x)
    return (fn, case, join(args), tol, "-", str(o), "1", "32", str(x))


def join(vals: list) -> str:
    """Join numbers with ';'."""
    return ";".join(repr(float(v)) for v in vals)


def rows_of(dtype: type) -> list:
    """Return the rows of one table, with the three routes checked against each other."""
    eps = float(np.finfo(dtype).eps)
    thr = 1e-12 if dtype is np.float64 else 1e-6
    out = []
    for case, point in points():
        c = [float(dtype(float(v))) for v in point]
        mc = [mp.mpf(v) for v in c]
        a, b, d = mc
        assert Q + FACE > a >= b >= abs(d), (case, c)
        angles = [2*v for v in (a - b + d, a + b - d, -a - b - d, -a + b + d)]
        eig = eig_s(f.g_can(*mc))
        eigx = eig_x(np.array(f.g_can(*mc), dtype=complex))
        margin = margin_of(angles)
        assert abs(margin) >= FACE or case in NAMED, (case, margin)
        o = int(margin > -FACE)
        assert o == int(hull_distance([f.cis(v) for v in angles]) < FACE), (case, c)
        x = int(margin_of([mp.mpf(float(np.angle(z))) for z in eigx]) > -FACE)
        out.append(row("is_perfect_entangler", case, c, "-", (o, x)))
        for tol in (0.0, 1e-9) if case in NAMED else ((0.0,) if len(out) % 2 else (1e-9,)):
            t = float(dtype(tol))
            o = count(mc, mp.mpf(t), mp.mpf(float(dtype(np.pi / 4))))
            assert o == count_invariants(eig, thr), (case, c, o)
            results = (o, count_invariants(eigx, thr))
            out.append(row("cnot_count_from_weyl", case, c, repr(t), results))
    for i, (case, m) in enumerate(matrices()):
        args = [float(dtype(float(v))) for v in f.flat(m)]
        u = f.to_mat(args, 4)
        coords = f.weyl_of(u, eps)
        generic = case not in NAMED and count(coords, 0, Q) == 3 and abs(coords[2]) > FACE
        tol = 0.0 if generic and i % 2 else float(dtype(1e-9 if eps < 1e-10 else 1024 * eps))
        o = count(coords, mp.mpf(tol), Q)
        if tol:
            assert o == count(coords, mp.mpf(tol) / 4, Q) == count(coords, mp.mpf(tol) * 4, Q)
        polar = f.polar(u)
        root = mp.root(f.det(polar), 4)
        assert o == count_invariants(eig_s([[z / root for z in r] for r in polar]), thr), case
        xm = (np.array(args).reshape(16, 2) @ np.array([1, 1j])).reshape(4, 4)
        out.append(row("cnot_count", case, args, repr(tol),
                       (o, count_invariants(eig_x(xm), thr))))
    return out


def error_rows(dtype: type) -> list:
    """Return the error rows."""
    q, nan, inf = float(np.pi / 4), float("nan"), float("inf")
    bad_c = ([nan, 0, 0], [inf, 0, 0], [q + 8192*float(np.finfo(dtype).eps), 0, 0],
             [0.2, 0.3, 0], [0.3, 0.2, -0.25], [0.3, -0.1, 0])
    identity = f.flat(f.eye(4))
    rows = [(fn, join(c), t, "c") for c in bad_c
            for fn, t in (("cnot_count_from_weyl", "0.0"), ("is_perfect_entangler", "-"))]
    rows += [("cnot_count", join([v, *identity[1:]]), "0.0", "u") for v in (nan, 1.01)]
    rows += [(fn, join(a), repr(t), "tol") for t in (-1e-9, nan, inf) for fn, a in
             (("cnot_count_from_weyl", [0.3, 0.2, 0.1]), ("cnot_count", identity))]
    return [(fn, "error", a, t, "InvalidInput:" + n, "-", "-", "-", "-") for fn, a, t, n in rows]


def main() -> None:
    """Write both tables."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    root = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data"
    root.mkdir(parents=True, exist_ok=True)
    for dtype, suffix in ((np.float64, ""), (np.float32, "_f32")):
        lines = [(f"# generator: tools/oracle/gen_weyl_class.py v1; date {date}; python "
                  f"{platform.python_version()}; mpmath {mp.__version__}; numpy {np.__version__}; "
                  f"scipy {f.scipy.__version__}; {mp.mp.dps} digits; eps {np.finfo(dtype).eps}."),
                 "# args: c0;c1;c2 or row-major re;im matrix. o: exact count or 0/1 (k unused).",
                 "function\tcase\targs\ttol\terror\to\tscale\tk\tx"]
        lines.extend("\t".join(r) for r in rows_of(dtype) + error_rows(dtype))
        (root / f"weyl_class{suffix}.tsv").write_text("\n".join(lines)+"\n", encoding="utf-8")


if __name__ == "__main__":
    main()
