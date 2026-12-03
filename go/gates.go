package unitary

func gateHalf[T Float](theta T) (T, T) { h := theta * T(.5); return cos(h), sin(h) }

// Rx returns exp(-i theta X/2), theta in radians; InvalidInputError names nonfinite theta.
func Rx[T Float](theta T) (Mat2[T], error) {
	if err := checkFinite("theta", theta); err != nil {
		return Mat2[T]{}, err
	}
	c, s := gateHalf(theta)
	d, o := ComplexReal(c), NewComplex(T(0), -s)
	return Mat2[T]{{d, o}, {o, d}}, nil
}

// Ry returns exp(-i theta Y/2), theta in radians; InvalidInputError names nonfinite theta.
func Ry[T Float](theta T) (Mat2[T], error) {
	if err := checkFinite("theta", theta); err != nil {
		return Mat2[T]{}, err
	}
	c, s := gateHalf(theta)
	return Mat2[T]{{ComplexReal(c), ComplexReal(-s)}, {ComplexReal(s), ComplexReal(c)}}, nil
}

// Rz returns diag(exp(-i theta/2),exp(i theta/2)), radians; InvalidInputError names nonfinite theta.
func Rz[T Float](theta T) (Mat2[T], error) {
	if err := checkFinite("theta", theta); err != nil {
		return Mat2[T]{}, err
	}
	c, s := gateHalf(theta)
	return Mat2[T]{{NewComplex(c, -s), {}}, {{}, NewComplex(c, s)}}, nil
}

// U3 returns [[c,-exp(i lambda)s],[exp(i phi)s,exp(i(phi+lambda))c]],
// c=cos(theta/2), s=sin(theta/2), radians; InvalidInputError names theta, phi, then lambda if nonfinite.
func U3[T Float](theta, phi, lambda T) (Mat2[T], error) {
	for _, a := range []struct {
		name string
		v    T
	}{{"theta", theta}, {"phi", phi}, {"lambda", lambda}} {
		if err := checkFinite(a.name, a.v); err != nil {
			return Mat2[T]{}, err
		}
	}
	c, s := gateHalf(theta)
	return Mat2[T]{{ComplexReal(c), ComplexCis(lambda).Scale(s).Neg()}, {ComplexCis(phi).Scale(s), ComplexCis(phi + lambda).Scale(c)}}, nil
}

// CanonicalGate returns exp(i(a XX+b YY+c ZZ)), angles in radians.
// InvalidInputError names the first nonfinite angle in a,b,c order.
func CanonicalGate[T Float](a, b, c T) (Mat4[T], error) {
	var m Mat4[T]
	for _, v := range []struct {
		name string
		v    T
	}{{"a", a}, {"b", b}, {"c", c}} {
		if err := checkFinite(v.name, v.v); err != nil {
			return m, err
		}
	}
	p := ComplexCis(c)
	q := p.Conj()
	d, s := a-b, a+b
	outer, ox := p.Scale(cos(d)), p.MulI().Scale(sin(d))
	inner, ix := q.Scale(cos(s)), q.MulI().Scale(sin(s))
	m[0][0], m[3][3], m[0][3], m[3][0] = outer, outer, ox, ox
	m[1][1], m[2][2], m[1][2], m[2][1] = inner, inner, ix, ix
	return m, nil
}

func gateEntries2[T Float](u Mat2[T]) []Complex[T] {
	return []Complex[T]{u[0][0], u[0][1], u[1][0], u[1][1]}
}

func gateEntries4[T Float](u Mat4[T]) []Complex[T] {
	var z [16]Complex[T]
	for i := range u {
		for j := range u[i] {
			z[4*i+j] = u[i][j]
		}
	}
	return z[:]
}

// Kron returns a tensor b, (2p+r,2q+s)=a[p][q]b[r][s], dimensionless.
// InvalidInputError names a then b for nonfinite entries; unitarity is not required.
func Kron[T Float](a, b Mat2[T]) (Mat4[T], error) {
	var m Mat4[T]
	if err := checkEntries("a", gateEntries2(a)); err != nil {
		return m, err
	}
	if err := checkEntries("b", gateEntries2(b)); err != nil {
		return m, err
	}
	for p := 0; p < 2; p++ {
		for q := 0; q < 2; q++ {
			for r := 0; r < 2; r++ {
				for s := 0; s < 2; s++ {
					m[2*p+r][2*q+s] = a[p][q].Mul(b[r][s])
				}
			}
		}
	}
	return m, nil
}

func pauliPair[T Float](theta T, anti bool, signs [4]T) (Mat4[T], error) {
	var m Mat4[T]
	if err := checkFinite("theta", theta); err != nil {
		return m, err
	}
	c, s := gateHalf(theta)
	for i, sign := range signs {
		if anti {
			m[i][i] = ComplexReal(c)
			m[i][3-i] = NewComplex(T(0), -(s * sign))
		} else {
			m[i][i] = NewComplex(c, -(s * sign))
		}
	}
	return m, nil
}

// Rxx returns exp(-i theta XX/2), radians; InvalidInputError names nonfinite theta.
func Rxx[T Float](theta T) (Mat4[T], error) { return pauliPair(theta, true, [4]T{1, 1, 1, 1}) }

// Ryy returns exp(-i theta YY/2), radians; InvalidInputError names nonfinite theta.
func Ryy[T Float](theta T) (Mat4[T], error) { return pauliPair(theta, true, [4]T{-1, 1, 1, -1}) }

// Rzz returns exp(-i theta ZZ/2), radians; InvalidInputError names nonfinite theta.
func Rzz[T Float](theta T) (Mat4[T], error) { return pauliPair(theta, false, [4]T{1, -1, -1, 1}) }

// Cphase returns diag(1,1,1,exp(i phi)), radians; InvalidInputError names nonfinite phi.
func Cphase[T Float](phi T) (Mat4[T], error) {
	var m Mat4[T]
	if err := checkFinite("phi", phi); err != nil {
		return m, err
	}
	m[0][0], m[1][1], m[2][2], m[3][3] = ComplexOne[T](), ComplexOne[T](), ComplexOne[T](), ComplexCis(phi)
	return m, nil
}

// Fsim returns diag(1,[[cos(theta),-i sin(theta)],[-i sin(theta),cos(theta)]],exp(-i phi)).
// Angles are radians; InvalidInputError names nonfinite theta then phi.
func Fsim[T Float](theta, phi T) (Mat4[T], error) {
	var m Mat4[T]
	if err := checkFinite("theta", theta); err != nil {
		return m, err
	}
	if err := checkFinite("phi", phi); err != nil {
		return m, err
	}
	c, s := cos(theta), sin(theta)
	o := NewComplex(T(0), -s)
	m[0][0], m[1][1], m[2][2], m[1][2], m[2][1], m[3][3] = ComplexOne[T](), ComplexReal(c), ComplexReal(c), o, o, ComplexCis(-phi)
	return m, nil
}

// Controlled returns diag(I,u), dimensionless, qubit 0 controlling.
// InvalidInputError names u for nonfinite entries or componentwise unitarity defect above 2^-10.
func Controlled[T Float](u Mat2[T]) (Mat4[T], error) {
	var m Mat4[T]
	if err := checkUnitary("u", 2, gateEntries2(u)); err != nil {
		return m, err
	}
	m[0][0], m[1][1] = ComplexOne[T](), ComplexOne[T]()
	for p := 0; p < 2; p++ {
		for q := 0; q < 2; q++ {
			m[2+p][2+q] = u[p][q]
		}
	}
	return m, nil
}
