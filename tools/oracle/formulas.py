"""The oracle of ricemath-unitary: route O, route S and route X of every function.

Route O: the definition (or the stated method, where the result depends on a convention of
the method) in mpmath at 60 digits. Route S: an independent mpmath calculation that does not
use the route O code path; the generator stops when O and S differ. Route X: numpy and
scipy in float64, a coarse check. No function here calls the crate.

Matrices are lists of rows of mpmath mpc values (route O, S) or numpy arrays (route X).
A function returns a flat list of real values: a complex matrix as re, im pairs in row-major
order.
"""

import math

import mpmath as mp
import numpy as np
import scipy.linalg

mp.mp.dps = 60

PI = mp.pi
UNITARY_TOL = mp.mpf(2) ** -10
SNAP_ULPS = 4096


class OracleError(Exception):
    """The function gives an error: kind is 'NoValue' or 'InvalidInput', name the argument."""

    def __init__(self, kind: str, name: str = "") -> None:
        """Store the kind and the argument name."""
        super().__init__(f"{kind}:{name}")
        self.kind = kind
        self.name = name


# ---- matrix helpers (mpmath) ------------------------------------------------------------------


def to_mat(vals: list, n: int) -> list:
    """Return an n x n complex matrix from re, im pairs in row-major order."""
    z = [mp.mpc(vals[2 * k], vals[2 * k + 1]) for k in range(n * n)]
    return [z[i * n : (i + 1) * n] for i in range(n)]


def flat(m: list) -> list:
    """Re, im pairs of a matrix in row-major order."""
    return [w for row in m for z in row for w in (mp.re(z), mp.im(z))]


def mul(a: list, b: list) -> list:
    """Return the matrix product."""
    n = len(a)
    return [[mp.fsum(a[i][k] * b[k][j] for k in range(n)) for j in range(n)] for i in range(n)]


def adj(a: list) -> list:
    """Return the conjugate transpose."""
    n = len(a)
    return [[mp.conj(a[j][i]) for j in range(n)] for i in range(n)]


def tr(a: list) -> list:
    """Return the transpose."""
    n = len(a)
    return [[a[j][i] for j in range(n)] for i in range(n)]


def eye(n: int) -> list:
    """Return the identity."""
    return [[mp.mpc(1 if i == j else 0) for j in range(n)] for i in range(n)]


def arg(z: mp.mpc) -> mp.mpf:
    """Return the argument of z in (-pi, pi]; zero gives 0."""
    z = mp.mpc(z)
    return mp.atan2(mp.im(z), mp.re(z))


def cis(t: mp.mpf) -> mp.mpc:
    """e^(i t)."""
    return mp.mpc(mp.cos(t), mp.sin(t))


def det(a: list) -> mp.mpc:
    """Return the determinant."""
    return mp.det(mp.matrix(a))


def defect(a: list) -> mp.mpf:
    """Return the largest real or imaginary part, in magnitude, of U^dagger U - I."""
    g = mul(adj(a), a)
    n = len(a)
    return max(
        max(abs(mp.re(g[i][j] - (1 if i == j else 0))), abs(mp.im(g[i][j] - (1 if i == j else 0))))
        for i in range(n)
        for j in range(n)
    )


def check_finite(name: str, vals: list) -> None:
    """InvalidInput for a NaN or infinite value."""
    if any(not mp.isfinite(v) for v in vals):
        msg = "InvalidInput"
        raise OracleError(msg, name)


def check_unitary(name: str, vals: list, n: int) -> list:
    """Return the matrix of the values.

    InvalidInput when an entry is not finite or the defect is above 2^-10.
    """
    check_finite(name, vals)
    m = to_mat(vals, n)
    if defect(m) > UNITARY_TOL:
        msg = "InvalidInput"
        raise OracleError(msg, name)
    return m


def polar(x: list) -> list:
    """Return the unitary polar factor x (x^dagger x)^(-1/2) by a Hermitian eigen decomposition."""
    h = mp.matrix(mul(adj(x), x))
    e, q = mp.eighe(h)
    n = len(x)
    r = mp.matrix(n, n)
    for i in range(n):
        for j in range(n):
            r[i, j] = mp.fsum(q[i, k] * mp.conj(q[j, k]) / mp.sqrt(e[k]) for k in range(n))
    rr = [[r[i, j] for j in range(n)] for i in range(n)]
    return mul(x, rr)


