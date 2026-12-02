package unitary

import (
	"errors"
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
		nums := fixtureNumbers(t, row[table.Col("args")])
		d := int(fixtureNumbers(t, row[table.Col("ints")])[0])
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
			var detail *InvalidInputError
			if !errors.As(err, &detail) || "InvalidInput:"+detail.Name != wantErr {
				t.Fatalf("wrong fixture error: %v", err)
			}
			count++
			continue
		}
		if err != nil {
			t.Fatal(err)
		}
		oracle := fixtureNumbers(t, row[table.Col("o")])[0]
		scale := fixtureNumbers(t, row[table.Col("scale")])[0]
		k := fixtureNumbers(t, row[table.Col("k")])[0]
		got := float64(defect(d, u))
		if math.IsNaN(got) || math.Abs(got-oracle) > k*float64(epsilon[T]())*scale {
			t.Fatalf("%s defect %g want %g", file, got, oracle)
		}
		count++
	}
	if count != 11 {
		t.Fatalf("replayed %d rows", count)
	}
	t.Logf("%s: replayed %d defect rows (oracle and input checks)", file, count)
}

func fixtureNumbers(t *testing.T, text string) []float64 {
	t.Helper()
	v, err := fixture.Floats(text, ";")
	if err != nil {
		t.Fatal(err)
	}
	return v
}

func TestComplexFloatHelpersAndChecks(t *testing.T) {
	nan := math.NaN()
	negzero := math.Copysign(0, -1)
	for _, ok := range []bool{is32[float32](), !is32[float64](), epsilon[float32]() == 0x1p-23, epsilon[float64]() == 0x1p-52, fromF64[float32](0.5) == 0.5, fromU32[float32](3) == 3, fromUsize[float64](64) == 64, toF64(float32(0.5)) == 0.5, sqrt(4.0) == 2, sqrt(float32(9)) == 3, floor(-0.5) == -1, floor(float32(2.5)) == 2, fmin(nan, 2) == 2, isNaN(fmin(2, nan)), fmax(nan, 2) == 2, isNaN(fmax(2, nan)), math.Signbit(fmin(0.0, negzero)), !math.Signbit(abs(negzero)), errors.Is(noValue("r"), ErrNoValue)} {
		if !ok {
			t.Fatal("float helper contract")
		}
	}
}

func TestComplexValidation(t *testing.T) {
	nan := math.NaN()
	u := []Complex[float64]{{0, 0}, {1, 0}, {1, 0}, {0, 0}}
	for _, err := range []error{checkFinite("t", float32(1)), checkDim("d", 1), checkDim("d", 16), checkUnitary("u", 2, u), checkSliceUnitary("u", 2, u)} {
		if err != nil {
			t.Fatal(err)
		}
	}
	for _, tc := range []struct {
		err    error
		reason string
	}{{checkFinite("t", nan), "must be finite"}, {checkDim("d", 0), "must be in 1 ..= MAX_DIM"}, {checkDim("d", 17), "must be in 1 ..= MAX_DIM"}, {checkSliceUnitary("u", 2, u[:3]), "has the wrong length"}, {checkUnitary("u", 1, []Complex[float64]{{nan, 0}}), "each entry must be finite"}, {checkUnitary("u", 1, []Complex[float64]{{1.01, 0}}), "must be unitary"}} {
		var detail *InvalidInputError
		if !errors.As(tc.err, &detail) || detail.Reason != tc.reason {
			t.Fatal(tc.err)
		}
	}
	if checkUnitary("u", 1, []Complex[float64]{{1 + 1e-4, 0}}) != nil {
		t.Fatal("near unitary")
	}
	var m Mat4[float64]
	m[2][0] = ComplexReal(0.5)
	if checkSymmetric("m", m) == nil {
		t.Fatal("asymmetry accepted")
	}
	m[0][2] = m[2][0]
	if err := checkSymmetric("m", m); err != nil {
		t.Fatal(err)
	}
}
