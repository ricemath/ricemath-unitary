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

func sxFunction[T Float](name string, u Mat2[T]) ([4]T, error) {
	if name == "zsx_angles" {
		return ZsxAngles(u)
	}
	return PsxAngles(u)
}

func sxOperator[T Float](name string, a []T) Mat2[T] {
	sx := Mat2[T]{{{Re: T(.5), Im: T(.5)}, {Re: T(.5), Im: T(-.5)}}, {{Re: T(.5), Im: T(-.5)}, {Re: T(.5), Im: T(.5)}}}
	z := func(angle T) Mat2[T] {
		if name == "zsx_angles" {
			return rotation('z', angle)
		}
		return Mat2[T]{{{Re: 1}, {}}, {{}, ComplexCis(angle)}}
	}
	return phaseMatrix(mul2(z(a[0]), mul2(sx, mul2(z(a[1]), mul2(sx, z(a[2]))))), a[3])
}

func sxReplay[T Float](t *testing.T) {
	replayExtraEuler(t, "sx", func(n string, u Mat2[T]) ([]T, error) { a, err := sxFunction(n, u); return a[:], err }, sxOperator[T])
}
func TestZsxAnglesPsxAnglesReplay(t *testing.T) { sxReplay[float64](t); sxReplay[float32](t) }
func TestZsxAnglesPsxAnglesEndpointsWrapsAndF32Agreement(t *testing.T) {
	for _, name := range []string{"zsx_angles", "psx_angles"} {
		for _, theta := range []float64{0, 1e-7, .3, 1.7, math.Pi - 1e-6, math.Pi} {
			for _, phi := range []float64{-3, -.7, 0, 2.9} {
				u := u3Operator(EulerAngles[float64]{theta, phi, 1.2, 2.8})
				a := must(sxFunction(name, u))
				if !within(matrixResidual(u, sxOperator(name, a[:])), 128*eps[float64]()) {
					t.Fatal(name, "rebuild", a)
				}
				v := roundMatrix(u)
				b := must(sxFunction(name, v))
				if !within(matrixResidual(v, sxOperator(name, b[:])), 128*eps[float32]()) {
					t.Fatal(name, "f32 rebuild", b)
				}
				z, p := must(ZsxAngles(v)), must(PsxAngles(v))
				if !within(float64(abs(z[1]-p[1])), 8*eps[float32]()) {
					t.Fatal("middle angle mismatch")
				}
				if theta > 1e-5 && theta < math.Pi-1e-5 && math.Abs(phi) > 1e-5 {
					for i, x := range a {
						d := math.Abs(x - float64(b[i]))
						if !within(math.Min(d, math.Abs(d-2*math.Pi)), 256*eps[float32]()) {
							t.Fatal(name, "precision mismatch", a, b)
						}
					}
				}
			}
		}
	}
}
