"""Mirror the methods of the crate and of the stub module docs in float32 and float64.

The mirror uses numpy scalars and follows each method operation by operation. It sets the
tolerance factor k of each fixture row. It is not code under test and calls no crate code.
Transcendental functions are numpy's (the C library of the host); the crate uses libm; the
factor 8 of the generator covers the difference.

A complex number is a pair (re, im) of numpy scalars of the type T; a matrix is a list of rows.
"""

import numpy as np


class MirrorError(Exception):
    """The method gives an error: kind 'NoValue' or 'InvalidInput', name the argument."""

    def __init__(self, kind: str, name: str = "") -> None:
        """Store the kind and the argument name."""
        super().__init__(f"{kind}:{name}")
        self.kind = kind
        self.name = name


class M:
    """The arithmetic of one type T (np.float32 or np.float64)."""

    def __init__(self, t: type) -> None:
        """Set the type and its constants."""
        self.t = t
        self.eps = t(np.finfo(t).eps)
        self.zero = t(0.0)
        self.one = t(1.0)
        self.half = t(0.5)
        self.pi = t(np.pi)
        self.pi2 = t(np.pi / 2)
        self.pi4 = t(np.pi / 4)
        self.tau = t(2 * np.pi)
        self.tol = t(1.0 / 1024.0)

    # complex numbers
    def c(self, re: float, im: float = 0.0) -> tuple:
        """Return a complex number of the type."""
        return (self.t(re), self.t(im))

    def add(self, a: tuple, b: tuple) -> tuple:
        """Return a + b."""
        return (a[0] + b[0], a[1] + b[1])

    def sub(self, a: tuple, b: tuple) -> tuple:
        """Return a - b."""
        return (a[0] - b[0], a[1] - b[1])

    def mul(self, a: tuple, b: tuple) -> tuple:
        """Return a b by the formula of src/complex.rs."""
        return (a[0] * b[0] - a[1] * b[1], a[0] * b[1] + a[1] * b[0])

    def conj(self, a: tuple) -> tuple:
        """Return the conjugate."""
        return (a[0], -a[1])

    def scale(self, a: tuple, s: object) -> tuple:
        """(re s, im s)."""
        return (a[0] * s, a[1] * s)

    def cabs(self, a: tuple) -> object:
        """hypot(re, im)."""
        return np.hypot(a[0], a[1])

    def norm_sqr(self, a: tuple) -> object:
        """re^2 + im^2."""
        return a[0] * a[0] + a[1] * a[1]

    def arg(self, a: tuple) -> object:
        """atan2(im + 0, re + 0)."""
        return np.arctan2(a[1] + self.zero, a[0] + self.zero)

    def cis(self, t: object) -> tuple:
        """(cos t, sin t)."""
        return (np.cos(t), np.sin(t))

    def mul_i(self, a: tuple) -> tuple:
        """I a."""
        return (-a[1], a[0])

    def is_zero(self, a: tuple) -> bool:
        """Both parts are 0."""
        return a[0] == 0 and a[1] == 0

    def finite(self, a: tuple) -> bool:
        """Both parts are finite."""
        return bool(np.isfinite(a[0]) and np.isfinite(a[1]))

    # matrices
    def mat(self, vals: list, n: int) -> list:
        """Return an n x n matrix from re, im pairs."""
        z = [self.c(vals[2 * k], vals[2 * k + 1]) for k in range(n * n)]
        return [z[i * n : (i + 1) * n] for i in range(n)]

    def zeros(self, n: int) -> list:
        """Return the zero matrix."""
        return [[self.c(0.0) for _ in range(n)] for _ in range(n)]

    def eye(self, n: int) -> list:
        """Return the identity."""
        return [[self.c(1.0 if i == j else 0.0) for j in range(n)] for i in range(n)]

    def mm(self, a: list, b: list) -> list:
        """(ab)_ij = sum_k a_ik b_kj, k ascending from 0."""
        n = len(a)
        out = self.zeros(n)
        for i in range(n):
            for j in range(n):
                s = self.c(0.0)
                for k in range(n):
                    s = self.add(s, self.mul(a[i][k], b[k][j]))
                out[i][j] = s
        return out

    def adj(self, a: list) -> list:
        """Return the conjugate transpose."""
        n = len(a)
        return [[self.conj(a[j][i]) for j in range(n)] for i in range(n)]

    def gram(self, u: list) -> list:
        """U^dagger U - I with the sums of src/linalg.rs."""
        n = len(u)
        g = self.zeros(n)
        for i in range(n):
            for j in range(n):
                s = self.c(0.0)
                for k in range(n):
                    s = self.add(s, self.mul(self.conj(u[k][i]), u[k][j]))
                if i == j:
                    s = self.sub(s, self.c(1.0))
                g[i][j] = s
        return g

    def max_part(self, m: list) -> object:
        """Return the largest |re| or |im| (infinity for a non-finite entry)."""
        e = self.zero
        for row in m:
            for z in row:
                if not self.finite(z):
                    return self.t(np.inf)
                e = max(e, abs(z[0]), abs(z[1]))
        return e

    def defect(self, u: list) -> object:
        """Return the unitarity defect."""
        return self.max_part(self.gram(u))

    def check_finite(self, name: str, vals: list) -> None:
        """InvalidInput for a non-finite value."""
        if not all(np.isfinite(self.t(v)) for v in vals):
            msg = "InvalidInput"
            raise MirrorError(msg, name)

    def check_unitary(self, name: str, vals: list, n: int) -> list:
        """Return the matrix; InvalidInput for a non-finite entry or a defect above 2^-10."""
        self.check_finite(name, vals)
        m = self.mat(vals, n)
        if self.defect(m) > self.tol:
            msg = "InvalidInput"
            raise MirrorError(msg, name)
        return m

    def det4(self, m: list) -> tuple:
        """Return the Laplace expansion of src/linalg.rs."""

        def minor(r: int, j: int, k: int) -> tuple:
            return self.sub(self.mul(m[r][j], m[r + 1][k]), self.mul(m[r][k], m[r + 1][j]))

        def top(j: int, k: int) -> tuple:
            return minor(0, j, k)

        def low(j: int, k: int) -> tuple:
            return minor(2, j, k)

        s = self.mul(top(0, 1), low(2, 3))
        s = self.sub(s, self.mul(top(0, 2), low(1, 3)))
        s = self.add(s, self.mul(top(0, 3), low(1, 2)))
        s = self.add(s, self.mul(top(1, 2), low(0, 3)))
        s = self.sub(s, self.mul(top(1, 3), low(0, 2)))
        return self.add(s, self.mul(top(2, 3), low(0, 1)))

    def polish(self, x: list) -> list:
        """Return the Newton-Schulz polish of src/linalg.rs."""
        n = len(x)
        stop = self.t(16) * self.eps
        x = [row[:] for row in x]
        e = self.defect(x)
        steps = 0
        while np.isnan(e) or e > stop:
            if steps == 8:
                msg = "NoValue"
                raise MirrorError(msg)
            xg = self.mm(x, self.gram(x))
            x = [
                [self.sub(x[i][j], self.scale(xg[i][j], self.half)) for j in range(n)]
                for i in range(n)
            ]
            e = self.defect(x)
            steps += 1
        return x

    def magic_p(self) -> list:
        """P = sqrt(2) Q."""
        o, one, i = self.c(0.0), self.c(1.0), self.c(0.0, 1.0)
        return [[one, o, o, i], [o, i, one, o], [o, i, self.c(-1.0), o], [one, o, o, (o[0], -i[1])]]

    def to_magic(self, u: list) -> list:
        """(P^dagger (u P)) * 1/2."""
        p = self.magic_p()
        y = self.mm(self.adj(p), self.mm(u, p))
        return [[self.scale(z, self.half) for z in row] for row in y]

    def from_magic(self, y: list) -> list:
        """(P (y P^dagger)) * 1/2."""
        p = self.magic_p()
        u = self.mm(p, self.mm(y, self.adj(p)))
        return [[self.scale(z, self.half) for z in row] for row in u]

    @staticmethod
    def flat(m: list) -> list:
        """Re, im pairs."""
        return [w for row in m for z in row for w in z]


