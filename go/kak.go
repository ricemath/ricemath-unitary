package unitary

import "math"

// KakDecompose returns u=exp(i*Phase) kron(A0,A1) Can(C) kron(B0,B1)
// for the unitary polar factor, with SU(2) factors and chamber C in radians.
// InvalidInputError names u for nonfinite or nonunitary input;
// NoValueError reports polar or factorization failure.
func KakDecompose[T Float](u Mat4[T]) (KakDecomposition[T], error) {
	x, g, err := SpecialUnitary(u)
	if err != nil {
		return KakDecomposition[T]{}, err
	}
	k, err := kakFactor(x, g)
	if err != nil {
		return KakDecomposition[T]{}, noValue("KAK decomposition failed")
	}
	return k, nil
}

func kakFactor[T Float](x Mat4[T], g T) (KakDecomposition[T], error) {
	var zero KakDecomposition[T]
	y, err := MagicBasis(x)
	if err != nil {
		return zero, err
	}
	e, err := SymmetricUnitaryEigen(transposeProduct(y))
	if err != nil {
		return zero, err
	}
	r, err := WeylChamber(e.Phases)
	if err != nil {
		return zero, err
	}
	k1, k2, err := orthogonalFactors(y, e.O, r.Theta)
	if err != nil {
		return zero, err
	}
	left, err := Kron(kakIdentity[T](), kakIdentity[T]())
	if err != nil {
		return zero, err
	}
	right := left
	for _, step := range r.Moves[:r.Count] {
		if err = kakApply(step, &left, &right); err != nil {
			return zero, err
		}
	}
	l, err := KronFactor(mul[T, [4]Complex[T]](k1, left))
	if err != nil {
		return zero, err
	}
	rr, err := KronFactor(mul[T, [4]Complex[T]](right, k2))
	if err != nil {
		return zero, err
	}
	phase := g + l.Phase + rr.Phase
	turn := T(math.Pi) + T(math.Pi)
	for phase > T(math.Pi) {
		phase -= turn
	}
	for phase <= -T(math.Pi) {
		phase += turn
	}
	return KakDecomposition[T]{Phase: phase, A0: l.A, A1: l.B, C: r.C, B0: rr.A, B1: rr.B}, nil
}

func orthogonalFactors[T Float](y Mat4[T], o RealMat4[T], theta [4]T) (Mat4[T], Mat4[T], error) {
	var realO, transposed Mat4[T]
	for i := range realO {
		for j := range realO[i] {
			realO[i][j] = ComplexReal(o[i][j])
			transposed[i][j] = ComplexReal(o[j][i])
		}
	}
	left := mul[T, [4]Complex[T]](y, realO)
	for i := range left {
		for j, t := range theta {
			left[i][j] = ComplexReal(left[i][j].Mul(ComplexCis(t).Conj()).Re)
		}
	}
	k1, err := FromMagicBasis(left)
	if err != nil {
		return Mat4[T]{}, Mat4[T]{}, err
	}
	k2, err := FromMagicBasis(transposed)
	return k1, k2, err
}

func kakIdentity[T Float]() Mat2[T] {
	o, l := ComplexZero[T](), ComplexOne[T]()
	return Mat2[T]{{l, o}, {o, l}}
}

func kakPauli[T Float](axis int) Mat2[T] {
	o, l, i := ComplexZero[T](), ComplexOne[T](), NewComplex(T(0), T(1))
	switch axis {
	case 0:
		return Mat2[T]{{o, l}, {l, o}}
	case 1:
		return Mat2[T]{{o, i.Neg()}, {i, o}}
	default:
		return Mat2[T]{{l, o}, {o, l.Neg()}}
	}
}

func kakApply[T Float](step ChamberMove, left, right *Mat4[T]) error {
	switch step.Kind {
	case ChamberMoveNone:
		return nil
	case ChamberMoveShift:
		one := kakIdentity[T]()
		r, err := Kron(one, one)
		if err != nil {
			return err
		}
		p := kakPauli[T](step.Axis)
		pp, err := Kron(p, p)
		if err != nil {
			return err
		}
		switch (step.K%4 + 4) % 4 {
		case 1:
			r = scaleKak(pp, NewComplex(T(0), T(1)))
		case 2:
			r = scaleKak(r, ComplexReal(T(-1)))
		case 3:
			r = scaleKak(pp, NewComplex(T(0), T(-1)))
		}
		*right = mul[T, [4]Complex[T]](r, *right)
	case ChamberMoveSwap, ChamberMoveFlip:
		v, err := kakMoveGate[T](step)
		if err != nil {
			return err
		}
		*left = mul[T, [4]Complex[T]](*left, v)
		*right = mul[T, [4]Complex[T]](adjoint[T, [4]Complex[T]](v), *right)
	}
	return nil
}

