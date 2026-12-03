package unitary

// MakhlinInvariants returns dimensionless [Re G1,Im G1,G2], G1=tr(m)^2/(16 det(u)),
// G2=Re((tr(m)^2-tr(m^2))/(4 det(u))), m=U_B^T U_B, without polishing.
// InvalidInputError names u for nonfinite entries or unitarity defect above 2^-10.
func MakhlinInvariants[T Float](u Mat4[T]) ([3]T, error) {
	if err := checkUnitary("u", 4, gateEntries4(u)); err != nil {
		return [3]T{}, err
	}
	y := toMagic(u)
	var m Mat4[T]
	for i := range m {
		for j := range m[i] {
			for k := 0; k < 4; k++ {
				m[i][j] = m[i][j].Add(y[k][i].Mul(y[k][j]))
			}
		}
	}
	tr, tr2 := ComplexZero[T](), ComplexZero[T]()
	for k := 0; k < 4; k++ {
		tr = tr.Add(m[k][k])
	}
	for i := range m {
		for j := range m[i] {
			tr2 = tr2.Add(m[i][j].Mul(m[j][i]))
		}
	}
	det := det4(u)
	q := det.Conj().Scale(T(1) / det.NormSqr())
	s := tr.Mul(tr)
	g1, g2 := s.Mul(q).Scale(T(1.0/16)), s.Sub(tr2).Mul(q).Scale(T(.25))
	return [3]T{g1.Re, g1.Im, g2.Re}, nil
}

// MakhlinFromWeyl returns dimensionless [Re(s1^2)/16,Im(s1^2)/16,Re(s1^2-s2)/4],
// s1=sum exp(2it), s2=sum exp(4it), t the four canonical phases, c in radians.
// InvalidInputError names c for nonfinite coordinates; no chamber restriction applies.
func MakhlinFromWeyl[T Float](c [3]T) ([3]T, error) {
	for _, v := range c {
		if err := checkFinite("c", v); err != nil {
			return [3]T{}, err
		}
	}
	a, b, d := c[0], c[1], c[2]
	phases := [4]T{a - b + d, a + b - d, -a - b - d, -a + b + d}
	s1, s2 := ComplexZero[T](), ComplexZero[T]()
	for _, p := range phases {
		s1 = s1.Add(ComplexCis(T(2) * p))
		s2 = s2.Add(ComplexCis(T(4) * p))
	}
	s := s1.Mul(s1)
	g1 := s.Scale(T(1.0 / 16))
	g2 := s.Sub(s2).Re * T(.25)
	return [3]T{g1.Re, g1.Im, g2}, nil
}

// EntanglingPowerFromWeyl returns (2/9)(sum s_i-sum s_i s_j), s_i=sin(2c_i)^2.
// The result is dimensionless, c in radians; InvalidInputError names nonfinite c.
func EntanglingPowerFromWeyl[T Float](c [3]T) (T, error) {
	for _, v := range c {
		if err := checkFinite("c", v); err != nil {
			return 0, err
		}
	}
	var s [3]T
	for i, v := range c {
		x := sin(T(2) * v)
		s[i] = x * x
	}
	a, b, d := s[0], s[1], s[2]
	return T(2.0/9) * ((a + b + d) - (T(a*b) + T(b*d) + T(d*a))), nil
}

// EntanglingPower returns dimensionless (2/9)(1-|G1|), using supplied entries.
// InvalidInputError names nonfinite or nonunitary u; accepted rounded inputs are not polished.
func EntanglingPower[T Float](u Mat4[T]) (T, error) {
	g, err := MakhlinInvariants(u)
	if err != nil {
		return 0, err
	}
	return T(2.0/9) * (T(1) - hypot(g[0], g[1])), nil
}

// LocallyEquivalent tests max |G(u)-G(v)| <= tol, a dimensionless absolute tolerance.
// InvalidInputError checks nonfinite/nonunitary u then v, then finite nonnegative tol.
func LocallyEquivalent[T Float](u, v Mat4[T], tol T) (bool, error) {
	if err := checkUnitary("u", 4, gateEntries4(u)); err != nil {
		return false, err
	}
	if err := checkUnitary("v", 4, gateEntries4(v)); err != nil {
		return false, err
	}
	if err := checkFinite("tol", tol); err != nil {
		return false, err
	}
	if tol < 0 {
		return false, invalid("tol", "must be nonnegative")
	}
	a, err := MakhlinInvariants(u)
	if err != nil {
		return false, err
	}
	b, err := MakhlinInvariants(v)
	if err != nil {
		return false, err
	}
	for i, x := range a {
		if abs(x-b[i]) > tol {
			return false, nil
		}
	}
	return true, nil
}
