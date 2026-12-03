package unitary

import (
	"errors"
	"math"
	"testing"
)

type eulerFunc[T Float] func(Mat2[T]) (EulerAngles[T], error)

func eulerValues[T Float](e EulerAngles[T]) []T { return []T{e.Theta, e.Phi, e.Lambda, e.Phase} }
func zxzFunctions[T Float]() map[string]eulerFunc[T] {
	return map[string]eulerFunc[T]{"zxz_angles": ZxzAngles[T], "xyx_angles": XyxAngles[T], "xzx_angles": XzxAngles[T], "yzy_angles": YzyAngles[T]}
}
func rotation[T Float](axis byte, a T) Mat2[T] {
	c, s := cos(a*T(0.5)), sin(a*T(0.5))
	switch axis {
	case 'x':
		return Mat2[T]{{{Re: c}, {Im: -s}}, {{Im: -s}, {Re: c}}}
	case 'y':
		return Mat2[T]{{{Re: c}, {Re: -s}}, {{Re: s}, {Re: c}}}
	default:
		return Mat2[T]{{ComplexCis(-a * T(0.5)), {}}, {{}, ComplexCis(a * T(0.5))}}
	}
}
func phaseMatrix[T Float](u Mat2[T], phase T) Mat2[T] {
	for i := range u {
		for j := range u[i] {
			u[i][j] = ComplexCis(phase).Mul(u[i][j])
		}
	}
	return u
}
func eulerOperator[T Float](basis string, e EulerAngles[T]) Mat2[T] {
	return phaseMatrix(mul2(rotation(basis[0], e.Phi), mul2(rotation(basis[1], e.Theta), rotation(basis[2], e.Lambda))), e.Phase)
}
func assertEulerRebuild[T Float](t *testing.T, basis string, u Mat2[T], e EulerAngles[T]) {
	t.Helper()
	if !(e.Theta >= 0 && e.Theta <= T(math.Pi)) {
		t.Fatalf("theta out of range: %+v", e)
	}
	for _, a := range []T{e.Phi, e.Lambda, e.Phase} {
		if !(a > -T(math.Pi) && a <= T(math.Pi)) {
			t.Fatalf("angle out of range: %+v", e)
		}
	}
	v := eulerOperator(basis, e)
	for i := range u {
		for j := range u[i] {
			if !within(float64(u[i][j].Sub(v[i][j]).Abs()), 64*eps[T]()) {
				t.Fatalf("%s rebuild: %+v", basis, e)
			}
		}
	}
}
func assertEulerInvalid[T Float](t *testing.T, f eulerFunc[T]) {
	t.Helper()
	u := rotation('x', T(0.3))
	scaled := u
	for i := range scaled {
		for j := range scaled[i] {
			scaled[i][j] = scaled[i][j].Scale(T(1.01))
		}
	}
	for _, bad := range []T{T(math.NaN()), T(math.Inf(1)), T(math.Inf(-1))} {
		u[0][0].Re = bad
		checkEulerError(t, f, u, "each entry must be finite")
	}
	checkEulerError(t, f, scaled, "must be unitary")
}
func checkEulerError[T Float](t *testing.T, f eulerFunc[T], u Mat2[T], reason string) {
	t.Helper()
	_, err := f(u)
	var invalid *InvalidInputError
	if !errors.As(err, &invalid) || invalid.Name != "u" || invalid.Reason != reason {
		t.Fatalf("expected InvalidInput u %s, got %v", reason, err)
	}
}
func replayEuler[T Float](t *testing.T, name string, f eulerFunc[T]) {
	t.Helper()
	r := replay(t, name, func(_ string, _ []int, a []T) ([]T, error) { e, err := f(m2(a)); return eulerValues(e), err })
	t.Logf("%s float32=%v: %+v", name, is32[T](), r)
	if r.rows != 22 || r.errorRows != 2 {
		t.Fatalf("unexpected report: %+v", r)
	}
}
func TestZxzAnglesReplay(t *testing.T) {
	replayEuler(t, "zxz_angles", ZxzAngles[float64])
	replayEuler(t, "zxz_angles", ZxzAngles[float32])
}
func zxzProperties[T Float](t *testing.T) {
	for _, e := range []EulerAngles[T]{{T(.3), T(-1.1), T(2.3), T(.2)}, {T(1.2), T(2.4), T(-.7), T(-.4)}, {T(2.9), T(-2), T(-1.7), T(2.6)}, {T(1e-6), T(1.5), T(-2.5), T(-2.8)}, {T(math.Pi - 1e-5), T(-.4), T(.8), T(1.1)}, {T(.7), T(2.8), T(2.9), T(-1.9)}} {
		u := eulerOperator("zxz", e)
		assertEulerRebuild(t, "zxz", u, must(ZxzAngles(u)))
	}
	for _, p := range []T{-3, -1, 1, 3} {
		for _, l := range []T{-3, -1, 1, 3} {
			for _, a := range []T{-3, -1, 1, 3} {
				u := eulerOperator("zxz", EulerAngles[T]{T(.8), p, l, a})
				assertEulerRebuild(t, "zxz", u, must(ZxzAngles(u)))
			}
		}
	}
	h := T(1) / sqrt(T(2))
	u := Mat2[T]{{{Re: h}, {Re: h}}, {{Re: h}, {Re: -h}}}
	assertEulerRebuild(t, "zxz", u, must(ZxzAngles(u)))
}
func TestZxzAnglesRebuildAndStayInRange(t *testing.T) {
	zxzProperties[float64](t)
	zxzProperties[float32](t)
}
func zxzEndpoints[T Float](t *testing.T) {
	for _, u := range []Mat2[T]{{{{Re: 1}, {}}, {{}, {Re: 1}}}, {{{Re: 1}, {}}, {{}, {Re: -1}}}, {{{}, {Re: 1}}, {{Re: 1}, {}}}, {{{}, {Im: -1}}, {{Im: 1}, {}}}} {
		assertEulerRebuild(t, "zxz", u, must(ZxzAngles(u)))
	}
	for _, p := range []T{T(-2.4), 0, T(1.7)} {
		u := rotation('z', p)
		e := must(ZxzAngles(u))
		if abs(e.Theta) > 0 || abs(e.Phi-e.Lambda) > 0 {
			t.Fatal(e)
		}
		assertEulerRebuild(t, "zxz", u, e)
	}
}
func TestZxzAnglesExactEndpointsAndDiagonalConvention(t *testing.T) {
	zxzEndpoints[float64](t)
	zxzEndpoints[float32](t)
}
func TestZxzAnglesRejectsNaNAndNonunitaryInput(t *testing.T) {
	for _, f := range zxzFunctions[float64]() {
		assertEulerInvalid(t, f)
	}
	for _, f := range zxzFunctions[float32]() {
		assertEulerInvalid(t, f)
	}
}
func compareEuler(t *testing.T, a EulerAngles[float64], b EulerAngles[float32]) {
	t.Helper()
	for i, x := range eulerValues(a) {
		if !within(math.Abs(x-float64(eulerValues(b)[i])), 256*eps[float32]()) {
			t.Fatalf("precision mismatch: %+v %+v", a, b)
		}
	}
}
func roundMatrix(u Mat2[float64]) Mat2[float32] {
	var v Mat2[float32]
	for i := range u {
		for j := range u[i] {
			v[i][j] = NewComplex(float32(u[i][j].Re), float32(u[i][j].Im))
		}
	}
	return v
}
func TestZxzAnglesF32AgreesWithF64(t *testing.T) {
	for _, theta := range []float64{0, .3, 1.2, 2.9, 1e-6, math.Pi - 1e-5} {
		u := eulerOperator("zxz", EulerAngles[float64]{theta, -1.1, 2.3, .4})
		compareEuler(t, must(ZxzAngles(u)), must(ZxzAngles(roundMatrix(u))))
	}
}
