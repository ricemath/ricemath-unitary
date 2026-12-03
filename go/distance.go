package unitary

import (
	"math"
	"sort"
)

// FrobeniusDistance returns sqrt(sum |u[k]-v[k]|²), dimensionless.
// InvalidInputError checks d, u, v in order: dimension 1..16, d*d finite entries,
// and unitarity defect at most 2^-10.
func FrobeniusDistance[T Float](d int, u, v []Complex[T]) (T, error) {
	if err := checkDim("d", d); err != nil {
		return 0, err
	}
	if err := checkSliceUnitary("u", d, u); err != nil {
		return 0, err
	}
	if err := checkSliceUnitary("v", d, v); err != nil {
		return 0, err
	}
	var sum T
	for k := range u {
		sum += u[k].Sub(v[k]).NormSqr()
	}
	return sqrt(sum), nil
}

func residualSquared[T Float](u, v []Complex[T], w Complex[T]) T {
	var sum T
	for k := range u {
		sum += u[k].Sub(w.Mul(v[k])).NormSqr()
	}
	return sum
}

func overlapPhase[T Float](t Complex[T]) Complex[T] {
	a := t.Abs()
	if a > 0 {
		return t.Conj().Scale(T(1) / a)
	}
	return ComplexOne[T]()
}

// PhaseInvariantDistance returns min_g ||U-exp(i*g)V||F, dimensionless.
// Residuals preserve accuracy near equality. InvalidInputError checks d, u, v
// in order for dimension 1..16, length, finite entries, and defect at most 2^-10.
func PhaseInvariantDistance[T Float](d int, u, v []Complex[T]) (T, error) {
	t, err := TraceOverlap(d, u, v)
	if err != nil {
		return 0, err
	}
	return sqrt(residualSquared(u, v, overlapPhase(t))), nil
}

// DiamondDistanceFromPhases returns 2*sin(a/2) if the shortest containing arc a
// is less than pi, otherwise 2. Phases are radians; the result is dimensionless
// in [0,2]. InvalidInputError names phases unless 1..16 finite phases are supplied.
func DiamondDistanceFromPhases[T Float](phases []T) (T, error) {
	if len(phases) == 0 || len(phases) > 16 {
		return 0, invalid("phases", "need 1 to 16 finite phases")
	}
	var buf [16]T
	tau := T(2 * math.Pi)
	for i, p := range phases {
		if !isFinite(p) {
			return 0, invalid("phases", "need 1 to 16 finite phases")
		}
		r := p - T(tau*floor(p/tau))
		if r >= tau || r < 0 {
			r = 0
		}
		buf[i] = r
	}
	used := buf[:len(phases)]
	sort.Slice(used, func(i, j int) bool { return used[i] < used[j] })
	gap := used[0] + tau - used[len(used)-1]
	for k := 1; k < len(used); k++ {
		gap = fmax(gap, used[k]-used[k-1])
	}
	arc := tau - gap
	if arc < T(math.Pi) {
		return T(2) * sin(arc*T(.5)), nil
	}
	return 2, nil
}

// DiamondDistanceOneQubit returns the diamond norm of the two unitary channels,
// dimensionless in [0,2], from the eigenphases of U†V.
// InvalidInputError checks u then v for finite entries and defect at most 2^-10.
func DiamondDistanceOneQubit[T Float](u, v Mat2[T]) (T, error) {
	if err := checkUnitary("u", 2, gateEntries2(u)); err != nil {
		return 0, err
	}
	if err := checkUnitary("v", 2, gateEntries2(v)); err != nil {
		return 0, err
	}
	w := mul[T, [2]Complex[T]](adjoint[T, [2]Complex[T]](u), v)
	tr := w[0][0].Add(w[1][1])
	det := w[0][0].Mul(w[1][1]).Sub(w[0][1].Mul(w[1][0]))
	h := tr.Scale(T(.5))
	q := w[0][0].Sub(w[1][1]).Scale(T(.5))
	disc := q.Mul(q).Add(w[0][1].Mul(w[1][0]))
	r := disc.Abs()
	s := ComplexZero[T]()
	if r > 0 {
		s = ComplexCis(disc.Arg() * T(.5)).Scale(sqrt(r))
	}
	if h.Conj().Mul(s).Re < 0 {
		s = s.Neg()
	}
	l1 := h.Add(s)
	n1 := l1.NormSqr()
	l2 := h.Sub(s)
	if n1 > 0 {
		l2 = det.Mul(l1.Conj()).Scale(T(1) / n1)
	}
	return DiamondDistanceFromPhases([]T{l1.Arg(), l2.Arg()})
}
