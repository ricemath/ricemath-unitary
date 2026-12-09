package unitary

import (
	"errors"
	"math"
	"testing"

	"github.com/ricemath/ricemath-unitary-rust/go/internal/fixture"
)

func part6Replay[T Float](t *testing.T) {
	t.Helper()
	functions := []string{"unitarity_defect", "trace_overlap", "frobenius_distance", "phase_invariant_distance", "process_fidelity", "average_gate_fidelity", "average_gate_infidelity", "special_unitary", "magic_basis", "from_magic_basis"}
	counts := []int{11, 17, 17, 17, 17, 17, 17, 13, 5, 5}
	wantErrors := []int{4, 4, 4, 4, 4, 4, 4, 2, 1, 1}
	total := 0
	for i, name := range functions {
		r := replay[T](t, name, func(_ string, ints []int, a []T) ([]T, error) { return part6Call(name, ints, a) })
		t.Logf("%s f32=%v: %+v", name, is32[T](), r)
		if r.rows != counts[i] || r.errorRows != wantErrors[i] {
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

func part6Eye[T Float](d int) []Complex[T] {
	return generate(d*d, func(i int) Complex[T] {
		if i/d == i%d {
			return ComplexOne[T]()
		}
		return ComplexZero[T]()
	})
}

func part6Phase[T Float](u []Complex[T], g T) []Complex[T] {
	return mapValues(u, func(z Complex[T]) Complex[T] { return ComplexCis(g).Mul(z) })
}

func part6Metrics[T Float]() []func(int, []Complex[T], []Complex[T]) (T, error) {
	return []func(int, []Complex[T], []Complex[T]) (T, error){FrobeniusDistance[T], PhaseInvariantDistance[T], ProcessFidelity[T], AverageGateFidelity[T], AverageGateInfidelity[T]}
}

func part6Check[T Float](t *testing.T, a, b T, k float64) {
	t.Helper()
	if !closeValue(a, b, k) {
		t.Fatalf("got %g want %g within %g eps", a, b, k)
	}
}

// Given exact identities and phase copies, comparisons retain the expected overlap and fidelity.
func part6IdentityProperties[T Float](t *testing.T) {
	t.Helper()
	for _, d := range []int{1, 2, 4, 8, 16} {
		u := part6Eye[T](d)
		part6Check(t, must(UnitarityDefect(d, u)), T(0), 0)
		part6Check(t, must(FrobeniusDistance(d, u, u)), T(0), 0)
		part6Check(t, must(PhaseInvariantDistance(d, u, u)), T(0), 0)
		for _, g := range []T{0, T(.5), T(math.Pi / 2), T(.7), T(-2.1), T(3)} {
			v := part6Phase(u, g)
			z := must(TraceOverlap(d, u, v)).Sub(ComplexCis(g).Scale(T(d)))
			part6Check(t, z.Abs(), T(0), 128)
			part6Check(t, must(PhaseInvariantDistance(d, u, v)), T(0), 64)
			part6Check(t, must(ProcessFidelity(d, u, v)), T(1), 64)
			part6Check(t, must(AverageGateFidelity(d, u, v)), T(1), 64)
			part6Check(t, must(AverageGateInfidelity(d, u, v)), T(0), 64)
		}
	}
	u := part6Eye[T](2)
	z := []Complex[T]{{Re: 1}, {}, {}, {Re: -1}}
	for _, f := range part6Metrics[T]()[:2] {
		part6Check(t, must(f(2, u, z)), T(2), 16)
	}
	opposite := part6Phase(u, T(math.Pi))
	part6Check(t, must(FrobeniusDistance(2, u, opposite)), T(2)*sqrt(T(2)), 16)
	part6Check(t, must(PhaseInvariantDistance(2, u, opposite)), T(0), 16)
}

// Given gate triples, distances are symmetric and satisfy the triangle inequality.
func part6MetricProperties[T Float](t *testing.T) {
	t.Helper()
	gates := [][]Complex[T]{cm(flat2(must(Rx(T(.8))))), cm(flat2(must(Ry(T(-1.2))))), cm(flat2(must(Rz(T(2.4)))))}
	for i, a := range gates {
		b, c := gates[(i+1)%3], gates[(i+2)%3]
		overlap := must(TraceOverlap(2, a, b)).Sub(must(TraceOverlap(2, b, a)).Conj())
		part6Check(t, overlap.Abs(), T(0), 4)
		for _, f := range part6Metrics[T]()[:2] {
			ab := must(f(2, a, b))
			part6Check(t, ab, must(f(2, b, a)), 16)
			if ab > must(f(2, a, c))+must(f(2, c, b))+T(16)*epsilon[T]() {
				t.Fatal("triangle inequality")
			}
		}
		if must(PhaseInvariantDistance(2, a, b)) > must(FrobeniusDistance(2, a, b))+T(16)*epsilon[T]() {
			t.Fatal("phase distance bound")
		}
	}
	u := part6Eye[T](2)
	for _, angle := range []T{T(.5), T(1e-6)} {
		v := cm(flat2(must(Rz(angle))))
		want := T(2) * sqrt(T(2)) * sin(angle/T(4))
		for _, f := range part6Metrics[T]()[:2] {
			if abs(must(f(2, u, v))-want) > T(64)*epsilon[T]()*want {
				t.Fatal("small rotation distance")
			}
		}
		s := sin(angle * T(.5))
		want = T(2.0/3) * T(s*s)
		if abs(must(AverageGateInfidelity(2, u, v))-want) > T(64)*epsilon[T]()*want {
			t.Fatal("small rotation infidelity")
		}
	}
}

func part6Pairs[T Float]() [][2][]Complex[T] {
	left := must(Kron(must(Rx(T(.25))), must(Ry(T(.5)))))
	right := must(Kron(must(Rz(T(.5))), must(Rx(T(.25)))))
	return [][2][]Complex[T]{
		{part6Eye[T](2), cm(flat2(must(Rz(T(1e-6)))))},
		{part6Eye[T](2), cm(flat2(must(Rz(T(.5)))))},
		{{{}, {Re: 1}, {Re: 1}, {}}, {{Re: 1}, {}, {}, {Re: -1}}},
		{cm(flat4(left)), cm(flat4(right))},
	}
}

// Given varied operator pairs, fidelities are symmetric, ordered, and sum with infidelity to one.
func part6FidelityProperties[T Float](t *testing.T) {
	t.Helper()
	for _, pair := range part6Pairs[T]() {
		u, v := pair[0], pair[1]
		d := int(math.Sqrt(float64(len(u))))
		for _, f := range part6Metrics[T]()[2:] {
			part6Check(t, must(f(d, u, v)), must(f(d, v, u)), 16)
		}
		pro, avg, inf := must(ProcessFidelity(d, u, v)), must(AverageGateFidelity(d, u, v)), must(AverageGateInfidelity(d, u, v))
		part6Check(t, avg+inf, T(1), 64)
		if pro < 0 || pro > avg || avg > 1 {
			t.Fatal("fidelities ordered", pro, avg)
		}
		phased := part6Phase(u, T(.5))
		part6Check(t, must(ProcessFidelity(d, u, phased)), T(1), 64)
	}
}

// Given invalid competing arguments, the first invalid argument has the Rust error type and name.
func part6Invalid[T Float](t *testing.T) {
	t.Helper()
	id := part6Eye[T](2)
	for _, v := range []T{T(math.NaN()), T(math.Inf(1)), T(2)} {
		bad := append([]Complex[T](nil), id...)
		bad[0] = ComplexReal(v)
		cases := []struct {
			d    int
			u, v []Complex[T]
			name string
		}{{0, bad, bad, "d"}, {17, id, id, "d"}, {2, bad, bad, "u"}, {2, id, bad, "v"}, {2, id[:3], id, "u"}, {2, id, id[:3], "v"}}
		for _, c := range cases {
			for _, f := range part6Metrics[T]() {
				_, err := f(c.d, c.u, c.v)
				part6InvalidName(t, err, c.name)
			}
			_, err := TraceOverlap(c.d, c.u, c.v)
			part6InvalidName(t, err, c.name)
		}
	}
	for _, c := range []struct {
		d    int
		u    []Complex[T]
		name string
	}{{-1, nil, "d"}, {0, nil, "d"}, {17, nil, "d"}, {2, id[:3], "u"}, {2, []Complex[T]{{Re: T(math.NaN())}, {}, {}, {}}, "u"}, {2, []Complex[T]{{Im: T(math.Inf(1))}, {}, {}, {}}, "u"}} {
		_, err := UnitarityDefect(c.d, c.u)
		part6InvalidName(t, err, c.name)
	}
	nonunit := append([]Complex[T](nil), id...)
	nonunit[0].Re = 2
	part6Check(t, must(UnitarityDefect(2, nonunit)), T(3), 0)
}

func part6InvalidName(t *testing.T, err error, name string) {
	t.Helper()
	var e *InvalidInputError
	if !errors.As(err, &e) || e.Name != name {
		t.Fatalf("got %v want InvalidInput:%s", err, name)
	}
}

func TestAverageGateInfidelityFrobeniusDistanceProperties(t *testing.T) {
	part6IdentityProperties[float64](t)
	part6IdentityProperties[float32](t)
	part6MetricProperties[float64](t)
	part6MetricProperties[float32](t)
	part6FidelityProperties[float64](t)
	part6FidelityProperties[float32](t)
	part6Invalid[float64](t)
	part6Invalid[float32](t)
}

// Given eigenphases and one-qubit rotations, the diamond distance follows the channel formula.
func part6Diamond[T Float](t *testing.T) {
	t.Helper()
	eye := m2(flat(part6Eye[T](2)))
	part6Check(t, must(DiamondDistanceOneQubit(eye, eye)), T(0), 1)
	for _, angle := range []T{T(1e-3), T(.5), T(2), T(3)} {
		u := must(Rz(angle))
		d := must(DiamondDistanceOneQubit(u, eye))
		part6Check(t, d, T(2)*sin(angle/T(2)), 64)
		v := m2(flat(part6Phase(cm(flat2(u)), T(.7))))
		part6Check(t, must(DiamondDistanceOneQubit(u, v)), T(0), 64)
		part6Check(t, must(DiamondDistanceOneQubit(v, eye)), d, 64)
		if d < 0 || d > 2 {
			t.Fatal("diamond range")
		}
	}
	part6Check(t, must(DiamondDistanceFromPhases([]T{0, T(2.5), T(-2.5)})), T(2), 4)
}

func TestDiamondDistanceOneQubitProperties(t *testing.T) {
	part6Diamond[float64](t)
	part6Diamond[float32](t)
	a := must(DiamondDistanceFromPhases([]float64{0, 1.3, 2.1}))
	b := must(DiamondDistanceFromPhases([]float32{0, 1.3, 2.1}))
	if abs(a-float64(b)) > 1e-6 {
		t.Fatal("diamond precisions")
	}
}

// Given canonical coordinates, closed forms agree with independent matrix comparisons.
func part6Canonical[T Float](t *testing.T) {
	t.Helper()
	state := uint32(2701)
	angle := func() T { state = state*1664525 + 1013904223; return T(float64(state)/float64(math.MaxUint32) - .5) }
	for n := 0; n < 40; n++ {
		c, e := [3]T{angle(), angle(), angle()}, [3]T{angle(), angle(), angle()}
		z := must(CanonicalOverlap(c, e))
		rev := must(CanonicalOverlap(e, c))
		part6Check(t, z.Sub(rev.Conj()).Abs(), T(0), 1)
		part6Check(t, must(CanonicalProcessFidelity(c, c)), T(1), 0)
		part6Check(t, must(CanonicalAverageGateInfidelity(c, c)), T(0), 0)
		shifted := e
		shifted[0] += T(math.Pi)
		part6Check(t, must(CanonicalProcessFidelity(c, e)), must(CanonicalProcessFidelity(c, shifted)), 32)
		inf := must(CanonicalAverageGateInfidelity(c, e))
		if inf < 0 || inf > T(.8) {
			t.Fatal("canonical range")
		}
		u, v := must(CanonicalGate(c[0], c[1], c[2])), must(CanonicalGate(e[0], e[1], e[2]))
		matrix := must(AverageGateInfidelity(4, cm(flat4(u)), cm(flat4(v))))
		bound := T(32)*epsilon[T]()*fmax(inf, epsilon[T]()) + T(128)*epsilon[T]()*fmax(matrix, epsilon[T]())
		if abs(inf-matrix) > bound {
			t.Fatal("canonical matrix agreement")
		}
		part6Check(t, z.Sub(must(TraceOverlap(4, cm(flat4(u)), cm(flat4(v))))).Abs(), T(0), 32)
		part6Check(t, must(CanonicalProcessFidelity(c, e)), must(ProcessFidelity(4, cm(flat4(u)), cm(flat4(v)))), 32)
	}
}

func TestCanonicalProcessFidelityCoordinateProperties(t *testing.T) {
	part6Canonical[float64](t)
	part6Canonical[float32](t)
}

// Given gates in both precisions, comparisons agree within 256 float32 epsilons.
func TestFrobeniusDistanceAverageGateFidelityPrecisions(t *testing.T) {
	for _, pair := range part6Pairs[float64]() {
		u, v := pair[0], pair[1]
		d := int(math.Sqrt(float64(len(u))))
		down := func(a []Complex[float64]) []Complex[float32] {
			return mapValues(a, func(z Complex[float64]) Complex[float32] { return NewComplex(float32(z.Re), float32(z.Im)) })
		}
		for i, f := range part6Metrics[float64]() {
			a, b := must(f(d, u, v)), must(part6Metrics[float32]()[i](d, down(u), down(v)))
			if abs(a-float64(b)) > 256*eps[float32]() {
				t.Fatal("precision agreement")
			}
		}
	}
}

// Independent Leibniz expansion avoids the determinant helper used by SpecialUnitary.
func part6Det[T Float](x Mat4[T]) Complex[T] {
	sum := ComplexZero[T]()
	for a := 0; a < 4; a++ {
		for b := 0; b < 4; b++ {
			for c := 0; c < 4; c++ {
				for d := 0; d < 4; d++ {
					if a == b || a == c || a == d || b == c || b == d || c == d {
						continue
					}
					p := [4]int{a, b, c, d}
					inversions := 0
					for i := range p {
						for j := i + 1; j < 4; j++ {
							if p[i] > p[j] {
								inversions++
							}
						}
					}
					term := ComplexOne[T]()
					if inversions%2 != 0 {
						term = term.Neg()
					}
					for i, j := range p {
						term = term.Mul(x[i][j])
					}
					sum = sum.Add(term)
				}
			}
		}
	}
	return sum
}

// Given local and canonical gates, phase removal has determinant one and basis changes round-trip.
func part6Special[T Float](t *testing.T) {
	t.Helper()
	local := must(Kron(must(U3(T(.7), T(.2), T(-1.3))), must(U3(T(2.1), T(-.4), T(.9)))))
	can := must(CanonicalGate(T(.4), T(.1), T(-.3)))
	u := mul4(local, can)
	x, g, err := SpecialUnitary(u)
	if err != nil {
		t.Fatal(err)
	}
	part6Check(t, part6Det(x).Sub(ComplexOne[T]()).Abs(), T(0), 64)
	rebuilt := m4(flat(part6Phase(cm(flat4(x)), g)))
	if maxDiff4(rebuilt, u) > 64*eps[T]() {
		t.Fatal("special rebuild")
	}
	s, _, err := SpecialUnitary(local)
	if err != nil {
		t.Fatal(err)
	}
	y := must(MagicBasis(s))
	for i := range y {
		for j := range y[i] {
			part6Check(t, y[i][j].Im, T(0), 64)
			if i != j {
				part6Check(t, must(MagicBasis(can))[i][j].Abs(), T(0), 16)
			}
		}
	}
	if maxDiff4(must(FromMagicBasis(must(MagicBasis(u)))), u) > 16*eps[T]() {
		t.Fatal("magic round trip")
	}
	id := m4(flat(part6Eye[T](4)))
	id[3][3].Re = -1
	x, g, err = SpecialUnitary(id)
	if err != nil {
		t.Fatal(err)
	}
	part6Check(t, g, T(math.Pi/4), 1)
	part6Check(t, part6Det(x).Sub(ComplexOne[T]()).Abs(), T(0), 8)
	id[0][0].Re = 2
	_, _, err = SpecialUnitary(id)
	part6InvalidName(t, err, "u")
	id[1][2].Im = 1
	if maxDiff4(must(FromMagicBasis(must(MagicBasis(id)))), id) > 0 {
		t.Fatal("nonunitary magic round trip")
	}
	id[0][0].Re = T(math.NaN())
	_, err = MagicBasis(id)
	part6InvalidName(t, err, "u")
	_, err = FromMagicBasis(id)
	part6InvalidName(t, err, "y")
}

func TestSpecialUnitaryMagicBasisProperties(t *testing.T) {
	part6Special[float64](t)
	part6Special[float32](t)
}
