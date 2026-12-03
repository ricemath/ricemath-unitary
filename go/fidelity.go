package unitary

func canonicalTrig[T Float](c, e [3]T) ([3][2]T, error) {
	var out [3][2]T
	for i, coords := range [2][3]T{c, e} {
		for _, v := range coords {
			if err := checkFinite([2]string{"c", "e"}[i], v); err != nil {
				return out, err
			}
		}
	}
	for i := range out {
		v := e[i] - c[i]
		out[i] = [2]T{sin(v), cos(v)}
	}
	return out, nil
}

func canonicalResult[T Float](v T) (T, error) {
	if !isFinite(v) {
		return 0, noValue("non-finite canonical fidelity")
	}
	return v, nil
}

// CanonicalOverlap returns 4*(cos(a)cos(b)cos(d)+i*sin(a)sin(b)sin(d)),
// where (a,b,d)=e-c in radians. The overlap is dimensionless.
// InvalidInputError checks finite c then e; NoValueError reports nonfinite arithmetic.
func CanonicalOverlap[T Float](c, e [3]T) (Complex[T], error) {
	s, err := canonicalTrig(c, e)
	if err != nil {
		return ComplexZero[T](), err
	}
	re, err := canonicalResult(T(4) * T(T(s[0][1]*s[1][1])*s[2][1]))
	if err != nil {
		return ComplexZero[T](), err
	}
	im, err := canonicalResult(T(4) * T(T(s[0][0]*s[1][0])*s[2][0]))
	return NewComplex(re, im), err
}

// CanonicalProcessFidelity returns |Tr(Can(c)†Can(e))|²/16, dimensionless.
// Coordinates are radians. InvalidInputError checks finite c then e;
// NoValueError reports a nonfinite result.
func CanonicalProcessFidelity[T Float](c, e [3]T) (T, error) {
	s, err := canonicalTrig(c, e)
	if err != nil {
		return 0, err
	}
	sa, ca, sb, cb, sc, cc := s[0][0], s[0][1], s[1][0], s[1][1], s[2][0], s[2][1]
	return canonicalResult(T(T(T(T(T(ca*ca)*cb)*cb)*cc)*cc) + T(T(T(T(T(sa*sa)*sb)*sb)*sc)*sc))
}

// CanonicalAverageGateInfidelity returns 4/5 times (sa²+ca²*sb²+ca²*cb²*sc²-sa²*sb²*sc²),
// with s and c the sine and cosine of e-c in radians. The result is dimensionless.
// InvalidInputError checks finite c then e; NoValueError reports nonfinite arithmetic.
func CanonicalAverageGateInfidelity[T Float](c, e [3]T) (T, error) {
	s, err := canonicalTrig(c, e)
	if err != nil {
		return 0, err
	}
	sa2, ca2, sb2, cb2, sc2 := s[0][0]*s[0][0], s[0][1]*s[0][1], s[1][0]*s[1][0], s[1][1]*s[1][1], s[2][0]*s[2][0]
	v := sa2 + T(ca2*sb2) + T(T(ca2*cb2)*sc2) - T(T(sa2*sb2)*sc2)
	return canonicalResult(T(4) * v / T(5))
}

// ProcessFidelity returns (|Tr(U†V)|/d)², dimensionless.
// InvalidInputError checks d, u, v in order: dimension 1..16, d*d finite entries,
// and defect at most 2^-10.
func ProcessFidelity[T Float](d int, u, v []Complex[T]) (T, error) {
	t, err := TraceOverlap(d, u, v)
	if err != nil {
		return 0, err
	}
	a, n := t.Abs(), T(d)
	return (a / n) * (a / n), nil
}

// AverageGateFidelity returns (d*ProcessFidelity+1)/(d+1), dimensionless.
// InvalidInputError checks d, u, v in order: dimension 1..16, d*d finite entries,
// and defect at most 2^-10.
func AverageGateFidelity[T Float](d int, u, v []Complex[T]) (T, error) {
	t, err := TraceOverlap(d, u, v)
	if err != nil {
		return 0, err
	}
	a, n := t.Abs(), T(d)
	return (T(n*T((a/n)*(a/n))) + T(1)) / (n + T(1)), nil
}

// AverageGateInfidelity returns (D²/2)*(d+|Tr(U†V)|)/(d*(d+1)), dimensionless,
// using phase-aligned residuals D² to retain accuracy near equality.
// InvalidInputError checks d, u, v in order: dimension 1..16, d*d finite entries,
// and defect at most 2^-10.
func AverageGateInfidelity[T Float](d int, u, v []Complex[T]) (T, error) {
	t, err := TraceOverlap(d, u, v)
	if err != nil {
		return 0, err
	}
	a, n := t.Abs(), T(d)
	sum := residualSquared(u, v, overlapPhase(t))
	return (T(sum*T(.5)) * (n + a)) / (n * (n + T(1))), nil
}
