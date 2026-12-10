//go:build cgo && ricemath_capi

package unitarycgo

import (
	"errors"
	"math"
	"os"
	"path/filepath"
	"reflect"
	"strconv"
	"strings"
	"sync"
	"testing"

	unitary "ricemath.com/unitary"
	"ricemath.com/unitary/internal/fixture"
)

type functionPair struct {
	name         string
	pure, native any
}

func functions[T unitary.Float](small bool) []functionPair {
	native := []any{Rx, Ry, Rz, U3, CanonicalGate, Kron, ZyzAngles, U3Angles, ZxzAngles, MagicBasis, FromMagicBasis, SymmetricUnitaryEigen, WeylChamber, WeylCoordinates, MakhlinInvariants, MakhlinFromWeyl, KakDecompose, KronFactor, UnitarityDefect, TraceOverlap, ProcessFidelity, AverageGateFidelity, AverageGateInfidelity, FrobeniusDistance, PhaseInvariantDistance, SpecialUnitary}
	if small {
		native = []any{RxF32, RyF32, RzF32, U3F32, CanonicalGateF32, KronF32, ZyzAnglesF32, U3AnglesF32, ZxzAnglesF32, MagicBasisF32, FromMagicBasisF32, SymmetricUnitaryEigenF32, WeylChamberF32, WeylCoordinatesF32, MakhlinInvariantsF32, MakhlinFromWeylF32, KakDecomposeF32, KronFactorF32, UnitarityDefectF32, TraceOverlapF32, ProcessFidelityF32, AverageGateFidelityF32, AverageGateInfidelityF32, FrobeniusDistanceF32, PhaseInvariantDistanceF32, SpecialUnitaryF32}
	}
	pure := []any{unitary.Rx[T], unitary.Ry[T], unitary.Rz[T], unitary.U3[T], unitary.CanonicalGate[T], unitary.Kron[T], unitary.ZyzAngles[T], unitary.U3Angles[T], unitary.ZxzAngles[T], unitary.MagicBasis[T], unitary.FromMagicBasis[T], unitary.SymmetricUnitaryEigen[T], unitary.WeylChamber[T], unitary.WeylCoordinates[T], unitary.MakhlinInvariants[T], unitary.MakhlinFromWeyl[T], unitary.KakDecompose[T], unitary.KronFactor[T], unitary.UnitarityDefect[T], unitary.TraceOverlap[T], unitary.ProcessFidelity[T], unitary.AverageGateFidelity[T], unitary.AverageGateInfidelity[T], unitary.FrobeniusDistance[T], unitary.PhaseInvariantDistance[T], unitary.SpecialUnitary[T]}
	names := strings.Fields("rx ry rz u3 canonical_gate kron zyz_angles u3_angles zxz_angles magic_basis from_magic_basis symmetric_unitary_eigen weyl_chamber weyl_coordinates makhlin_invariants makhlin_from_weyl kak_decompose kron_factor unitarity_defect trace_overlap process_fidelity average_gate_fidelity average_gate_infidelity frobenius_distance phase_invariant_distance special_unitary")
	pairs := make([]functionPair, len(names))
	for i, n := range names {
		pairs[i] = functionPair{n, pure[i], native[i]}
	}
	return pairs
}

func numbers(s string) []float64 {
	v, err := fixture.Floats(s, ";")
	if err != nil {
		panic(err)
	}
	return v
}

// fill consumes the fixture's row-major scalar representation, rounded to the argument type.
func fill(v reflect.Value, a *[]float64) {
	switch {
	case v.Kind() == reflect.Float32 || v.Kind() == reflect.Float64:
		v.SetFloat((*a)[0])
		*a = (*a)[1:]
	case v.Kind() == reflect.Array || v.Kind() == reflect.Slice:
		for i := 0; i < v.Len(); i++ {
			fill(v.Index(i), a)
		}
	case v.Kind() == reflect.Struct:
		for i := 0; i < v.NumField(); i++ {
			fill(v.Field(i), a)
		}
	default:
		panic("unsupported fixture input kind")
	}
}