func kakMoveGate[T Float](step ChamberMove) (Mat4[T], error) {
	if step.Kind == ChamberMoveFlip {
		axis := 0
		if step.I == 0 && step.J == 1 {
			axis = 2
		} else if step.I == 0 && step.J == 2 {
			axis = 1
		}
		ip := kakPauli[T](axis)
		for i := range ip {
			for j := range ip[i] {
				ip[i][j] = ip[i][j].MulI()
			}
		}
		return Kron(ip, kakIdentity[T]())
	}
	v, err := Rx(T(math.Pi / 2))
	if step.I == 0 && step.J == 1 {
		v, err = Rz(T(math.Pi / 2))
	} else if step.I == 0 && step.J == 2 {
		v, err = Ry(T(math.Pi / 2))
	}
	if err != nil {
		return Mat4[T]{}, err
	}
	return Kron(v, v)
}

func scaleKak[T Float](m Mat4[T], w Complex[T]) Mat4[T] {
	for i := range m {
		for j := range m[i] {
			m[i][j] = w.Mul(m[i][j])
		}
	}
	return m
}

// ThreeCnotAngles returns [pi/2-2*c2,2*c0-pi/2,pi/2-2*c1] in radians,
// without a chamber restriction. InvalidInputError names c for nonfinite input.
func ThreeCnotAngles[T Float](c [3]T) ([3]T, error) {
	for _, v := range c {
		if err := checkFinite("c", v); err != nil {
			return [3]T{}, err
		}
	}
	return [3]T{T(math.Pi/2) - T(2)*c[2], T(2)*c[0] - T(math.Pi/2), T(math.Pi/2) - T(2)*c[1]}, nil
}

// ThreeCnotCircuit evaluates (I x Rz(pi/2)) C21 (Rz(t1) x Ry(t2)) C12
// (I x Ry(t3)) C21 (Rz(-pi/2) x I), dimensionless, angles in radians.
// For ThreeCnotAngles(c) it equals exp(-i*pi/4)*Can(c).
// InvalidInputError names angles for nonfinite input.
func ThreeCnotCircuit[T Float](angles [3]T) (Mat4[T], error) {
	for _, v := range angles {
		if err := checkFinite("angles", v); err != nil {
			return Mat4[T]{}, err
		}
	}
	one := kakIdentity[T]()
	c12, err := Controlled(kakPauli[T](0))
	if err != nil {
		return Mat4[T]{}, err
	}
	c21 := c12
	swap := [4]int{0, 2, 1, 3}
	for i, p := range swap {
		for j, q := range swap {
			c21[i][j] = c12[p][q]
		}
	}
	locals, err := cnotLocals(angles)
	if err != nil {
		return Mat4[T]{}, err
	}
	u := locals[0]
	for _, gate := range [6]Mat4[T]{c21, locals[1], c12, locals[2], c21, locals[3]} {
		u = mul[T, [4]Complex[T]](u, gate)
	}
	return u, nil
}

func cnotLocals[T Float](angles [3]T) ([4]Mat4[T], error) {
	var out [4]Mat4[T]
	// A nil rotation is the identity; pairs follow the circuit's product order.
	rotations := [4][2]func(T) (Mat2[T], error){{nil, Rz[T]}, {Rz[T], Ry[T]}, {nil, Ry[T]}, {Rz[T], nil}}
	values := [4][2]T{{0, T(math.Pi / 2)}, {angles[0], angles[1]}, {0, angles[2]}, {-T(math.Pi / 2), 0}}
	for i, pair := range rotations {
		local := [2]Mat2[T]{kakIdentity[T](), kakIdentity[T]()}
		for j, rotation := range pair {
			if rotation != nil {
				m, err := rotation(values[i][j])
				if err != nil {
					return out, err
				}
				local[j] = m
			}
		}
		m, err := Kron(local[0], local[1])
		if err != nil {
			return out, err
		}
		out[i] = m
	}
	return out, nil
}

// Synthesize returns exp(i*phase) kron(a0,a1) circuit kron(b0,b1), equal
// to exp(-i*pi/4)*polar(u), dimensionless. Errors follow KakDecompose (u first).
func Synthesize[T Float](u Mat4[T]) (Mat4[T], error) {
	k, err := KakDecompose(u)
	if err != nil {
		return Mat4[T]{}, err
	}
	angles, err := ThreeCnotAngles(k.C)
	if err != nil {
		return Mat4[T]{}, err
	}
	circuit, err := ThreeCnotCircuit(angles)
	if err != nil {
		return Mat4[T]{}, err
	}
	left, err := Kron(k.A0, k.A1)
	if err != nil {
		return Mat4[T]{}, err
	}
	right, err := Kron(k.B0, k.B1)
	if err != nil {
		return Mat4[T]{}, err
	}
	return scaleKak(mul[T, [4]Complex[T]](mul[T, [4]Complex[T]](left, circuit), right), ComplexCis(k.Phase)), nil
}
