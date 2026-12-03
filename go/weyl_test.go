package unitary

import (
	"os"
	"regexp"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-unitary-rust/go/internal/fixture"
)

func weylCall[T Float](name string, a []T) ([]T, error) {
	var c [3]T
	var v T
	var err error
	switch name {
	case "weyl_coordinates":
		c, err = WeylCoordinates(m4(a))
	case "mirror_weyl_coordinates":
		c, err = MirrorWeylCoordinates(m4(a))
	case "mirror_from_weyl":
		c, err = MirrorFromWeyl([3]T(a))
	case "cnot_count_from_weyl":
		n, e := CnotCountFromWeyl([3]T(a[:3]), a[3])
		return []T{T(n)}, e
	case "cnot_count":
		n, e := CnotCount(m4(a[:32]), a[32])
		return []T{T(n)}, e
	case "is_perfect_entangler":
		b, e := IsPerfectEntangler([3]T(a))
		if b {
			v = 1
		}
		return []T{v}, e
	default:
		panic(name)
	}
	return c[:], err
}

func weylReplay[T Float](t *testing.T) {
	r := replay[T](t, "weyl_coordinates", func(_ string, _ []int, a []T) ([]T, error) { return weylCall("weyl_coordinates", a) })
	t.Logf("weyl_coordinates: %+v", r)
	if r.rows != 21 || r.errorRows != 2 {
		t.Fatal(r)
	}
}
func TestWeylCoordinatesReplay(t *testing.T) { weylReplay[float64](t); weylReplay[float32](t) }

func extraWeylReplay[T Float](t *testing.T) {
	replayGateData(t, "synthesis", kakCall[T], 58)
	replayGateData(t, "weyl_mirror", weylCall[T], 33)
	file := "weyl_class"
	if is32[T]() {
		file += "_f32"
	}
	table := must(fixture.Read("../tests/data/" + file + ".tsv"))
	r := replayReport{}
	for _, row := range table.Rows {
		name := row[table.Col("function")]
		a := args[T](row[table.Col("args")])
		tol := row[table.Col("tol")]
		if tol != "-" {
			a = append(a, T(num(tol)))
		}
		got, err := weylCall(name, a)
		r.rows++
		want := row[table.Col("error")]
		if want != "-" {
			r.errorRows++
			if !errorMatches(err, want) {
				t.Fatal(name, err)
			}
			continue
		}
		if err != nil || maxDiff(got, args[T](row[table.Col("o")])) > 0 {
			t.Fatal(name, got, err)
		}
	}
	t.Logf("%s: %+v", file, r)
	if r.rows != 164 {
		t.Fatal(r)
	}
}

func TestCnotCountMirrorFromWeylIsPerfectEntanglerSynthesizeReplay(t *testing.T) {
	extraWeylReplay[float64](t)
	extraWeylReplay[float32](t)
}

func weylProperties[T Float](t *testing.T) {
	q := T(.7853981633974483)
	left := must(Kron(must(U3(T(.4), T(-.7), T(1.2))), must(U3(T(1.1), T(.8), T(-.3)))))
	right := must(Kron(must(U3(T(2.1), T(.2), T(-1.3))), must(U3(T(.6), T(-1.4), T(.9)))))
	for _, c := range [][3]T{{}, {q, 0, 0}, {q, q, 0}, {q, q, q}, {T(.3), T(.2), T(.1)}, {T(.7), T(.4), T(-.2)}, {T(.5), T(.5), T(.5)}, {T(.6), T(.3), 0}} {
		u := must(CanonicalGate(c[0], c[1], c[2]))
		got := must(WeylCoordinates(u))
		if !within(maxDiff(got[:], c[:]), 64*eps[T]()) {
			t.Fatal(got, c)
		}
		v := mul4(left, mul4(u, right))
		local := must(WeylCoordinates(v))
		if !within(maxDiff(local[:], got[:]), 256*eps[T]()) {
			t.Fatal("local coordinates")
		}
		checkKak(t, v)
	}
	for _, x := range []T{T(num("nan")), T(num("inf")), 2} {
		u := identity4[T]()
		u[0][0] = ComplexReal(x)
		_, err := WeylCoordinates(u)
		if !errorMatches(err, "InvalidInput:u") {
			t.Fatal(err)
		}
		_, err = KakDecompose(u)
		if !errorMatches(err, "InvalidInput:u") {
			t.Fatal(err)
		}
	}
	for i, cols := range [][4]int{{0, 1, 2, 3}, {0, 1, 3, 2}, {0, 2, 1, 3}, {0, 2, 1, 3}} {
		u := permutationGate[T](cols)
		if i == 2 {
			u[1][2] = NewComplex(T(0), T(1))
			u[2][1] = NewComplex(T(0), T(1))
		}
		c := checkKak(t, u).C
		want := [4][3]T{{}, {q, 0, 0}, {q, q, 0}, {q, q, q}}[i]
		if !within(maxDiff(c[:], want[:]), 64*eps[T]()) {
			t.Fatal("named gate", c)
		}
	}
}