func flatten(v reflect.Value) []float64 {
	var out []float64
	switch {
	case v.Kind() == reflect.Float32 || v.Kind() == reflect.Float64:
		out = append(out, v.Float())
	case v.Kind() == reflect.Array || v.Kind() == reflect.Slice:
		for i := 0; i < v.Len(); i++ {
			out = append(out, flatten(v.Index(i))...)
		}
	case v.Kind() == reflect.Struct:
		for i := 0; i < v.NumField(); i++ {
			out = append(out, flatten(v.Field(i))...)
		}
	default:
		panic("unsupported fixture output kind")
	}
	return out
}

func invoke(fn any, integer string, a []float64) ([]reflect.Value, error) {
	f := reflect.ValueOf(fn)
	args := make([]reflect.Value, f.Type().NumIn())
	d := 0
	for i := range args {
		typ := f.Type().In(i)
		v := reflect.New(typ).Elem()
		if typ.Kind() == reflect.Int {
			n, err := strconv.Atoi(integer)
			if err != nil {
				panic(err)
			}
			d = n
			v.SetInt(int64(d))
		} else {
			if typ.Kind() == reflect.Slice {
				n := len(a) / 2
				if i == 1 && len(args) == 3 {
					n = min(n, d*d)
				}
				v = reflect.MakeSlice(typ, n, n)
			}
			fill(v, &a)
		}
		args[i] = v
	}
	out := f.Call(args)
	e := out[len(out)-1]
	if !e.IsNil() {
		err, _ := e.Interface().(error)
		return nil, err
	}
	return out[:len(out)-1], nil
}

func observed(name string, out []reflect.Value) []float64 {
	switch name {
	case "symmetric_unitary_eigen":
		return flatten(out[0].FieldByName("Phases"))
	case "weyl_chamber", "kak_decompose":
		return flatten(out[0].FieldByName("C"))
	case "kron_factor":
		var y []float64
		for _, key := range []string{"A", "B"} {
			m := out[0].FieldByName(key)
			for j := 0; j < 2; j++ {
				y = append(y, m.Index(0).Index(j).MethodByName("Abs").Call(nil)[0].Float())
			}
		}
		return y
	}
	var y []float64
	for _, v := range out {
		y = append(y, flatten(v)...)
	}
	return y
}

func errorKind(err error) string {
	if err == nil {
		return "-"
	}
	var invalid *unitary.InvalidInputError
	if errors.As(err, &invalid) {
		return "InvalidInput:" + invalid.Name
	}
	var noValue *unitary.NoValueError
	if errors.As(err, &noValue) {
		return "NoValue"
	}
	return err.Error()
}

func difference(a, b []float64) float64 {
	if len(a) != len(b) {
		return math.Inf(1)
	}
	var d float64
	for i, v := range a {
		d = math.Max(d, math.Abs(v-b[i]))
	}
	return d
}

func equalBits(a, b []float64) bool {
	if len(a) != len(b) {
		return false
	}
	for i, v := range a {
		if math.Float64bits(v) != math.Float64bits(b[i]) {
			return false
		}
	}
	return true
}

// Given every generated row, both implementations must meet O and X bounds and agree.
func agreement[T unitary.Float](t *testing.T, small bool) {
	t.Helper()
	file := "values.tsv"
	eps := math.Ldexp(1, -52)
	if small {
		file = "values_f32.tsv"
		eps = math.Ldexp(1, -23)
	}
	table, err := fixture.Read("../testdata/fixtures/" + file)
	if err != nil {
		t.Fatal(err)
	}
	total, equal := 0, 0
	for _, pair := range functions[T](small) {
		rows := 0
		for _, row := range table.Rows {
			field := func(n string) string { return row[table.Col(n)] }
			if field("function") != pair.name {
				continue
			}
			rows++
			y, ge := invoke(pair.pure, field("ints"), numbers(field("args")))
			z, ce := invoke(pair.native, field("ints"), numbers(field("args")))
			if errorKind(ge) != field("error") || errorKind(ce) != field("error") {
				t.Errorf("%s %s %s: Go=%v cgo=%v want %s", file, pair.name, field("case"), ge, ce, field("error"))
				continue
			}
			if ge != nil {
				continue
			}
			a, b := observed(pair.name, y), observed(pair.name, z)
			oracle := numbers(field("o"))
			bound := numbers(field("k"))[0] * eps * numbers(field("scale"))[0]
			if !(difference(a, oracle) <= bound && difference(b, oracle) <= bound && difference(a, b) <= 2*bound) {
				t.Errorf("%s %s %s: Go/O=%g cgo/O=%g Go/cgo=%g bound=%g", file, pair.name, field("case"), difference(a, oracle), difference(b, oracle), difference(a, b), bound)
			}
			checkX(t, field("x"), oracle, a, b, bound)
			total++
			if equalBits(a, b) {
				equal++
			}
		}
		if rows == 0 {
			t.Errorf("no rows for %s", pair.name)
		}
	}
	t.Logf("%s: equal-bit rows %d/%d successful rows", file, equal, total)
}
func TestAgreement(t *testing.T) { agreement[float64](t, false); agreement[float32](t, true) }