# ---- the functions ---------------------------------------------------------------------------


def _gate_rot(k: M, fn: str, a: list) -> list:
    """rx, ry, rz."""
    k.check_finite("theta", a)
    h = k.t(a[0]) * k.half
    c, s = np.cos(h), np.sin(h)
    z = k.zero
    m = {
        "rx": [[(c, z), (z, -s)], [(z, -s), (c, z)]],
        "ry": [[(c, z), (-s, z)], [(s, z), (c, z)]],
        "rz": [[(c, -s), (z, z)], [(z, z), (c, s)]],
    }[fn]
    return k.flat(m)


def _gate_u3(k: M, _fn: str, a: list) -> list:
    for name, v in zip(("theta", "phi", "lambda"), a, strict=True):
        k.check_finite(name, [v])
    t, p, lam = (k.t(v) for v in a)
    h = t * k.half
    c, s = np.cos(h), np.sin(h)
    e01 = k.scale(k.cis(lam), s)
    return k.flat(
        [[(c, k.zero), (-e01[0], -e01[1])], [k.scale(k.cis(p), s), k.scale(k.cis(p + lam), c)]]
    )


def _gate_canonical(k: M, _fn: str, a: list) -> list:
    for name, v in zip(("a", "b", "c"), a, strict=True):
        k.check_finite(name, [v])
    aa, bb, cc = (k.t(v) for v in a)
    p = k.cis(cc)
    q = k.conj(p)
    d, s = aa - bb, aa + bb
    m = k.zeros(4)
    m[0][0] = m[3][3] = k.scale(p, np.cos(d))
    m[0][3] = m[3][0] = k.scale(k.mul_i(p), np.sin(d))
    m[1][1] = m[2][2] = k.scale(q, np.cos(s))
    m[1][2] = m[2][1] = k.scale(k.mul_i(q), np.sin(s))
    return k.flat(m)


