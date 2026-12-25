# Methods: euler_zyz

Input (checked first): a 2 x 2 matrix `u` with finite entries that obeys the unitarity rule
(`InvalidInput "u"` otherwise). The angles are functions of the entries of `u`, with no polish.
Units: radians. Ranges: `theta` in `[0, pi]`; `phi`, `lambda`, `phase` in `(-pi, pi]`.

## zyz_angles
Equation: `u = e^(i phase) Rz(phi) Ry(theta) Rz(lambda)` (the gates of `docs/methods/gates.md`).
Derivation: the product has the entries (see `u3` in that file)
`e^(i phase) [[c e^(-i(phi+lambda)/2), -s e^(-i(phi-lambda)/2)], [s e^(i(phi-lambda)/2), c e^(i(phi+lambda)/2)]]`
with `c = cos(theta/2) >= 0`, `s = sin(theta/2) >= 0`. Its determinant is `e^(2 i phase)`, so
`phase = arg(det u)/2` up to a multiple of `pi`. With `v = e^(-i phase) u`: `|u10| = s`, `|u00| = c`,
so `theta = 2 atan2(|u10|, |u00|)` (this form keeps the digits for small `theta`, where `2 acos |u00|`
does not). `arg v11 = (phi + lambda)/2 = p` and `arg v10 = (phi - lambda)/2 = m`, so `phi = p + m` and
`lambda = p - m`.
Steps: `det = u00 u11 - u01 u10`; `a0 = arg(det)/2`; `w = cis(-a0)`; `v10 = w u10`, `v11 = w u11`;
`p`, `m` as above, `0` when both parts of the value are 0; `phase = a0`. Wrap `phi` and then `lambda`:
if the angle is above `pi` subtract `2 pi`, if it is `<= -pi` add `2 pi`; each wrap adds `pi` to `phase`
because `Rz(x +- 2 pi) = -Rz(x)`. Finally if `phase > pi` subtract `2 pi`.
Special cases: `theta = 0` (`u10 = 0` exactly) gives `phi = lambda`; `u11 = 0` exactly gives
`lambda = -phi`. Angles near the ends of `(-pi, pi]` jump by `2 pi` under rounding.

## u3_angles
Equation: `u = e^(i phase) U3(theta, phi, lambda)`. Derivation: `U3 = e^(i(phi+lambda)/2) Rz Ry Rz`,
so the phase here is the `zyz_angles` phase minus `(phi + lambda)/2`. Steps: call `zyz_angles`;
`phase -= (phi + lambda)/2`; if `phase > pi` subtract `2 pi`; if `phase <= -pi` add `2 pi`.

## zsx_angles
Not complete (gap list). Returns four numbers `[a2, a1, lambda, phase]` for the form
`Rz(a2) SX Rz(a1) SX Rz(lambda)` (basis gates `Rz` and `SX`). Steps the code does: `e = u3_angles(u)`;
`a2 = wrap(phi + pi)` (a wrap adds `pi` to a work phase); `a1 = theta + pi` for `theta <= 0`, else
`theta - pi` (at least `-pi + eps pi`) and `pi` is added to the work phase; the phase is
`e.phase + (phi + lambda)/2 + pi/2` plus the work phase, reduced into `(-pi, pi]`. The identity behind
this form is not derived here and no source was read.

## psx_angles
Not complete (gap list). Same as `zsx_angles` for the form with phase gates; the phase is
`e.phase - (theta + pi)/2` reduced into `(-pi, pi]`. The identity is not derived here.
