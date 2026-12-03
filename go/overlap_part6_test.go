package unitary

import (
	"testing"

	"github.com/ricemath/ricemath-unitary-rust/go/internal/fixture"
)

func part6Replay[T Float](t *testing.T) {
	t.Helper()
	functions := []string{"unitarity_defect", "trace_overlap", "frobenius_distance", "phase_invariant_distance", "process_fidelity", "average_gate_fidelity", "average_gate_infidelity", "special_unitary", "magic_basis", "from_magic_basis"}
	counts := []int{11, 17, 17, 17, 17, 17, 17, 13, 5, 5}
	errors := []int{4, 4, 4, 4, 4, 4, 4, 2, 1, 1}
	total := 0
	for i, name := range functions {
		r := replay[T](t, name, func(_ string, ints []int, a []T) ([]T, error) { return part6Call(name, ints, a) })
		t.Logf("%s f32=%v: %+v", name, is32[T](), r)
		if r.rows != counts[i] || r.errorRows != errors[i] {
			t.Fatalf("%s counts: %+v", name, r)
		}
		total += r.rows
	}
	if total != 136 {
		t.Fatal("replay total", total)
	}
}

func part6Call[T Float](name string, ints []int, a []T) ([]T, error) {
	switch name {
	case "special_unitary":
		x, g, err := SpecialUnitary(m4(a))
		return append(flat4(x), g), err
	case "magic_basis":
		x, err := MagicBasis(m4(a))
		return flat4(x), err
	case "from_magic_basis":
		x, err := FromMagicBasis(m4(a))
		return flat4(x), err
	case "unitarity_defect":
		x, err := UnitarityDefect(ints[0], cm(a))
		return []T{x}, err
	}
	d := ints[0]
	left, right := split(a, 2*d*d)
	u, v := cm(left), cm(right)
	if name == "trace_overlap" {
		z, err := TraceOverlap(d, u, v)
		return []T{z.Re, z.Im}, err
	}
	funcs := map[string]func(int, []Complex[T], []Complex[T]) (T, error){"frobenius_distance": FrobeniusDistance[T], "phase_invariant_distance": PhaseInvariantDistance[T], "process_fidelity": ProcessFidelity[T], "average_gate_fidelity": AverageGateFidelity[T], "average_gate_infidelity": AverageGateInfidelity[T]}
	x, err := funcs[name](d, u, v)
	return []T{x}, err
}

func canonicalValues[T Float](c, e [3]T) ([]T, []error) {
	z, err := CanonicalOverlap(c, e)
	p, pe := CanonicalProcessFidelity(c, e)
	f, fe := CanonicalAverageGateInfidelity(c, e)
	return []T{z.Re, z.Im, p, f}, []error{err, pe, fe}
}

func part6Data[T Float](t *testing.T, name string, count int) {
	t.Helper()
	suffix := ""
	if is32[T]() {
		suffix = "_f32"
	}
	table := must(fixture.Read("../tests/data/" + name + suffix + ".tsv"))
	if len(table.Rows) != count {
		t.Fatal(name, "row count", len(table.Rows))
	}
	errorRows := 0
	for _, row := range table.Rows {
		field := func(s string) string { return row[table.Col(s)] }
		a := args[T](field("args"))
		var y []T
		var errs []error
		if name == "canonical_fidelity" {
			y, errs = canonicalValues([3]T(a[:3]), [3]T(a[3:]))
		} else {
			var x T
			var err error
			if field("function") == "diamond_distance_from_phases" {
				x, err = DiamondDistanceFromPhases(a)
			} else {
				x, err = DiamondDistanceOneQubit(m2(a), m2(a[8:]))
			}
			y, errs = []T{x}, []error{err}
		}
		if field("error") != "-" {
			errorRows++
			for _, err := range errs {
				if !errorMatches(err, field("error")) {
					t.Fatalf("%s %s: %v", name, field("case"), err)
				}
			}
			continue
		}
		for _, err := range errs {
			if err != nil {
				t.Fatal(name, field("case"), err)
			}
		}
		o, x, k, s := nums(field("o")), nums(field("x")), nums(field("k")), nums(field("scale"))
		for i, v := range y {
			bound := k[i] * eps[T]() * s[i]
			if !within(float64(abs(float64(v)-o[i])), bound) || !within(float64(abs(float64(v)-x[i])), bound+float64(abs(o[i]-x[i]))) {
				t.Fatalf("%s %s[%d]: %g want %g bound %g", name, field("case"), i, v, o[i], bound)
			}
		}
	}
	t.Logf("%s f32=%v: rows=%d errorRows=%d", name, is32[T](), count, errorRows)
}

// Given generated oracle rows, replay every supported function in both precisions.
func TestAverageGateFidelityFrobeniusDistanceReplay(t *testing.T) {
	part6Replay[float64](t)
	part6Replay[float32](t)
}

func TestDiamondDistanceFromPhasesDiamondDistanceOneQubitReplay(t *testing.T) {
	part6Data[float64](t, "diamond", 49)
	part6Data[float32](t, "diamond", 49)
}

func TestCanonicalOverlapCanonicalProcessFidelityCanonicalAverageGateInfidelityReplay(t *testing.T) {
	part6Data[float64](t, "canonical_fidelity", 26)
	part6Data[float32](t, "canonical_fidelity", 26)
}
