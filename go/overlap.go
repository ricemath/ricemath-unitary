package unitary

// UnitarityDefect returns max(|Re|, |Im|) over U†U-I, dimensionless.
// It checks d in 1..16, then u's length and finite entries; InvalidInputError names d or u.
// Unlike the other comparisons, u need not be unitary.
func UnitarityDefect[T Float](d int, u []Complex[T]) (T, error) {
	if err := checkDim("d", d); err != nil {
		return 0, err
	}
	if err := checkSlice("u", d, u); err != nil {
		return 0, err
	}
	return defect(d, u), nil
}

// TraceOverlap returns Tr(U†V)=sum conj(u[k])*v[k], dimensionless, in row-major order.
// InvalidInputError names d, u, then v for bad dimension, length, nonfinite entries,
// or defect exceeding 2^-10. The result is not divided by d.
func TraceOverlap[T Float](d int, u, v []Complex[T]) (Complex[T], error) {
	if err := checkDim("d", d); err != nil {
		return ComplexZero[T](), err
	}
	if err := checkSliceUnitary("u", d, u); err != nil {
		return ComplexZero[T](), err
	}
	if err := checkSliceUnitary("v", d, v); err != nil {
		return ComplexZero[T](), err
	}
	t := ComplexZero[T]()
	for k := 0; k < d*d; k++ {
		t = t.Add(u[k].Conj().Mul(v[k]))
	}
	return t, nil
}