def _gate_kron(k: M, _fn: str, a: list) -> list:
    k.check_finite("a", a[:8])
    k.check_finite("b", a[8:])
    x, y = k.mat(a[:8], 2), k.mat(a[8:], 2)
    m = k.zeros(4)
    for p in range(2):
        for q in range(2):
            for r in range(2):
                for s in range(2):
                    m[2 * p + r][2 * q + s] = k.mul(x[p][q], y[r][s])
    return k.flat(m)


_GATES = {
    "rx": _gate_rot,
    "ry": _gate_rot,
    "rz": _gate_rot,
    "u3": _gate_u3,
    "canonical_gate": _gate_canonical,
    "kron": _gate_kron,
}


def gate(k: M, fn: str, a: list) -> list:
    """rx, ry, rz, u3, canonical_gate, kron."""
    if fn not in _GATES:
        raise KeyError(fn)
    return _GATES[fn](k, fn, a)


def special(k: M, a: list) -> tuple:
    """special_unitary: (x, g)."""
    u = k.check_unitary("u", a, 4)
    x = k.polish(u)
    g = k.arg(k.det4(x)) * k.t(0.25)
    w = k.cis(-g)
    return [[k.mul(w, z) for z in row] for row in x], g


def _sumsq(k: M, a: list, b: list, *, diag: bool) -> object:
    s = k.zero
    for i in range(4):
        for j in range(4):
            if diag or i != j:
                s = s + (a[i][j] * a[i][j] + b[i][j] * b[i][j])
    return s


def _rot(x: list, p: int, q: int, c: object, s: object) -> None:
    for r in range(4):
        u, v = x[r][p], x[r][q]
        x[r][p], x[r][q] = c * u - s * v, s * u + c * v
    for r in range(4):
        u, v = x[p][r], x[q][r]
        x[p][r], x[q][r] = c * u - s * v, s * u + c * v


def _jacobi_sweep(k: M, a: list, b: list) -> None:
    for p in range(3):
        for q in range(p + 1, 4):
            if a[p][q] == 0 and b[p][q] == 0:
                continue
            x1, y1 = a[p][p] - a[q][q], k.t(2) * a[p][q]
            x2, y2 = b[p][p] - b[q][q], k.t(2) * b[p][q]
            gxx = x1 * x1 + x2 * x2
            gxy = x1 * y1 + x2 * y2
            gyy = y1 * y1 + y2 * y2
            t = np.arctan2(-(k.t(2) * gxy), gxx - gyy) * k.t(0.25)
            c, s = np.cos(t), np.sin(t)
            _rot(a, p, q, c, s)
            _rot(b, p, q, c, s)


