# Methods: euler_zxz

Input (checked first): a 2 x 2 matrix `u`, finite, obeying the unitarity rule (`InvalidInput "u"`).
Units: radians. Angles: `theta` in `[0, pi]`; `phi`, `lambda`, `phase` in `(-pi, pi]`.

## zxz_angles
Equation: `u = e^(i phase) Rz(phi) Rx(theta) Rz(lambda)`.
Derivation: `Rx(theta) = Rz(-pi/2) Ry(theta) Rz(pi/2)` (conjugation by a quarter turn about `z` takes
`Y` to `X`). So `Rz(phi) Rx(theta) Rz(lambda) = Rz(phi - pi/2) Ry(theta) Rz(lambda + pi/2)`: the ZXZ
angles are the ZYZ angles with `phi_zxz = phi_zyz + pi/2` and `lambda_zxz = lambda_zyz - pi/2`, and the
same `theta` and phase. The code does this through `m = arg(i v10) = arg(v10) + pi/2`
(`phi = p + m`, `lambda = p - m`), with `p = arg v11`, `v = e^(-i a0) u`, `a0 = arg(det u)/2` and
`theta = 2 atan2(|u10|, |u00|)` as in `docs/methods/euler_zyz.md#zyz_angles`. Wrap rule: a
`phi` or `lambda` above `pi` loses `2 pi`, one `<= -pi` gains `2 pi`, each wrap adds `pi` to the phase;
then `phase > pi` loses `2 pi`.

## xyx_angles
Equation: `u = e^(i phase) Rx(phi) Ry(theta) Rx(lambda)`. Derivation: write
`u = t I + x X + y Y + z Z`. Conjugation by the Clifford `V` with `V X V^dagger = Z`,
`V Y V^dagger = X`, `V Z V^dagger = Y` (a proper rotation of the axes) turns `Rx Ry Rx` into
`Rz Rx Rz` and keeps `t` and the phase. So the ZXZ angles of the matrix with the Z coefficient `x`,
the X coefficient `y` and the Y coefficient `z` are the wanted angles. The code forms
`t = (u00 + u11)/2`, `x = (u01 + u10)/2`, `y = i (u01 - u10)/2`, `z = (u00 - u11)/2`, builds
`t I + middle X + third Y + outer Z` with `(outer, middle, third) = (x, y, z)`, and calls the
`zxz` extraction without a second input check.

## xzx_angles
Same as `xyx_angles` with the Clifford `V X V^dagger = Z`, `V Z V^dagger = X`, `V Y V^dagger = -Y`
(a half turn): `(outer, middle, third) = (x, z, -y)`.

## yzy_angles
Same with `V Y V^dagger = Z`, `V Z V^dagger = X`, `V X V^dagger = Y`: `(outer, middle, third) = (y, z, x)`.
