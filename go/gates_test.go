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
