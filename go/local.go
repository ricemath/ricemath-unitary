package unitary

// KronFactor returns u=exp(i Phase) kron(A,B), A,B in SU(2), Phase in radians,
// factoring the unitary polar factor. InvalidInputError names nonfinite/nonunitary u;
// NoValueError reports failed polish or componentwise product residual above 2^-10.
func KronFactor[T Float](u Mat4[T]) (LocalFactors[T], error) {
	var f LocalFactors[T]
	if err := checkUnitary("u", 4, gateEntries4(u)); err != nil {
		return f, err
	}
	x, err := polish[T, [4]Complex[T]](u)
	if err != nil {
		return f, err
	}
	i, j, ok := productPivot(x)
	if !ok {
		return f, noValue("no product pivot")
	}
	p, r, q, s := i/2, i%2, j/2, j%2
	for ii := 0; ii < 2; ii++ {
		for jj := 0; jj < 2; jj++ {
			f.A[ii][jj] = x[2*ii+r][2*jj+s]
			f.B[ii][jj] = x[2*p+ii][2*q+jj]
		}
	}
	normalizeProduct(&f.A)
	normalizeProduct(&f.B)
	f.Phase = x[i][j].Mul(f.A[p][q].Mul(f.B[r][s]).Conj()).Arg()
	w := ComplexCis(f.Phase)
	var difference Mat4[T]
	for ii := range difference {
		for jj := range difference[ii] {
			product := f.A[ii/2][jj/2].Mul(f.B[ii%2][jj%2])
			difference[ii][jj] = x[ii][jj].Sub(w.Mul(product))
		}
	}
	if maxPart[T, [4]Complex[T]](difference) <= unitaryTolerance[T]() {
		return f, nil
	}
	return LocalFactors[T]{}, noValue("not a product of one-qubit operators")
}

func productPivot[T Float](x Mat4[T]) (row, col int, ok bool) {
	var mx T
	for _, row := range x {
		for _, z := range row {
			mx = fmax(mx, z.Abs())
		}
	}
	threshold := mx * T(.99609375)
	for i, row := range x {
		for j, z := range row {
			if z.Abs() >= threshold {
				return i, j, true
			}
		}
	}
	return 0, 0, false
}

func normalizeProduct[T Float](m *Mat2[T]) {
	dm := m[0][0].Mul(m[1][1]).Sub(m[0][1].Mul(m[1][0]))
	z := ComplexCis(dm.Arg() * T(.5)).Scale(sqrt(dm.Abs()))
	inverse := z.Conj().Scale(T(1) / z.NormSqr())
	for i := range m {
		for j := range m[i] {
			m[i][j] = m[i][j].Mul(inverse)
		}
	}
}

// OperatorSchmidtFromWeyl returns descending normalized Schmidt coefficients,
// sqrt(ca² cb² cc²+sa² sb² sc²) and the three axis permutations, dimensionless.
// Angles c are radians; InvalidInputError names nonfinite c, with no chamber restriction.
func OperatorSchmidtFromWeyl[T Float](c [3]T) ([4]T, error) {
	for _, v := range c {
		if err := checkFinite("c", v); err != nil {
			return [4]T{}, err
		}
	}
	var cs, ss [3]T
	for i, v := range c {
		cs[i] = cos(v) * cos(v)
		ss[i] = sin(v) * sin(v)
	}
	a, b, d := cs[0], cs[1], cs[2]
	x, y, z := ss[0], ss[1], ss[2]
	s := [4]T{
		sqrt(T(T(a*b)*d) + T(T(x*y)*z)), sqrt(T(T(a*y)*z) + T(T(x*b)*d)),
		sqrt(T(T(x*b)*z) + T(T(a*y)*d)), sqrt(T(T(x*y)*d) + T(T(a*b)*z)),
	}
	for i := 1; i < 4; i++ {
		for j := i; j > 0 && s[j] > s[j-1]; j-- {
			s[j], s[j-1] = s[j-1], s[j]
		}
	}
	return s, nil
}

// OperatorEntanglementFromWeyl returns dimensionless 1-sum s_k^4 from Schmidt coefficients.
// Angles c are radians; InvalidInputError names nonfinite c.
func OperatorEntanglementFromWeyl[T Float](c [3]T) (T, error) {
	s, err := OperatorSchmidtFromWeyl(c)
	if err != nil {
		return 0, err
	}
	var sum T
	for _, v := range s {
		sum += T(T(T(v*v)*v) * v)
	}
	return T(1) - sum, nil
}

// OperatorEntanglement returns dimensionless 1-Tr((R R†)^2)/16 for the reshuffled polar factor.
// InvalidInputError names nonfinite/nonunitary u; NoValueError reports failed polish.
func OperatorEntanglement[T Float](u Mat4[T]) (T, error) {
	if err := checkUnitary("u", 4, gateEntries4(u)); err != nil {
		return 0, err
	}
	x, err := polish[T, [4]Complex[T]](u)
	if err != nil {
		return 0, err
	}
	var r Mat4[T]
	for i := range r {
		for j := range r[i] {
			r[i][j] = x[2*(i/2)+j/2][2*(i%2)+j%2]
		}
	}
	q := mul[T, [4]Complex[T]](r, adjoint[T, [4]Complex[T]](r))
	var purity T
	for _, row := range q {
		for _, z := range row {
			purity += z.NormSqr()
		}
	}
	return T(1) - purity/T(16), nil
}
