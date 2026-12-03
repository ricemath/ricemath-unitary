package unitary

import (
	"errors"
	"math"
	"testing"

	"github.com/ricemath/ricemath-unitary-rust/go/internal/fixture"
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

// replayExtraEuler uses the generated tables for the five newer Euler bases.
// Their X columns contain one scalar, rather than the main table's angle vector.
func replayExtraEuler[T Float](t *testing.T, group string, f func(string, Mat2[T]) ([]T, error), rebuild func(string, []T) Mat2[T]) {
	t.Helper()
	suffix := ""
	if is32[T]() {
		suffix = "_f32"
	}
	table := must(fixture.Read("../tests/data/euler_" + group + suffix + ".tsv"))
	reports := map[string]replayReport{}
	for _, row := range table.Rows {
		name := row[0]
		r := reports[name]
		r.rows++
		u := m2(args[T](row[2]))
		y, err := f(name, u)
		if row[3] != "-" {
			r.errorRows++
			if !errorMatches(err, row[3]) {
				t.Errorf("%s %s: %v", name, row[1], err)
			}
			reports[name] = r
			continue
		}
		if err != nil {
			t.Fatal(name, row[1], err)
		}
		checkExtraValue(t, group, row, u, y, rebuild(name, y), &r)
		reports[name] = r
	}
	expected := 3
	if group == "sx" {
		expected = 2
	}
	if len(reports) != expected {
		t.Fatal("missing functions", reports)
	}
	for name, r := range reports {
		t.Logf("%s float32=%v: %+v", name, is32[T](), r)
		if r.rows-r.errorRows < 15 || r.errorRows != 3 || r.xRows < 5 {
			t.Fatal(name, r)
		}
	}
}

func matrixResidual[T Float](a, b Mat2[T]) float64 {
	var e float64
	for i := range a {
		for j := range a[i] {
			e = math.Max(e, float64(a[i][j].Sub(b[i][j]).Abs()))
		}
	}
	return e
}

func otherReplay[T Float](t *testing.T) {
	fs := zxzFunctions[T]()
	replayExtraEuler(t, "other", func(n string, u Mat2[T]) ([]T, error) { e, err := fs[n](u); return eulerValues(e), err }, func(n string, a []T) Mat2[T] { return eulerOperator(n[:3], EulerAngles[T]{a[0], a[1], a[2], a[3]}) })
}

func TestXyxAnglesXzxAnglesYzyAnglesReplay(t *testing.T) {
	otherReplay[float64](t)
	otherReplay[float32](t)
}

func TestXyxAnglesXzxAnglesYzyAnglesEndpointsAndF32Agreement(t *testing.T) {
	for name, f := range zxzFunctions[float64]() {
		if name == "zxz_angles" {
			continue
		}
		f32 := zxzFunctions[float32]()[name]
		basis := name[:3]
		for _, theta := range []float64{0, 1e-7, .3, 1.7, math.Pi - 1e-6, math.Pi} {
			u := eulerOperator(basis, EulerAngles[float64]{theta, -.7, 1.2, .4})
			a := must(f(u))
			assertEulerRebuild(t, basis, u, a)
			v := roundMatrix(u)
			b := must(f32(v))
			assertEulerRebuild(t, basis, v, b)
			if theta > 1e-5 && theta < math.Pi-1e-5 {
				compareEuler(t, a, b)
			}
		}
		u := Mat2[float64]{{{Re: 1.0003}, {Re: .0003, Im: -.0003}}, {{Re: .0003, Im: .0003}, {Re: 1.0001}}}
		if _, err := f(u); err != nil {
			t.Fatal("C4 before conjugation", name, err)
		}
		for _, e := range []EulerAngles[float64]{must(f(rotation(basis[0], .8)))} {
			if abs(e.Theta) > 0 || abs(e.Phi-e.Lambda) > 0 {
				t.Fatal("diagonal convention", name, e)
			}
		}
	}
}

func checkExtraRanges[T Float](t *testing.T, group, name, kind string, y []T) {
	t.Helper()
	for i, a := range y {
		lower := a > -T(math.Pi)
		if group == "other" && i == 0 {
			lower = a >= 0
		}
		if !(lower && a <= T(math.Pi)) {
			t.Errorf("%s %s range %v", name, kind, y)
		}
	}
}

func checkExtraValue[T Float](t *testing.T, group string, row []string, u Mat2[T], y []T, rebuilt Mat2[T], r *replayReport) {
	t.Helper()
	name := row[0]

	o := nums(row[4])
	unit := num(row[5]) * eps[T]()
	bound := num(row[6]) * unit
	delta := maxDiff(mapValues(y, func(a T) float64 { return float64(a) }), o)
	r.worst = math.Max(r.worst, delta/unit)
	if !within(delta, bound) {
		t.Errorf("%s %s: route O error %g bound %g got %v want %v", name, row[1], delta, bound, y, o)
	}
	checkExtraRanges(t, group, name, row[1], y)
	residual := matrixResidual(u, rebuilt)
	if !within(residual, 128*math.Max(eps[T](), eps[float32]())) {
		t.Errorf("%s %s rebuild %g", name, row[1], residual)
	}
	if row[7] != "-" {
		r.xRows++
		x := num(row[7])
		var e, b float64
		if group == "other" {
			e = math.Abs(float64(y[0]) - x)
			b = bound + math.Abs(o[0]-x)
		} else {
			e = math.Abs(residual - x)
			b = 8 * bound
		}
		if !within(e, b) {
			t.Errorf("%s %s: route X error %g bound %g", name, row[1], e, b)
		}
	}
}
