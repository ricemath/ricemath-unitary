package unitary

import (
	"math"
	"testing"

	"github.com/ricemath/ricemath-unitary-rust/go/internal/fixture"
)

func gateCall[T Float](name string, a []T) ([]T, error) {
	var m Mat2[T]
	var err error
	switch name {
	case "rx":
		m, err = Rx(a[0])
	case "ry":
		m, err = Ry(a[0])
	case "rz":
		m, err = Rz(a[0])
	case "u3":
		m, err = U3(a[0], a[1], a[2])
	default:
		return gate4Call(name, a)
	}
	return flat2(m), err
}

func gate4Call[T Float](name string, a []T) ([]T, error) {
	var m Mat4[T]
	var err error
	switch name {
	case "canonical_gate":
		m, err = CanonicalGate(a[0], a[1], a[2])
	case "kron":
		m, err = Kron(m2(a[:8]), m2(a[8:]))
	case "rxx":
		m, err = Rxx(a[0])
	case "ryy":
		m, err = Ryy(a[0])
	case "rzz":
		m, err = Rzz(a[0])
	case "cphase":
		m, err = Cphase(a[0])
	case "fsim":
		m, err = Fsim(a[0], a[1])
	case "controlled":
		m, err = Controlled(m2(a))
	default:
		panic(name)
	}
	return flat4(m), err
}

// Replay the generated O/X bounds and typed argument errors without changing fixtures.
func replayGateData[T Float](t *testing.T, file string, call func(string, []T) ([]T, error), want int) {
	t.Helper()
	if is32[T]() {
		file += "_f32"
	}
	table := must(fixture.Read("../tests/data/" + file + ".tsv"))
	report := replayReport{}
	for _, row := range table.Rows {
		field := func(n string) string { return row[table.Col(n)] }
		name := field("function")
		got, err := call(name, args[T](field("args")))
		report.rows++
		if field("error") != "-" {
			report.errorRows++
			if !errorMatches(err, field("error")) {
				t.Errorf("%s %s: want %s, got %v", file, name, field("error"), err)
			}
			continue
		}
		if err != nil {
			t.Errorf("%s %s: %v", file, name, err)
			continue
		}
		y := mapValues(got, func(v T) float64 { return float64(v) })
		o, x := nums(field("o")), nums(field("x"))
		unit := eps[T]() * num(field("scale"))
		bound := num(field("k")) * unit
		report.worst = math.Max(report.worst, maxDiff(y, o)/unit)
		if !within(maxDiff(y, o), bound) {
			t.Errorf("%s %s %s: O error %g bound %g", file, name, field("case"), maxDiff(y, o), bound)
		}
		if x != nil {
			report.xRows++
			if !within(maxDiff(y, x), bound+maxDiff(x, o)) {
				t.Errorf("%s %s: X mismatch", file, name)
			}
		}
	}
	t.Logf("%s: %+v", file, report)
	if report.rows != want {
		t.Fatalf("rows %d, want %d", report.rows, want)
	}
}

func gatesReplay[T Float](t *testing.T) {
	total := 0
	for _, name := range []string{"rx", "ry", "rz", "u3", "canonical_gate", "kron"} {
		r := replay[T](t, name, func(_ string, _ []int, a []T) ([]T, error) { return gateCall(name, a) })
		t.Logf("%s: %+v", name, r)
		total += r.rows
	}
	if total != 55 {
		t.Fatal(total)
	}
	replayGateData(t, "gates2", gateCall[T], 84)
}

func TestCanonicalGateControlledCphaseFsimKronReplay(t *testing.T) {
	gatesReplay[float64](t)
	gatesReplay[float32](t)
}

func TestRxInvalidArgument(t *testing.T) {
	for _, v := range []float64{math.NaN(), math.Inf(1), math.Inf(-1)} {
		_, err := Rx(v)
		if !errorMatches(err, "InvalidInput:theta") {
			t.Fatal(err)
		}
	}
}

