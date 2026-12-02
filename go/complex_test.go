package unitary

import (
	"math"
	"testing"

	"github.com/ricemath/ricemath-unitary-rust/go/internal/fixture"
)

func sameComplex[T Float](t *testing.T, got, want Complex[T]) {
	t.Helper()
	if math.Float64bits(float64(got.Re)) != math.Float64bits(float64(want.Re)) || math.Float64bits(float64(got.Im)) != math.Float64bits(float64(want.Im)) {
		t.Fatalf("got %v, want %v", got, want)
	}
}

func TestComplexArithmetic(t *testing.T) {
	p, q := NewComplex(1.0, 2.0), NewComplex(3.0, -1.0)
	for _, v := range [][2]Complex[float64]{{p.Add(q), NewComplex(4.0, 1.0)}, {p.Sub(q), NewComplex(-2.0, 3.0)}, {p.Mul(q), NewComplex(5.0, 5.0)}, {p.Neg(), NewComplex(-1.0, -2.0)}, {p.Conj(), NewComplex(1.0, -2.0)}, {p.Scale(0.5), NewComplex(0.5, 1.0)}, {ComplexZero[float64]().Add(ComplexOne[float64]()), ComplexReal(1.0)}, {ComplexReal(2.5), NewComplex(2.5, 0.0)}} {
		sameComplex(t, v[0], v[1])
	}
}

func TestComplexModulusAndFlags(t *testing.T) {
	z := NewComplex(float32(3), float32(4))
	if z.Abs() != 5 || z.NormSqr() != 25 || !NewComplex(float32(3e30), float32(4e30)).IsFinite() || !isFinite(NewComplex(float32(3e30), float32(4e30)).Abs()) || !z.IsFinite() || NewComplex(1.0, math.NaN()).IsFinite() {
		t.Fatal("modulus or finiteness")
	}
	sameComplex(t, Complex[float64]{}, ComplexZero[float64]())
}

func TestComplexArgumentAndUnitNumbers(t *testing.T) {
	for _, z := range []Complex[float64]{NewComplex(-1.0, 0.0), NewComplex(-1.0, math.Copysign(0, -1))} {
		if math.Float64bits(z.Arg()) != math.Float64bits(math.Pi) {
			t.Fatal("negative real argument")
		}
	}
	if math.Float64bits(NewComplex(math.Copysign(0, -1), math.Copysign(0, -1)).Arg()) != 0 || NewComplex(float32(0), float32(2)).Arg() != float32(math.Pi/2) {
		t.Fatal("signed zero argument")
	}
	sameComplex(t, ComplexCis(0.0), ComplexOne[float64]())
	sameComplex(t, NewComplex(1.0, 2.0).MulI(), NewComplex(-2.0, 1.0))
}

func TestComplexFixtureReplay(t *testing.T) {
	replayDefects[float64](t, "values.tsv")
	replayDefects[float32](t, "values_f32.tsv")
}

func replayDefects[T Float](t *testing.T, file string) {
	t.Helper()
	table, err := fixture.Read("../tests/fixtures/" + file)
	if err != nil {
		t.Fatal(err)
	}
	count := 0
	for _, row := range table.Rows {
		if row[table.Col("function")] != "unitarity_defect" {
			continue
		}
		nums, err := fixture.Floats(row[table.Col("args")], ";")
		if err != nil {
			t.Fatal(err)
		}
		dims, err := fixture.Floats(row[table.Col("ints")], ";")
		if err != nil {
			t.Fatal(err)
		}
		d := int(dims[0])
		u := make([]Complex[T], len(nums)/2)
		for i := range u {
			u[i] = NewComplex(T(nums[2*i]), T(nums[2*i+1]))
		}
		err = checkDim("d", d)
		if err == nil {
			err = checkSlice("u", d, u)
		}
		wantErr := row[table.Col("error")]
		if wantErr != "-" {
			if err == nil {
				t.Fatal("accepted invalid fixture")
			}
			count++
			continue
		}
		if err != nil {
			t.Fatal(err)
		}
		oracle, err := fixture.Floats(row[table.Col("o")], ";")
		if err != nil {
			t.Fatal(err)
		}
		scale, _, err := fixture.Float(row[table.Col("scale")])
		if err != nil {
			t.Fatal(err)
		}
		k, _, err := fixture.Float(row[table.Col("k")])
		if err != nil {
			t.Fatal(err)
		}
		got := float64(defect(d, u))
		if math.IsNaN(got) || math.Abs(got-oracle[0]) > k*float64(epsilon[T]())*scale {
			t.Fatalf("%s defect %g want %g", file, got, oracle[0])
		}
		count++
	}
	if count != 11 {
		t.Fatalf("replayed %d rows", count)
	}
	t.Logf("%s: replayed %d defect rows (oracle and input checks)", file, count)
}
