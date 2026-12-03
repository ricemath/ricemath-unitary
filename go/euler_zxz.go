package unitary

import "math"

// ZxzAngles extracts u = exp(i*Phase) Rz(Phi) Rx(Theta) Rz(Lambda), in radians.
// Theta is in [0,pi], other angles in (-pi,pi]; diagonal inputs give Phi=Lambda.
// The input is not polished. InvalidInputError names "u" for nonfinite entries
// or any component of u†u-I larger than 2^-10 in magnitude.
func ZxzAngles[T Float](u Mat2[T]) (EulerAngles[T], error) {
	if err := checkEulerUnitary(u); err != nil {
		return EulerAngles[T]{}, err
	}
	return extractEuler(u, true), nil
}

func checkEulerUnitary[T Float](u Mat2[T]) error {
	a := [4]Complex[T]{u[0][0], u[0][1], u[1][0], u[1][1]}
	return checkUnitary("u", 2, a[:])
}

func extractEuler[T Float](u Mat2[T], x bool) EulerAngles[T] {
	det := u[0][0].Mul(u[1][1]).Sub(u[0][1].Mul(u[1][0]))
	a0 := det.Arg() * T(.5)
	w := ComplexCis(-a0)
	v10, v11 := w.Mul(u[1][0]), w.Mul(u[1][1])
	theta := T(2) * atan2(u[1][0].Abs(), u[0][0].Abs())
	if x {
		v10 = v10.MulI()
	}
	p, m := eulerArg(v11), eulerArg(v10)
	phase := a0
	phi := wrapOuter(p+m, &phase)
	lambda := wrapOuter(p-m, &phase)
	if phase > T(math.Pi) {
		phase -= T(2 * math.Pi)
	}
	return EulerAngles[T]{theta, phi, lambda, phase}
}

// XyxAngles extracts u = exp(i*Phase) Rx(Phi) Ry(Theta) Rx(Lambda), in radians.
// Ranges and pole conventions follow ZxzAngles after Pauli coefficient permutation.
// InvalidInputError names "u" for nonfinite entries or a unitarity violation;
// validation precedes conjugation and the input is not polished.
func XyxAngles[T Float](u Mat2[T]) (EulerAngles[T], error) { return otherAngles(u, 0) }

// XzxAngles extracts u = exp(i*Phase) Rx(Phi) Rz(Theta) Rx(Lambda), in radians.
// Theta is in [0,pi], others in (-pi,pi]. Zero rotated u10 gives Phi=Lambda;
// zero rotated u11 gives Phi=-Lambda modulo wrapping with global phase adjustment.
// InvalidInputError names "u" for nonfinite entries or a unitarity violation.
// Validation precedes conjugation; the input is not polished.
func XzxAngles[T Float](u Mat2[T]) (EulerAngles[T], error) { return otherAngles(u, 1) }

// YzyAngles extracts u = exp(i*Phase) Ry(Phi) Rz(Theta) Ry(Lambda), in radians.
// Ranges and pole conventions follow XzxAngles after Pauli coefficient permutation.
// InvalidInputError names "u" for nonfinite entries or a unitarity violation;
// validation precedes conjugation and the input is not polished.
func YzyAngles[T Float](u Mat2[T]) (EulerAngles[T], error) { return otherAngles(u, 2) }

func otherAngles[T Float](u Mat2[T], basis int) (EulerAngles[T], error) {
	if err := checkEulerUnitary(u); err != nil {
		return EulerAngles[T]{}, err
	}
	a, b, c, d := u[0][0], u[0][1], u[1][0], u[1][1]
	t := a.Add(d).Scale(T(.5))
	x := b.Add(c).Scale(T(.5))
	y := b.Sub(c).MulI().Scale(T(.5))
	z := a.Sub(d).Scale(T(.5))
	outer, middle, third := y, z, x
	switch basis {
	case 0:
		outer, middle, third = x, y, z
	case 1:
		outer, middle, third = x, z, y.Neg()
	}
	return extractEuler(Mat2[T]{{t.Add(outer), middle.Sub(third.MulI())}, {middle.Add(third.MulI()), t.Sub(outer)}}, true), nil
}

// Preserve the low part of pi/2 at a vertical-axis rounding tie. Go's
// atan2 can otherwise choose the opposite side of an outer-angle branch cut.
func eulerArg[T Float](z Complex[T]) T {
	if !is32[T]() && abs(z.Im) > 0 && abs(z.Re) <= T(epsilon[T]()*abs(z.Im)) {
		correction := 6.123233995736766e-17 - math.Atan(float64(z.Re)/math.Abs(float64(z.Im)))
		return T(math.Copysign(math.Pi/2+correction, float64(z.Im)))
	}
	return z.Arg()
}