def polar_svd(x: list) -> list:
    """Route S of the polar factor: W V^dagger from the singular value decomposition."""
    u, _, v = mp.svd_c(mp.matrix(x))
    p = u * v
    n = len(x)
    return [[p[i, j] for j in range(n)] for i in range(n)]


P_MAGIC = [[1, 0, 0, 1j], [0, 1j, 1, 0], [0, 1j, -1, 0], [1, 0, 0, -1j]]


def magic_q() -> list:
    """Q = P / sqrt(2)."""
    s = 1 / mp.sqrt(2)
    return [[mp.mpc(z) * s for z in row] for row in P_MAGIC]


def to_magic(u: list) -> list:
    """Q^dagger u Q."""
    q = magic_q()
    return mul(adj(q), mul(u, q))


def from_magic(y: list) -> list:
    """Q y Q^dagger."""
    q = magic_q()
    return mul(q, mul(y, adj(q)))


# ---- gates ----------------------------------------------------------------------------------


def g_rx(t: mp.mpf) -> list:
    """Rx(t)."""
    c, s = mp.cos(t / 2), mp.sin(t / 2)
    return [[mp.mpc(c), mp.mpc(0, -s)], [mp.mpc(0, -s), mp.mpc(c)]]


def g_ry(t: mp.mpf) -> list:
    """Ry(t)."""
    c, s = mp.cos(t / 2), mp.sin(t / 2)
    return [[mp.mpc(c), mp.mpc(-s)], [mp.mpc(s), mp.mpc(c)]]


def g_rz(t: mp.mpf) -> list:
    """Rz(t)."""
    return [[cis(-t / 2), mp.mpc(0)], [mp.mpc(0), cis(t / 2)]]


def g_u3(t: mp.mpf, p: mp.mpf, lam: mp.mpf) -> list:
    """U3(t, p, lam)."""
    c, s = mp.cos(t / 2), mp.sin(t / 2)
    return [[mp.mpc(c), -cis(lam) * s], [cis(p) * s, cis(p + lam) * c]]


def pauli(k: int) -> list:
    """I, X, Y, Z for k = 0, 1, 2, 3."""
    return [
        [[1, 0], [0, 1]],
        [[0, 1], [1, 0]],
        [[0, -1j], [1j, 0]],
        [[1, 0], [0, -1]],
    ][k]


def kron(a: list, b: list) -> list:
    """Return the Kronecker product: entry (2p + r, 2q + s) is a[p][q] b[r][s]."""
    return [
        [mp.mpc(a[p][q]) * mp.mpc(b[r][s]) for q in range(2) for s in range(2)]
        for p in range(2)
        for r in range(2)
    ]


def g_can(a: mp.mpf, b: mp.mpf, c: mp.mpf) -> list:
    """Can(a, b, c) = exp(i (a XX + b YY + c ZZ)) by the closed form."""
    p = cis(c)
    q = mp.conj(p)
    d, s = a - b, a + b
    m = [[mp.mpc(0)] * 4 for _ in range(4)]
    m[0][0] = m[3][3] = p * mp.cos(d)
    m[0][3] = m[3][0] = 1j * p * mp.sin(d)
    m[1][1] = m[2][2] = q * mp.cos(s)
    m[1][2] = m[2][1] = 1j * q * mp.sin(s)
    return m


def g_can_s(a: mp.mpf, b: mp.mpf, c: mp.mpf) -> list:
    """Route S of Can: the matrix exponential of i (a XX + b YY + c ZZ)."""
    h = mp.matrix(4, 4)
    for coef, k in ((a, 1), (b, 2), (c, 3)):
        pp = kron(pauli(k), pauli(k))
        for i in range(4):
            for j in range(4):
                h[i, j] += 1j * coef * pp[i][j]
    e = mp.expm(h)
    return [[e[i, j] for j in range(4)] for i in range(4)]