def joint(k: M, m: list) -> list:
    """Return the joint Jacobi method of src/symunitary.rs; returns the ascending phases."""
    a = [[k.zero] * 4 for _ in range(4)]
    b = [[k.zero] * 4 for _ in range(4)]
    for i in range(4):
        for j in range(i + 1):
            a[i][j] = a[j][i] = m[i][j][0]
            b[i][j] = b[j][i] = m[i][j][1]
    tol = k.t(64) * (k.eps * k.eps) * _sumsq(k, a, b, diag=True)
    sweeps = 0
    while _sumsq(k, a, b, diag=False) > tol:
        if sweeps == 32:
            msg = "NoValue"
            raise MirrorError(msg)
        _jacobi_sweep(k, a, b)
        sweeps += 1
    return sorted(k.arg((a[i][i], b[i][i])) for i in range(4))


def sym_eigen(k: M, a: list) -> list:
    """symmetric_unitary_eigen: the phases."""
    m = k.check_unitary("m", a, 4)
    for i in range(4):
        for j in range(i):
            e = k.sub(m[i][j], m[j][i])
            if abs(e[0]) > k.tol or abs(e[1]) > k.tol:
                msg = "InvalidInput"
                raise MirrorError(msg, "m")
    s = [[m[max(i, j)][min(i, j)] for j in range(4)] for i in range(4)]
    return joint(k, k.polish(s))


def _shift_sum(k: M, t: list) -> None:
    """Shift the half-phases t by multiples of pi until their sum is within pi/2."""

    def s4() -> object:
        return ((t[0] + t[1]) + t[2]) + t[3]

    s = s4()
    while s > k.pi2:
        i = max(range(4), key=lambda j: (t[j], -j))
        t[i] = t[i] - k.pi
        s = s4()
    while s < -k.pi2:
        i = min(range(4), key=lambda j: (t[j], j))
        t[i] = t[i] + k.pi
        s = s4()
    if abs(s) > k.tol:
        msg = "InvalidInput"
        raise MirrorError(msg, "phases")


def _fold_chamber(k: M, c: list) -> None:
    """Fold the coordinates c into the Weyl chamber, in place."""
    for i in range(3):
        while c[i] > k.pi4:
            c[i] = c[i] - k.pi2
        while c[i] <= -k.pi4:
            c[i] = c[i] + k.pi2
    for i, j in ((0, 1), (1, 2), (0, 1)):
        if abs(c[i]) < abs(c[j]):
            c[i], c[j] = c[j], c[i]
    if c[0] < 0:
        c[0], c[2] = -c[0], -c[2]
    if c[1] < 0:
        c[1], c[2] = -c[1], -c[2]
    if c[0] >= k.pi4 - k.t(4096) * k.eps and c[2] < 0:
        c[0] = c[0] - k.pi2
        c[0], c[2] = -c[0], -c[2]


def chamber(k: M, phases: list) -> list:
    """weyl_chamber: the coordinates c (the method of src/chamber.rs)."""
    k.check_finite("phases", phases)
    t = [k.t(p) * k.half for p in phases]
    _shift_sum(k, t)
    c = [(t[0] + t[1]) * k.half, (t[1] + t[3]) * k.half, (t[0] + t[3]) * k.half]
    _fold_chamber(k, c)
    return c


def ytyy(k: M, y: list) -> list:
    """m_ij = sum_k y_ki y_kj."""
    m = k.zeros(4)
    for i in range(4):
        for j in range(4):
            s = k.c(0.0)
            for q in range(4):
                s = k.add(s, k.mul(y[q][i], y[q][j]))
            m[i][j] = s
    return m


def weyl(k: M, a: list) -> list:
    """weyl_coordinates (and the coordinates of kak_decompose)."""
    x, _ = special(k, a)
    m = ytyy(k, k.to_magic(x))
    vals = [w for row in m for z in row for w in z]
    return chamber(k, sym_eigen(k, vals))


def makhlin(k: M, a: list) -> list:
    """makhlin_invariants."""
    u = k.check_unitary("u", a, 4)
    m = ytyy(k, k.to_magic(u))
    t = k.c(0.0)
    for q in range(4):
        t = k.add(t, m[q][q])
    t2 = k.c(0.0)
    for i in range(4):
        for j in range(4):
            t2 = k.add(t2, k.mul(m[i][j], m[j][i]))
    d = k.det4(u)
    q = k.scale(k.conj(d), k.one / k.norm_sqr(d))
    s = k.mul(t, t)
    g1 = k.scale(k.mul(s, q), k.t(1 / 16))
    g2 = k.scale(k.mul(k.sub(s, t2), q), k.t(0.25))
    return [g1[0], g1[1], g2[0]]


