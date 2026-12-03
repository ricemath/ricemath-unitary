package unitary

import (
	"math"
	"testing"
)

func TestZyzAnglesU3AnglesReplay(t *testing.T) {
	replayEuler(t, "zyz_angles", ZyzAngles[float64])
	replayEuler(t, "zyz_angles", ZyzAngles[float32])
	replayEuler(t, "u3_angles", U3Angles[float64])
	replayEuler(t, "u3_angles", U3Angles[float32])
}
func knownEuler[T Float]() []EulerAngles[T] {
	return []EulerAngles[T]{{T(.3), T(.6), T(-.8), T(.4)}, {T(1.2), T(-1.1), T(.5), T(-.3)}, {T(2.9), T(-.7), T(-1.4), T(1.2)}, {T(1e-6), T(.9), T(-.2), 0}, {T(math.Pi) - T(1e-5), T(-1.6), T(1.3), T(-.9)}, {T(.3), T(1.5), T(.4), T(.7)}}
}
func u3Operator[T Float](e EulerAngles[T]) Mat2[T] {
	c, s := cos(e.Theta*T(.5)), sin(e.Theta*T(.5))
	return phaseMatrix(Mat2[T]{{{Re: c}, ComplexCis(e.Lambda).Scale(-s)}, {ComplexCis(e.Phi).Scale(s), ComplexCis(e.Phi + e.Lambda).Scale(c)}}, e.Phase)
}
func zyzDiagonals[T Float]() []Mat2[T] {
	return []Mat2[T]{rotation('z', T(.9)), rotation('z', T(-1.2)), {{{Re: 1}, {}}, {{}, {Im: 1}}}}
}
func assertZyzU3[T Float](t *testing.T, u Mat2[T]) {
	t.Helper()
	assertEulerRebuild(t, "zyz", u, must(ZyzAngles(u)))
	e := must(U3Angles(u))
	v := u3Operator(e)
	for i := range u {
		for j := range u[i] {
			if !within(float64(u[i][j].Sub(v[i][j]).Abs()), 64*eps[T]()) {
				t.Fatal("U3 rebuild", e)
			}
		}
	}
	for _, a := range []T{e.Phi, e.Lambda, e.Phase} {
		if !(a > -T(math.Pi) && a <= T(math.Pi)) {
			t.Fatal(e)
		}
	}
}
func zyzProperties[T Float](t *testing.T) {
	for _, e := range knownEuler[T]() {
		assertZyzU3(t, eulerOperator("zyz", e))
	}
	assertZyzU3(t, u3Operator(EulerAngles[T]{Theta: T(math.Pi / 2), Lambda: T(math.Pi)}))
	for _, u := range zyzDiagonals[T]() {
		assertZyzU3(t, u)
		for _, f := range []eulerFunc[T]{ZyzAngles[T], U3Angles[T]} {
			e := must(f(u))
			if !closeValue(e.Theta, T(0), 8) || !closeValue(e.Phi, e.Lambda, 8) {
				t.Fatal(e)
			}
		}
	}
	assertEulerInvalid(t, ZyzAngles[T])
	assertEulerInvalid(t, U3Angles[T])
}
func TestZyzAnglesU3AnglesRoutePF64(t *testing.T) { zyzProperties[float64](t) }
func TestZyzAnglesU3AnglesRoutePF32(t *testing.T) { zyzProperties[float32](t) }
func promoteMatrix(u Mat2[float32]) Mat2[float64] {
	var v Mat2[float64]
	for i := range u {
		for j := range u[i] {
			v[i][j] = NewComplex(float64(u[i][j].Re), float64(u[i][j].Im))
		}
	}
	return v
}
func TestZyzAnglesU3AnglesF32AgreesWithF64(t *testing.T) {
	a, b := knownEuler[float64](), knownEuler[float32]()
	for i, e := range a {
		u, v := eulerOperator("zyz", e), eulerOperator("zyz", b[i])
		compareEuler(t, must(ZyzAngles(u)), must(ZyzAngles(v)))
		compareEuler(t, must(U3Angles(u)), must(U3Angles(v)))
		compareZyzPromoted(t, v)
	}
	compareZyzPromoted(t, u3Operator(EulerAngles[float32]{Theta: float32(math.Pi / 2), Lambda: float32(math.Pi)}))
	d := zyzDiagonals[float32]()
	for i, u := range zyzDiagonals[float64]() {
		compareEuler(t, must(ZyzAngles(u)), must(ZyzAngles(d[i])))
		compareEuler(t, must(U3Angles(u)), must(U3Angles(d[i])))
		compareZyzPromoted(t, d[i])
	}
}
func compareZyzPromoted(t *testing.T, u Mat2[float32]) {
	t.Helper()
	v := promoteMatrix(u)
	compareEuler(t, must(ZyzAngles(v)), must(ZyzAngles(u)))
	compareEuler(t, must(U3Angles(v)), must(U3Angles(u)))
}