def o_gate(fn: str, args: list) -> list:
    """Route O of the gate functions."""
    if fn in ("rx", "ry", "rz"):
        check_finite("theta", args)
        return flat({"rx": g_rx, "ry": g_ry, "rz": g_rz}[fn](args[0]))
    if fn == "u3":
        for name, v in zip(("theta", "phi", "lambda"), args, strict=True):
            check_finite(name, [v])
        return flat(g_u3(*args))
    if fn == "canonical_gate":
        for name, v in zip(("a", "b", "c"), args, strict=True):
            check_finite(name, [v])
        return flat(g_can(*args))
    if fn == "kron":
        check_finite("a", args[:8])
        check_finite("b", args[8:])
        return flat(kron(to_mat(args[:8], 2), to_mat(args[8:], 2)))
    raise KeyError(fn)


def s_gate(fn: str, args: list) -> list:
    """Route S of the gate functions: matrix exponentials and products."""
    if fn in ("rx", "ry", "rz"):
        k = {"rx": 1, "ry": 2, "rz": 3}[fn]
        h = mp.matrix(pauli(k)) * (-1j * args[0] / 2)
        e = mp.expm(h)
        return flat([[e[i, j] for j in range(2)] for i in range(2)])
    if fn == "u3":
        t, p, lam = args
        m = mul(g_rz(p), mul(g_ry(t), g_rz(lam)))
        w = cis((p + lam) / 2)
        return flat([[w * z for z in row] for row in m])
    if fn == "canonical_gate":
        return flat(g_can_s(*args))
    if fn == "kron":
        a, b = to_mat(args[:8], 2), to_mat(args[8:], 2)
        k = mp.matrix(4, 4)
        for i in range(4):
            for j in range(4):
                k[i, j] = a[i // 2][j // 2] * b[i % 2][j % 2]
        return flat([[k[i, j] for j in range(4)] for i in range(4)])
    raise KeyError(fn)


# ---- special, magic, symmetric eigen, chamber -------------------------------------------------


def special(u: list, route: str = "O") -> tuple[list, mp.mpf]:
    """(x, g): u's polar factor = e^(i g) x, det x = 1, g = arg(det) / 4."""
    w = polar(u) if route == "O" else polar_svd(u)
    g = arg(det(w)) / 4
    return [[cis(-g) * z for z in row] for row in w], g


def sym_phases(m: list, route: str = "O") -> list:
    """Return the ascending phases of the polar factor of the lower triangle, mirrored."""
    s = [[m[max(i, j)][min(i, j)] for j in range(4)] for i in range(4)]
    w = polar(s) if route == "O" else polar_svd(s)
    if route == "O":
        ev, _ = mp.eig(mp.matrix(w))
        return sorted(arg(z) for z in ev)
    # Route S: real symmetric eigenvectors of re W + kappa im W, then Rayleigh quotients.
    kappa = mp.euler
    h = mp.matrix(4, 4)
    for i in range(4):
        for j in range(4):
            h[i, j] = mp.re(w[i][j]) + kappa * mp.im(w[i][j])
    _, o = mp.eigsy(h)
    ph = []
    for k in range(4):
        for col in range(4):
            r = mp.fsum(o[i, k] * w[i][j] * o[j, col] for i in range(4) for j in range(4))
            if k != col and abs(r) > mp.mpf(10) ** -40:
                msg = "route S: re W + kappa im W has a degenerate pair (choose another kappa)"
                raise SystemExit(msg)
            if k == col:
                ph.append(arg(r))
    return sorted(ph)


def _shift_sum(t: list) -> None:
    """Shift the half-phases t by multiples of pi until their sum is within pi/2."""
    s = mp.fsum(t)
    while s > PI / 2:
        k = max(range(4), key=lambda i: (t[i], -i))
        t[k] -= PI
        s = mp.fsum(t)
    while s < -PI / 2:
        k = min(range(4), key=lambda i: (t[i], i))
        t[k] += PI
        s = mp.fsum(t)
    if abs(s) > UNITARY_TOL:
        msg = "InvalidInput"
        raise OracleError(msg, "phases")


def chamber(phases: list, eps: float) -> list:
    """Return the method of src/chamber.rs at 60 digits (the snap uses the eps of the file type)."""
    check_finite("phases", phases)
    t = [mp.mpf(p) / 2 for p in phases]
    _shift_sum(t)
    c = [(t[0] + t[1]) / 2, (t[1] + t[3]) / 2, (t[0] + t[3]) / 2]
    for i in range(3):
        while c[i] > PI / 4:
            c[i] -= PI / 2
        while c[i] <= -PI / 4:
            c[i] += PI / 2
    for i, j in ((0, 1), (1, 2), (0, 1)):
        if abs(c[i]) < abs(c[j]):
            c[i], c[j] = c[j], c[i]
    if c[0] < 0:
        c[0], c[2] = -c[0], -c[2]
    if c[1] < 0:
        c[1], c[2] = -c[1], -c[2]
    if c[0] >= PI / 4 - SNAP_ULPS * mp.mpf(eps) and c[2] < 0:
        c[0], c[2] = -(c[0] - PI / 2), -c[2]
    return c


def snap_margin(c: list, eps: float) -> mp.mpf:
    """Return the distance of c0 from the snap threshold (for the generator's margin check)."""
    return abs(c[0] - (PI / 4 - SNAP_ULPS * mp.mpf(eps)))


def makhlin_of(u: list) -> list:
    """[re G1, im G1, G2] of the entries of u (route O definition)."""
    y = to_magic(u)
    m = mul(tr(y), y)
    t = mp.fsum(m[k][k] for k in range(4))
    t2 = mp.fsum(m[i][j] * m[j][i] for i in range(4) for j in range(4))
    d = det(u)
    g1 = t * t / (16 * d)
    g2 = (t * t - t2) / (4 * d)
    return [mp.re(g1), mp.im(g1), mp.re(g2)]


def makhlin_s(u: list) -> list:
    """Route S of the invariants: mpmath matrix algebra with the explicit Q."""
    q = mp.matrix(magic_q())
    um = mp.matrix(u)
    y = q.H * um * q
    m = y.T * y
    t = sum(m[k, k] for k in range(4))
    t2 = sum((m * m)[k, k] for k in range(4))
    d = mp.det(um)
    g1 = t**2 / (16 * d)
    g2 = (t**2 - t2) / (4 * d)
    return [mp.re(g1), mp.im(g1), mp.re(g2)]


def makhlin_weyl(c: list) -> list:
    """Return the invariants from Weyl coordinates by the exponential sums."""
    a, b, cc = c
    t = [a - b + cc, a + b - cc, -a - b - cc, -a + b + cc]
    s1 = mp.fsum(cis(2 * x) for x in t)
    s2 = mp.fsum(cis(4 * x) for x in t)
    g1 = s1 * s1 / 16
    return [mp.re(g1), mp.im(g1), mp.re(s1 * s1 - s2) / 4]


def weyl_of(u: list, eps: float, route: str = "O") -> list:
    """Return the Weyl chamber coordinates of the polar factor of u."""
    x, _ = special(u, route)
    y = to_magic(x)
    m = mul(tr(y), y)
    return chamber(sym_phases(m, route), eps)


def weyl_check(u: list, c: list) -> mp.mpf:
    """Route S check of a class: the invariants of the polar factor of u and of Can(c)."""
    x, _ = special(u, "S")
    a = makhlin_s(x)
    b = makhlin_s(g_can_s(*c))
    return max(abs(p - q) for p, q in zip(a, b, strict=True))


def kron_mags(u: list, route: str = "O") -> list:
    """Return [|a00|, |a01|, |b00|, |b01|] of the factors of the polar factor of u.

    Route O: the method of src/local.rs at 60 digits; route S: the block norms (equal only up
    to the non-local part of the polar factor). NoValue when the polar factor is not local.
    """
    x = polar(u)
    mx = max(abs(z) for row in x for z in row)
    i, j = next(
        (i, j) for i in range(4) for j in range(4) if abs(x[i][j]) >= mx * mp.mpf("0.99609375")
    )
    p, r, q, s = i // 2, i % 2, j // 2, j % 2
    a = [[x[2 * pp + r][2 * qq + s] for qq in range(2)] for pp in range(2)]
    b = [[x[2 * p + rr][2 * q + ss] for ss in range(2)] for rr in range(2)]
    if not is_local(x, a, b):
        msg = "NoValue"
        raise OracleError(msg)
    if route == "S":
        return [
            blk(x, 0, 0, first=True),
            blk(x, 0, 1, first=True),
            blk(x, 0, 0, first=False),
            blk(x, 0, 1, first=False),
        ]
    out = []
    for m in (a, b):
        z = mp.sqrt(abs(det2(m)))
        out += [abs(m[0][0]) / z, abs(m[0][1]) / z]
    return out


def kron_pivot_margin(u: list) -> mp.mpf:
    """Return the smallest relative distance of an entry magnitude from the pivot threshold."""
    x = polar(u)
    mx = max(abs(z) for row in x for z in row)
    th = mx * mp.mpf("0.99609375")
    return min(abs(abs(z) - th) / mx for row in x for z in row)


def blk(x: list, i: int, j: int, *, first: bool) -> mp.mpf:
    """|a_ij| (first) or |b_ij| from the block norms of x (a, b in SU(2): |a|_F^2 = 2)."""
    if first:
        vals = [x[2 * i + r][2 * j + s] for r in range(2) for s in range(2)]
    else:
        vals = [x[2 * p + i][2 * q + j] for p in range(2) for q in range(2)]
    return mp.sqrt(mp.fsum(abs(z) ** 2 for z in vals) / 2)


def det2(m: list) -> mp.mpc:
    """Return the determinant of a 2 x 2 matrix."""
    return m[0][0] * m[1][1] - m[0][1] * m[1][0]


def is_local(x: list, a: list, b: list) -> bool:
    """Return True when x = e^(i g) kron(a', b') within 2^-10 (a', b' normalized blocks)."""
    if abs(det2(a)) == 0 or abs(det2(b)) == 0:
        return False
    an = [[z / mp.sqrt(det2(a)) for z in row] for row in a]
    bn = [[z / mp.sqrt(det2(b)) for z in row] for row in b]
    k = kron(an, bn)
    i, j = max(((i, j) for i in range(4) for j in range(4)), key=lambda p: abs(k[p[0]][p[1]]))
    w = x[i][j] / k[i][j]
    w = w / abs(w)
    res = max(
        max(abs(mp.re(x[ii][jj] - w * k[ii][jj])), abs(mp.im(x[ii][jj] - w * k[ii][jj])))
        for ii in range(4)
        for jj in range(4)
    )
    return res <= UNITARY_TOL


# ---- Euler angles -----------------------------------------------------------------------------


def wrap_pair(phi: mp.mpf, lam: mp.mpf, phase: mp.mpf) -> tuple:
    """Return the wrap rules of the Euler stubs."""
    if phi > PI:
        phi, phase = phi - 2 * PI, phase + PI
    if phi <= -PI:
        phi, phase = phi + 2 * PI, phase + PI
    if lam > PI:
        lam, phase = lam - 2 * PI, phase + PI
    if lam <= -PI:
        lam, phase = lam + 2 * PI, phase + PI
    if phase > PI:
        phase -= 2 * PI
    return phi, lam, phase


def euler(fn: str, args: list, route: str = "O") -> list:
    """Return [theta, phi, lambda, phase] of zyz_angles, u3_angles or zxz_angles.

    Route O: the method of the stubs at 60 digits; route S: log and asin forms.
    """
    u = check_unitary("u", args, 2)
    d = u[0][0] * u[1][1] - u[0][1] * u[1][0]
    a0 = arg(d) / 2
    w = cis(-a0)
    v10, v11 = w * u[1][0], w * u[1][1]
    if route == "O":
        theta = 2 * mp.atan2(abs(u[1][0]), abs(u[0][0]))
        p = arg(v11) if v11 != 0 else mp.mpf(0)
        mz = 1j * v10 if fn == "zxz_angles" else v10
        m = arg(mz) if v10 != 0 else mp.mpf(0)
    else:
        h = mp.sqrt(abs(u[1][0]) ** 2 + abs(u[0][0]) ** 2)
        theta = (
            2 * mp.asin(abs(u[1][0]) / h)
            if abs(u[1][0]) <= abs(u[0][0])
            else PI - 2 * mp.asin(abs(u[0][0]) / h)
        )
        p = mp.im(mp.log(v11)) if v11 != 0 else mp.mpf(0)
        mz = 1j * v10 if fn == "zxz_angles" else v10
        m = mp.im(mp.log(mz)) if v10 != 0 else mp.mpf(0)
    phi, lam, phase = wrap_pair(p + m, p - m, a0)
    if fn == "u3_angles":
        phase -= (phi + lam) / 2
        if phase > PI:
            phase -= 2 * PI
        if phase <= -PI:
            phase += 2 * PI
    return [theta, phi, lam, phase]


def euler_rebuild(fn: str, ang: list) -> list:
    """Return the operator of the angles (a convention check of the generator)."""
    t, p, lam, g = ang
    if fn == "zyz_angles":
        m = mul(g_rz(p), mul(g_ry(t), g_rz(lam)))
    elif fn == "zxz_angles":
        m = mul(g_rz(p), mul(g_rx(t), g_rz(lam)))
    else:
        m = g_u3(t, p, lam)
    return [[cis(g) * z for z in row] for row in m]


# ---- slices: overlap, fidelity, distance ------------------------------------------------------


def slice_args(d: int, args: list, names: tuple) -> list:
    """Return the d x d operators of the args (InvalidInput for d, a length or a check)."""
    if not 1 <= d <= 16:
        msg = "InvalidInput"
        raise OracleError(msg, "d")
    n = 2 * d * d
    mats = []
    for k, name in enumerate(names):
        vals = args[k * n : (k + 1) * n]
        if len(vals) != n:
            msg = "InvalidInput"
            raise OracleError(msg, name)
        mats.append(vals)
    return mats


def o_slice(fn: str, d: int, args: list, route: str = "O") -> list:
    """Route O (definitions) and S (expanded forms) of the slice functions."""
    if fn == "unitarity_defect":
        (vals,) = slice_args(d, args, ("u",))
        check_finite("u", vals)
        if route == "S":
            g = mp.matrix(to_mat(vals, d))
            e = g.H * g - mp.eye(d)
            return [
                max(
                    max(abs(mp.re(e[i, j])), abs(mp.im(e[i, j])))
                    for i in range(d)
                    for j in range(d)
                )
            ]
        return [defect(to_mat(vals, d))]
    names = ("u", "v")
    if not 1 <= d <= 16:
        msg = "InvalidInput"
        raise OracleError(msg, "d")
    n = 2 * d * d
    for k, name in enumerate(names):
        vals = args[k * n : (k + 1) * n]
        if len(vals) != n:
            msg = "InvalidInput"
            raise OracleError(msg, name)
        check_unitary(name, vals, d)
    u = to_mat(args[:n], d)
    v = to_mat(args[n:], d)
    uu = [z for row in u for z in row]
    vv = [z for row in v for z in row]
    t = mp.fsum(mp.conj(a) * b for a, b in zip(uu, vv, strict=True))
    if route == "S":
        t = sum((mp.matrix(u).H * mp.matrix(v))[k, k] for k in range(d))
    a = abs(t)
    nu = mp.fsum(abs(z) ** 2 for z in uu)
    nv = mp.fsum(abs(z) ** 2 for z in vv)
    w = mp.conj(t) / a if a != 0 else mp.mpc(1)
    if route == "O":
        d2 = mp.fsum(abs(x - w * y) ** 2 for x, y in zip(uu, vv, strict=True))
        f2 = mp.fsum(abs(x - y) ** 2 for x, y in zip(uu, vv, strict=True))
    else:
        d2 = nu + nv - 2 * a
        f2 = nu + nv - 2 * mp.re(t)
    out = {
        "trace_overlap": [mp.re(t), mp.im(t)],
        "process_fidelity": [(a / d) ** 2],
        "average_gate_fidelity": [(a * a / d + 1) / (d + 1)],
        "average_gate_infidelity": [(d2 / 2) * (d + a) / (d * (d + 1))],
        "frobenius_distance": [mp.sqrt(f2)],
        "phase_invariant_distance": [mp.sqrt(d2)],
    }
    return out[fn]


# ---- route X (numpy and scipy, float64) -------------------------------------------------------


def npm(vals: list, n: int) -> np.ndarray:
    """Return a numpy complex matrix from re, im pairs."""
    a = np.array(vals, dtype=np.float64)
    return (a[0::2] + 1j * a[1::2]).reshape(n, n)


def npflat(m: np.ndarray) -> list:
    """Re, im pairs of a numpy matrix."""
    return [float(w) for z in np.asarray(m).reshape(-1) for w in (z.real, z.imag)]


def np_polar(x: np.ndarray) -> np.ndarray:
    """Return the unitary polar factor (scipy.linalg.polar)."""
    return scipy.linalg.polar(x)[0]


def np_phases(m: np.ndarray) -> list:
    """Sorted eigenvalue phases (numpy eig)."""
    return sorted(float(np.angle(z)) for z in np.linalg.eigvals(m))


def _x_rot(fn: str, _ints: list, a: list, _eps: float) -> list:
    k = {"rx": 1, "ry": 2, "rz": 3}[fn]
    return npflat(scipy.linalg.expm(-0.5j * a[0] * np.array(pauli(k), dtype=complex)))


def _x_canonical(_fn: str, _ints: list, a: list, _eps: float) -> list:
    h = sum(
        c * np.kron(np.array(pauli(k), dtype=complex), np.array(pauli(k), dtype=complex))
        for c, k in zip(a, (1, 2, 3), strict=True)
    )
    return npflat(scipy.linalg.expm(1j * h))


def _x_kron(_fn: str, _ints: list, a: list, _eps: float) -> list:
    return npflat(np.kron(npm(a[:8], 2), npm(a[8:], 2)))


def _x_sym(_fn: str, _ints: list, a: list, _eps: float) -> list:
    m = npm(a, 4)
    s = np.tril(m) + np.tril(m, -1).T
    return np_phases(np_polar(s))


def _x_weyl(_fn: str, _ints: list, a: list, eps: float) -> list:
    x = np_polar(npm(a, 4))
    x = x * np.exp(-1j * np.angle(np.linalg.det(x)) / 4)
    q = np.array(P_MAGIC, dtype=complex) / math.sqrt(2)
    y = q.conj().T @ x @ q
    ph = np_phases(y.T @ y)
    return [float(v) for v in chamber([mp.mpf(p) for p in ph], eps)]


def _x_trace(_fn: str, ints: list, a: list, _eps: float) -> list:
    d = ints[0]
    n = 2 * d * d
    t = np.trace(npm(a[:n], d).conj().T @ npm(a[n:], d))
    return [float(t.real), float(t.imag)]


def _x_fidelity(fn: str, ints: list, a: list, _eps: float) -> list:
    d = ints[0]
    n = 2 * d * d
    u, v = npm(a[:n], d), npm(a[n:], d)
    t = abs(np.trace(u.conj().T @ v))
    return [
        {
            "process_fidelity": (t / d) ** 2,
            "average_gate_fidelity": (t * t / d + 1) / (d + 1),
            "frobenius_distance": float(np.linalg.norm(u - v)),
        }[fn]
    ]


_X_ROUTES = {
    **dict.fromkeys(("rx", "ry", "rz"), _x_rot),
    "canonical_gate": _x_canonical,
    "kron": _x_kron,
    "symmetric_unitary_eigen": _x_sym,
    **dict.fromkeys(("weyl_coordinates", "kak_decompose"), _x_weyl),
    "trace_overlap": _x_trace,
    **dict.fromkeys(
        ("process_fidelity", "average_gate_fidelity", "frobenius_distance"), _x_fidelity
    ),
}


def x_route(fn: str, ints: list, args: list, eps: float) -> list | None:
    """Route X values, or None where the function has no route X."""
    route = _X_ROUTES.get(fn)
    if route is None:
        return None
    return route(fn, ints, [float(v) for v in args], eps)
