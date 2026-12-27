# Methods: fidelity

Inputs of `process_fidelity`, `average_gate_fidelity` and `average_gate_infidelity` (checked in
order, `InvalidInput`, names `"d"`, `"u"`, `"v"`): `d` in `1..=MAX_DIM`; `u` and `v` with `d*d`
finite entries that obey the unitarity rule. They call `trace_overlap`, `t = Tr(U^dagger V)`, and
`a = |t|` by `hypot`, `n = d`.

## process_fidelity
Definition: `F_pro = |Tr(U^dagger V)|^2 / d^2`, a number in `[0, 1]`. The code computes
`(a/n) * (a/n)`. It is 1 when `V = e^(i g) U`.

## average_gate_fidelity
Formula: `F_avg = (d F_pro + 1) / (d + 1)` (Nielsen 2002, Eq. (3), p. 1 of the arXiv PDF; place read
by the planner, 2026-12-26). `F_pro = |Tr(U^dagger V)|^2 / d^2` is the entanglement (process) fidelity
of `process_fidelity`. The code computes `(n * ((a/n)*(a/n)) + 1) / (n + 1)` with `n = d` and
`a = |t|`. The result lies in `[1/(d+1), 1]`. The source states the formula for a general quantum
operation; the code uses it for two unitaries only, for which `F_pro` is the value above.

## average_gate_infidelity
Formula: `1 - F_avg = d (1 - F_pro) / (d + 1) = (d^2 - |t|^2) / (d (d + 1))`, from the formula of
`average_gate_fidelity` (Nielsen 2002, Eq. (3), p. 1 of the arXiv PDF; place read by the planner,
2026-12-26). For `d = 4` this is `4 (1 - F_pro) / 5`. The code uses a form that keeps digits for nearly
equal operators. Identity: `d^2 - |t|^2 = (d - |t|)(d + |t|)` and
`D2 = sum_k |u_k - w v_k|^2 = 2 (d - |t|)` for unitary `u`, `v` and `w = conj(t)/|t|`. Steps: `w = 1`
when `a = 0`, else `conj(t)/a`; `D2` by summing `norm_sqr(u_k - w v_k)` in row-major order; when
`D2 <= n sqrt(eps)` and `a > 0`, the code recomputes `D2` from residuals that use exact products
(error-free transforms of products and sums) and removes the part of the residual along the global
phase; the result is `((D2/2) (n + a)) / (n (n + 1))`.

## canonical_overlap
Equation: `Tr(Can(c)^dagger Can(e))` for the canonical gates of `docs/methods/gates.md#canonical_gate`.
Derivation: `Can(c)^dagger Can(e) = Can(e - c)` (the generators commute), with `dx, dy, dz` the three
differences. By the block form of `Can` the trace is
`2 e^(i dz) cos(dx - dy) + 2 e^(-i dz) cos(dx + dy)`. Real part
`2 cos dz (cos(dx - dy) + cos(dx + dy)) = 4 cos dx cos dy cos dz`; imaginary part
`2 sin dz (cos(dx - dy) - cos(dx + dy)) = 4 sin dx sin dy sin dz`. The code returns
`(4 cos dx cos dy cos dz, 4 sin dx sin dy sin dz)`. Inputs: six finite numbers (`InvalidInput "c"` or
`"e"`); a non-finite result gives `NoValue`.

## canonical_process_fidelity
Equation: `|t|^2 / 16` (`d = 4`) with `t` of `canonical_overlap`:
`cos^2 dx cos^2 dy cos^2 dz + sin^2 dx sin^2 dy sin^2 dz`. The code computes this sum of two products.

## canonical_average_gate_infidelity
Formula: `F_avg = (d F_pro + 1)/(d + 1)` with `d = 4` (Nielsen 2002, Eq. (3), p. 1 of the arXiv PDF;
place read by the planner, 2026-12-26), so `1 - F_avg = 4 (1 - F_pro)/5`. The code writes `1 - F_pro` as
`sin^2 dx + cos^2 dx sin^2 dy + cos^2 dx cos^2 dy sin^2 dz - sin^2 dx sin^2 dy sin^2 dz` (an
identity from `cos^2 + sin^2 = 1`) and returns `4/5` times it.