// Given eight concurrent callers, every result and argument name belongs to its own call.
func TestConcurrentCalls(t *testing.T) {
	var wg sync.WaitGroup
	for worker := 0; worker < 8; worker++ {
		wg.Add(1)
		go func(w int) {
			defer wg.Done()
			for i := 0; i < 50; i++ {
				angle := float64(w+i) / 16
				y, ge := unitary.Rx(angle)
				z, ce := Rx(angle)
				if ge != nil || ce != nil || difference(flatten(reflect.ValueOf(y)), flatten(reflect.ValueOf(z))) > 1e-14 {
					t.Errorf("worker %d: value %v %v", w, ge, ce)
				}
				_, err := U3(angle, math.NaN(), angle)
				if errorKind(err) != "InvalidInput:phi" {
					t.Errorf("worker %d: %v", w, err)
				}
				_, err = CanonicalGateF32(float32(angle), 0, float32(math.Inf(1)))
				if errorKind(err) != "InvalidInput:c" {
					t.Errorf("worker %d: %v", w, err)
				}
			}
		}(worker)
	}
	wg.Wait()
}

func firstGood(b *testing.B, name string) []float64 {
	b.Helper()
	table, err := fixture.Read("../testdata/fixtures/values.tsv")
	if err != nil {
		b.Fatal(err)
	}
	for _, row := range table.Rows {
		if row[table.Col("function")] == name && row[table.Col("error")] == "-" {
			return numbers(row[table.Col("args")])
		}
	}
	b.Fatal("no good row", name)
	return nil
}

func benchmarkEigen(b *testing.B, native bool) {
	var m unitary.Mat4[float64]
	a := firstGood(b, "symmetric_unitary_eigen")
	fill(reflect.ValueOf(&m).Elem(), &a)
	f := unitary.SymmetricUnitaryEigen[float64]
	if native {
		f = SymmetricUnitaryEigen
	}
	b.ResetTimer()
	for i := 0; i < b.N; i++ {
		if _, err := f(m); err != nil {
			b.Fatal(err)
		}
	}
}

func benchmarkChamber(b *testing.B, native bool) {
	var p [4]float64
	a := firstGood(b, "weyl_chamber")
	fill(reflect.ValueOf(&p).Elem(), &a)
	f := unitary.WeylChamber[float64]
	if native {
		f = WeylChamber
	}
	b.ResetTimer()
	for i := 0; i < b.N; i++ {
		if _, err := f(p); err != nil {
			b.Fatal(err)
		}
	}
}
func BenchmarkSymmetricUnitaryEigenGo(b *testing.B)  { benchmarkEigen(b, false) }
func BenchmarkSymmetricUnitaryEigenCgo(b *testing.B) { benchmarkEigen(b, true) }
func BenchmarkWeylChamberGo(b *testing.B)            { benchmarkChamber(b, false) }
func BenchmarkWeylChamberCgo(b *testing.B)           { benchmarkChamber(b, true) }

func checkX(t *testing.T, text string, oracle, a, b []float64, bound float64) {
	t.Helper()
	if text == "-" {
		return
	}
	x := numbers(text)
	xb := bound + difference(x, oracle)
	if !(difference(a, x) <= xb && difference(b, x) <= xb) {
		t.Error("route X bound")
	}
}