def makhlin_weyl(k: M, a: list) -> list:
    """makhlin_from_weyl."""
    k.check_finite("c", a)
    c0, c1, c2 = (k.t(v) for v in a)
    t = [(c0 - c1) + c2, (c0 + c1) - c2, (-c0 - c1) - c2, (-c0 + c1) + c2]
    s1, s2 = k.c(0.0), k.c(0.0)
    for x in t:
        s1 = k.add(s1, k.cis(k.t(2) * x))
    for x in t:
        s2 = k.add(s2, k.cis(k.t(4) * x))
    ss = k.mul(s1, s1)
    g1 = k.scale(ss, k.t(1 / 16))
    return [g1[0], g1[1], k.sub(ss, s2)[0] * k.t(0.25)]


def euler(k: M, fn: str, a: list) -> list:
    """zyz_angles, u3_angles, zxz_angles: [theta, phi, lambda, phase]."""
    u = k.check_unitary("u", a, 2)
    det = k.sub(k.mul(u[0][0], u[1][1]), k.mul(u[0][1], u[1][0]))
    a0 = k.arg(det) * k.half
    w = k.cis(-a0)
    v10, v11 = k.mul(w, u[1][0]), k.mul(w, u[1][1])
    theta = k.t(2) * np.arctan2(k.cabs(u[1][0]), k.cabs(u[0][0]))
    p = k.zero if k.is_zero(v11) else k.arg(v11)
    mz = k.mul_i(v10) if fn == "zxz_angles" else v10
    m = k.zero if k.is_zero(v10) else k.arg(mz)
    phi, lam, phase = p + m, p - m, a0
    if phi > k.pi:
        phi, phase = phi - k.tau, phase + k.pi
    if phi <= -k.pi:
        phi, phase = phi + k.tau, phase + k.pi
    if lam > k.pi:
        lam, phase = lam - k.tau, phase + k.pi
    if lam <= -k.pi:
        lam, phase = lam + k.tau, phase + k.pi
    if phase > k.pi:
        phase = phase - k.tau
    if fn == "u3_angles":
        phase = phase - (phi + lam) * k.half
        if phase > k.pi:
            phase = phase - k.tau
        if phase <= -k.pi:
            phase = phase + k.tau
    return [theta, phi, lam, phase]


def _slice_pair(k: M, d: int, a: list) -> tuple:
    """Return the checked unitaries u, v as flat element lists."""
    n = 2 * d * d
    us = []
    for j, name in enumerate(("u", "v")):
        vals = a[j * n : (j + 1) * n]
        if len(vals) != n:
            msg = "InvalidInput"
            raise MirrorError(msg, name)
        us.append(k.check_unitary(name, vals, d))
    return [z for row in us[0] for z in row], [z for row in us[1] for z in row]


def _slice_phase(k: M, fn: str, scal: tuple, vecs: tuple) -> list:
    """Return the phase-aligned distances."""
    nn, aa, t = scal
    uu, vv = vecs
    w = k.c(1.0) if aa == 0 else k.scale(k.conj(t), k.one / aa)
    d2 = k.zero
    for x, y in zip(uu, vv, strict=True):
        d2 = d2 + k.norm_sqr(k.sub(x, k.mul(w, y)))
    if fn == "phase_invariant_distance":
        return [np.sqrt(d2)]
    if fn == "average_gate_infidelity":
        return [((d2 * k.half) * (nn + aa)) / (nn * (nn + k.one))]
    raise KeyError(fn)