func TestWeylCoordinatesKakDecomposeProperties(t *testing.T) {
	weylProperties[float64](t)
	weylProperties[float32](t)
}

func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	ports := map[string]any{
		"weyl_chamber": WeylChamber[float64], "frobenius_distance": FrobeniusDistance[float64], "phase_invariant_distance": PhaseInvariantDistance[float64],
		"diamond_distance_from_phases": DiamondDistanceFromPhases[float64], "diamond_distance_one_qubit": DiamondDistanceOneQubit[float64], "zxz_angles": ZxzAngles[float64],
		"xyx_angles": XyxAngles[float64], "xzx_angles": XzxAngles[float64], "yzy_angles": YzyAngles[float64],
		"zyz_angles": ZyzAngles[float64], "u3_angles": U3Angles[float64], "zsx_angles": ZsxAngles[float64],
		"psx_angles": PsxAngles[float64], "canonical_overlap": CanonicalOverlap[float64], "canonical_process_fidelity": CanonicalProcessFidelity[float64],
		"canonical_average_gate_infidelity": CanonicalAverageGateInfidelity[float64], "process_fidelity": ProcessFidelity[float64], "average_gate_fidelity": AverageGateFidelity[float64],
		"average_gate_infidelity": AverageGateInfidelity[float64], "rx": Rx[float64], "ry": Ry[float64],
		"rz": Rz[float64], "u3": U3[float64], "canonical_gate": CanonicalGate[float64],
		"kron": Kron[float64], "rxx": Rxx[float64], "ryy": Ryy[float64],
		"rzz": Rzz[float64], "cphase": Cphase[float64], "fsim": Fsim[float64],
		"controlled": Controlled[float64], "makhlin_invariants": MakhlinInvariants[float64], "makhlin_from_weyl": MakhlinFromWeyl[float64],
		"entangling_power_from_weyl": EntanglingPowerFromWeyl[float64], "entangling_power": EntanglingPower[float64], "locally_equivalent": LocallyEquivalent[float64],
		"kak_decompose": KakDecompose[float64], "three_cnot_angles": ThreeCnotAngles[float64], "three_cnot_circuit": ThreeCnotCircuit[float64],
		"synthesize": Synthesize[float64], "kron_factor": KronFactor[float64], "operator_schmidt_from_weyl": OperatorSchmidtFromWeyl[float64],
		"operator_entanglement_from_weyl": OperatorEntanglementFromWeyl[float64], "operator_entanglement": OperatorEntanglement[float64], "unitarity_defect": UnitarityDefect[float64],
		"trace_overlap": TraceOverlap[float64], "special_unitary": SpecialUnitary[float64], "magic_basis": MagicBasis[float64],
		"from_magic_basis": FromMagicBasis[float64], "symmetric_unitary_eigen": SymmetricUnitaryEigen[float64], "weyl_coordinates": WeylCoordinates[float64],
		"mirror_weyl_coordinates": MirrorWeylCoordinates[float64], "mirror_from_weyl": MirrorFromWeyl[float64], "cnot_count_from_weyl": CnotCountFromWeyl[float64],
		"cnot_count": CnotCount[float64], "is_perfect_entangler": IsPerfectEntangler[float64],
	}
	pattern := regexp.MustCompile(`(?m)^pub fn (\w+)`)
	seen := map[string]bool{}
	for _, module := range strings.Fields("chamber distance euler_zxz euler_zyz fidelity gates invariants kak local overlap special symunitary weyl") {
		data := must(os.ReadFile("../src/" + module + ".rs"))
		body := strings.SplitN(string(data), "#[cfg(test)]", 2)[0]
		for _, match := range pattern.FindAllStringSubmatch(body, -1) {
			name := match[1]
			if ports[name] == nil {
				t.Errorf("missing Go port: %s", name)
			}
			seen[name] = true
		}
	}
	for name := range ports {
		if !seen[name] {
			t.Errorf("Rust function missing: %s", name)
		}
	}
	if len(seen) != 56 || len(ports) != 56 {
		t.Fatal("API count", len(seen), len(ports))
	}
}