func gateProperties[T Float](t *testing.T) {
	for _, v := range []T{0, T(1e-7), T(.3), T(-1.7), 3, 100, 1000} {
		for i, f := range []func(T) (Mat4[T], error){Rxx[T], Ryy[T], Rzz[T]} {
			c := [3]T{}
			c[i] = -v / 2
			u := must(f(v))
			want := must(CanonicalGate(c[0], c[1], c[2]))
			if !within(maxDiff4(u, want), 16*eps[T]()) {
				t.Fatal("rotation/canonical", i, v)
			}
		}
		for _, u := range []Mat4[T]{must(Rxx(v)), must(Ryy(v)), must(Rzz(v)), must(Cphase(v)), must(Fsim(v, T(.7))), must(Controlled(must(Rx(v))))} {
			if !within(defect4(u), 16*eps[T]()) {
				t.Fatal("unitarity", v)
			}
		}
		a, b := must(Rzz(v)), must(Rzz(T(.9)))
		if !within(maxDiff4(mul4(a, b), must(Rzz(v+T(.9)))), 1024*eps[T]()) {
			t.Fatal("Rzz addition")
		}
	}
	for _, a := range [][3]T{{T(.4), T(-1.1), T(2.3)}, {T(2.9), T(.7), T(.2)}, {T(1e-3), 3, -3}} {
		u := must(U3(a[0], a[1], a[2]))
		v := phaseMatrix(mul2(must(Rz(a[1])), mul2(must(Ry(a[0])), must(Rz(a[2])))), (a[1]+a[2])/2)
		if !within(maxDiff(flat2(u), flat2(v)), 8*eps[T]()) {
			t.Fatal("U3 composition")
		}
	}
	a, b := must(CanonicalGate(T(.3), T(-.2), T(1.1))), must(CanonicalGate(T(.25), T(.5), T(-.4)))
	if !within(maxDiff4(mul4(a, b), must(CanonicalGate(T(.55), T(.3), T(.7)))), 16*eps[T]()) ||
		!within(maxDiff4(mul4(a, b), mul4(b, a)), 16*eps[T]()) {
		t.Fatal("canonical group")
	}
	p, q, r, s := must(Rx(T(.3))), must(U3(T(1), T(.2), T(-.7))), must(Rz(T(2))), must(Ry(T(-.4)))
	if !within(maxDiff4(mul4(must(Kron(p, q)), must(Kron(r, s))), must(Kron(mul2(p, r), mul2(q, s)))), 16*eps[T]()) {
		t.Fatal("Kron product")
	}
	x := Mat2[T]{{{}, {Re: 1}}, {{Re: 1}, {}}}
	cnot := permutationGate[T]([4]int{0, 1, 3, 2})
	if !within(maxDiff4(must(Controlled(x)), cnot), 16*eps[T]()) {
		t.Fatal("CNOT")
	}
	cz := permutationGate[T]([4]int{0, 1, 2, 3})
	cz[3][3].Re = -1
	if !within(maxDiff4(must(Cphase(T(math.Pi))), cz), 16*eps[T]()) {
		t.Fatal("CZ")
	}
	iswap := permutationGate[T]([4]int{0, 2, 1, 3})
	iswap[1][2], iswap[2][1] = NewComplex(T(0), T(1)), NewComplex(T(0), T(1))
	if !within(maxDiff4(must(Fsim(T(-math.Pi/2), T(0))), iswap), 16*eps[T]()) {
		t.Fatal("iSWAP")
	}
}

func permutationGate[T Float](cols [4]int) Mat4[T] {
	var u Mat4[T]
	for i, j := range cols {
		u[i][j] = ComplexOne[T]()
	}
	return u
}

func TestCanonicalGateControlledCphaseFsimKronProperties(t *testing.T) {
	gateProperties[float64](t)
	gateProperties[float32](t)
}