// Given ten analytic points per original function/type, Rust, Go and cgo meet unchanged bounds.
func TestBindingFreshPoints(t *testing.T) {
	data := cgoRepoFile(t, "target/binding-checks/fresh.tsv")
	counts := make(map[string]int)
	for _, line := range strings.Split(string(data), "\n") {
		if !strings.HasPrefix(line, "F\t") {
			continue
		}
		f := strings.Split(line, "\t")
		if len(f) != 8 {
			t.Fatal("malformed fresh stream")
		}
		pairs := functions[float64](false)
		if f[1] == "f32" {
			pairs = functions[float32](true)
		}
		found := false
		for _, pair := range pairs {
			if pair.name != f[2] {
				continue
			}
			found = true
			checkBindingFresh(t, pair, f)
			counts[f[1]+" "+f[2]]++
		}
		if !found {
			t.Fatal("unknown fresh function", f[2])
		}
	}
	if len(counts) != 52 {
		t.Fatal("fresh function/type count", len(counts))
	}
	for key, count := range counts {
		if count != 10 {
			t.Errorf("%s: %d fresh points", key, count)
		}
	}
}

// Given reachable errors, both Go implementations preserve the typed field and reason.
func TestBindingErrorDetails(t *testing.T) {
	bindingErrorDetails[float64](t, false)
	bindingErrorDetails[float32](t, true)
}

func bindingErrorDetails[T unitary.Float](t *testing.T, small bool) {
	t.Helper()
	for _, pair := range functions[T](small) {
		if pair.name != "rx" && pair.name != "kron_factor" {
			continue
		}
		for _, fn := range []any{pair.pure, pair.native} {
			input := []float64{math.NaN()}
			if pair.name == "kron_factor" {
				m, err := unitary.CanonicalGate(0.5, 0.25, 0.125)
				if err != nil {
					t.Fatal(err)
				}
				input = flatten(reflect.ValueOf(m))
			}
			_, err := invoke(fn, "0", input)
			var invalid *unitary.InvalidInputError
			var noValue *unitary.NoValueError
			if pair.name == "rx" {
				if !errors.Is(err, unitary.ErrInvalidInput) || !errors.As(err, &invalid) || invalid.Name != "theta" || invalid.Reason != "must be finite" {
					t.Errorf("invalid detail: %v", err)
				}
			} else if !errors.Is(err, unitary.ErrNoValue) || !errors.As(err, &noValue) || noValue.Reason == "" {
				t.Errorf("no value detail: %v", err)
			}
		}
	}
}

func bindingObserved(name string, raw []float64) []float64 {
	switch name {
	case "symmetric_unitary_eigen":
		return raw[:4]
	case "weyl_chamber":
		return raw[7:10]
	case "kak_decompose":
		return raw[17:20]
	case "kron_factor":
		return []float64{math.Hypot(raw[1], raw[2]), math.Hypot(raw[3], raw[4]), math.Hypot(raw[9], raw[10]), math.Hypot(raw[11], raw[12])}
	default:
		return raw
	}
}

func checkBindingFresh(t *testing.T, pair functionPair, f []string) {
	t.Helper()
	a, b := numbers(f[4]), numbers(f[4])
	y, ge := invoke(pair.pure, f[3], a)
	z, ce := invoke(pair.native, f[3], b)
	if ge != nil || ce != nil {
		t.Fatalf("%s %s: %v %v", f[1], f[2], ge, ce)
	}
	goValue, cValue, oracle := observed(pair.name, y), observed(pair.name, z), numbers(f[5])
	bound, err := strconv.ParseFloat(f[6], 64)
	if err != nil {
		t.Fatal(err)
	}
	if difference(goValue, oracle) > bound || difference(cValue, oracle) > bound || difference(goValue, cValue) > 2*bound {
		t.Errorf("%s %s fresh bounds: Go=%g cgo=%g bound=%g", f[1], f[2], difference(goValue, oracle), difference(cValue, oracle), bound)
	}
	rust := bindingObserved(pair.name, numbers(f[7]))
	if !equalBits(cValue, rust) || difference(goValue, rust) > 2*bound {
		t.Errorf("%s %s fresh Rust agreement", f[1], f[2])
	}
}

// cgoRepoFile reads a file of the repository, two levels above this folder.
// It fails when RICEMATH_REPO_TESTS is 1 and the file is missing, else it skips.
func cgoRepoFile(t *testing.T, rel string) []byte {
	t.Helper()
	data, err := os.ReadFile(filepath.Join("..", "..", filepath.FromSlash(rel)))
	if err != nil {
		if os.Getenv("RICEMATH_REPO_TESTS") == "1" {
			t.Fatalf("%s: %v", rel, err)
		}
		t.Skipf("%s: not in a clone of the repository", rel)
	}
	return data
}