def slices(k: M, fn: str, d: int, a: list) -> list:
    """unitarity_defect, trace_overlap, the fidelities and the distances."""
    if not 1 <= d <= 16:
        msg = "InvalidInput"
        raise MirrorError(msg, "d")
    if fn == "unitarity_defect":
        if len(a) != 2 * d * d:
            msg = "InvalidInput"
            raise MirrorError(msg, "u")
        k.check_finite("u", a)
        return [k.defect(k.mat(a, d))]
    uu, vv = _slice_pair(k, d, a)
    t = k.c(0.0)
    for x, y in zip(uu, vv, strict=True):
        t = k.add(t, k.mul(k.conj(x), y))
    if fn == "trace_overlap":
        return [t[0], t[1]]
    aa = k.cabs(t)
    nn = k.t(d)
    if fn == "process_fidelity":
        return [(aa / nn) * (aa / nn)]
    if fn == "average_gate_fidelity":
        return [(nn * ((aa / nn) * (aa / nn)) + k.one) / (nn + k.one)]
    if fn == "frobenius_distance":
        s = k.zero
        for x, y in zip(uu, vv, strict=True):
            s = s + k.norm_sqr(k.sub(x, y))
        return [np.sqrt(s)]
    return _slice_phase(k, fn, (nn, aa, t), (uu, vv))


def kron_mags(k: M, a: list) -> list:
    """kron_factor: [|a00|, |a01|, |b00|, |b01|] by the method of the stub."""
    u = k.check_unitary("u", a, 4)
    x = k.polish(u)
    mx = max(k.cabs(z) for row in x for z in row)
    th = mx * k.t(0.99609375)
    i, j = next((i, j) for i in range(4) for j in range(4) if k.cabs(x[i][j]) >= th)
    p, r, q, s = i // 2, i % 2, j // 2, j % 2
    am = [[x[2 * pp + r][2 * qq + s] for qq in range(2)] for pp in range(2)]
    bm = [[x[2 * p + rr][2 * q + ss] for ss in range(2)] for rr in range(2)]
    fac = []
    for mm in (am, bm):
        dm = k.sub(k.mul(mm[0][0], mm[1][1]), k.mul(mm[0][1], mm[1][0]))
        z = k.scale(k.cis(k.arg(dm) * k.half), np.sqrt(k.cabs(dm)))
        inv = k.scale(k.conj(z), k.one / k.norm_sqr(z))
        fac.append([[k.mul(e, inv) for e in row] for row in mm])
    fa, fb = fac
    ph = k.arg(k.mul(x[i][j], k.conj(k.mul(fa[p][q], fb[r][s]))))
    w = k.cis(ph)
    res = k.zero
    for ii in range(4):
        for jj in range(4):
            e = k.sub(x[ii][jj], k.mul(w, k.mul(fa[ii // 2][jj // 2], fb[ii % 2][jj % 2])))
            res = k.t(np.inf) if not k.finite(e) else max(res, abs(e[0]), abs(e[1]))
    if not res <= k.tol:
        msg = "NoValue"
        raise MirrorError(msg)
    return [k.cabs(fa[0][0]), k.cabs(fa[0][1]), k.cabs(fb[0][0]), k.cabs(fb[0][1])]


def _run_special(k: M, _fn: str, args: list) -> list:
    x, g = special(k, args)
    return [*k.flat(x), g]


def _run_magic(k: M, fn: str, args: list) -> list:
    k.check_finite("u" if fn == "magic_basis" else "y", args)
    m = k.mat(args, 4)
    return k.flat(k.to_magic(m) if fn == "magic_basis" else k.from_magic(m))


_RUNNERS = {
    **dict.fromkeys(("rx", "ry", "rz", "u3", "canonical_gate", "kron"), gate),
    "special_unitary": _run_special,
    "magic_basis": _run_magic,
    "from_magic_basis": _run_magic,
    "symmetric_unitary_eigen": lambda k, _fn, a: sym_eigen(k, a),
    "weyl_chamber": lambda k, _fn, a: chamber(k, a),
    **dict.fromkeys(("zyz_angles", "u3_angles", "zxz_angles"), euler),
    **dict.fromkeys(("weyl_coordinates", "kak_decompose"), lambda k, _fn, a: weyl(k, a)),
    "makhlin_invariants": lambda k, _fn, a: makhlin(k, a),
    "makhlin_from_weyl": lambda k, _fn, a: makhlin_weyl(k, a),
    "kron_factor": lambda k, _fn, a: kron_mags(k, a),
}


def run(fn: str, ints: list, args: list, t: type) -> list:
    """Return the mirror value of a fixture row in the type t (raises MirrorError for an error)."""
    k = M(t)
    if fn in _RUNNERS:
        return _RUNNERS[fn](k, fn, args)
    return slices(k, fn, ints[0], args)
