package unitary

import (
	"errors"
	"math"
	"testing"
)

func identity4[T Float]() Mat4[T] {
	var m Mat4[T]
	for k := 0; k < 4; k++ {
		m[k][k] = ComplexOne[T]()
	}
	return m
}

func TestLinalgAccessAndProducts(t *testing.T) {
	m := Mat2[float64]{{{Re: 1}, {}}, {{}, {Re: 1}}}
	put[float64, [2]Complex[float64]](&m, 0, 1, NewComplex(0., 2.))
	put[float64, [2]Complex[float64]](&m, 5, 5, NewComplex(9., 9.))
	if at[float64, [2]Complex[float64]](m, 0, 1).Sub(NewComplex(0., 2.)).Abs() > 0 || at[float64, [2]Complex[float64]](m, 7, 0).Abs() > 0 {
		t.Fatal("complex access")
	}
	a := adjoint[float64, [2]Complex[float64]](m)
	if at[float64, [2]Complex[float64]](a, 1, 0).Sub(NewComplex(0., -2.)).Abs() > 0 {
		t.Fatal("adjoint")
	}
	p := mul[float64, [2]Complex[float64]](m, a)
	if at[float64, [2]Complex[float64]](p, 0, 0).Sub(ComplexReal(5.)).Abs() > 0 {
		t.Fatal("product")
	}
	var r RealMat4[float32]
	rput[float64, [4]Complex[float64]](&r, 1, 2, 3)
	rput[float64, [4]Complex[float64]](&r, 9, 2, 3)
	if abs(rat[float64, [4]Complex[float64]](r, 1, 2)-3) > 0 || abs(rat[float64, [4]Complex[float64]](r, 9, 9)) > 0 || sat[float64, [4]Complex[float64]]([]Complex[float64]{NewComplex(1., 1.)}, 3).Abs() > 0 {
		t.Fatal("real/slice access")
	}
	if at[float64, [2]Complex[float64]](m, -1, 0).Abs() > 0 || abs(rat[float64, [2]Complex[float64]](r, -1, 0)) > 0 || sat[float64, [2]Complex[float64]]([]Complex[float64]{}, -1).Abs() > 0 {
		t.Fatal("negative access")
	}
	put[float64, [2]Complex[float64]](&m, -1, 0, ComplexOne[float64]())
	rput[float64, [2]Complex[float64]](&r, 0, -1, 3)
}

func TestLinalgDeterminants(t *testing.T) {
	var m Mat4[float64]
	m[0][1] = ComplexReal(1.)
	m[1][0] = ComplexReal(2.)
	m[2][2] = ComplexReal(3.)
	m[3][3] = NewComplex(0., 1.)
	if det4(m).Sub(NewComplex(0., -6.)).Abs() > 0 {
		t.Fatal("complex determinant")
	}
	r := RealMat4[float64]{{2, 0, 0, 0}, {0, 3, 0, 0}, {0, 0, 0, 1}, {0, 0, 1, 0}}
	if abs(rdet4(r)+6) > 0 {
		t.Fatal("real determinant")
	}
}

func polishProperties[T Float](t *testing.T) {
	t.Helper()
	x := identity4[T]()
	x[0][1] = NewComplex(T(3e-4), T(1e-4))
	x[2][2] = NewComplex(T(1), T(-5e-4))
	if !(matrixDefect[T, [4]Complex[T]](x) > T(1e-4)) {
		t.Fatal("starting defect")
	}
	y, err := polish[T, [4]Complex[T]](x)
	if err != nil {
		t.Fatal(err)
	}
	if !within(float64(matrixDefect[T, [4]Complex[T]](y)), 16*eps[T]()) {
		t.Fatal("polish defect")
	}
	a := make([]Complex[T], 0, 16)
	for _, row := range y {
		a = append(a, row[:]...)
	}
	if !within(float64(defect(4, a)), 16*eps[T]()) {
		t.Fatal("slice defect")
	}
	far := identity4[T]()
	far[0][0] = ComplexReal(T(40))
	_, err = polish[T, [4]Complex[T]](far)
	var nv *NoValueError
	if !errors.As(err, &nv) || nv.Reason != "the unitary polish did not converge" {
		t.Fatal(err)
	}
	x[0][0].Re = T(math.NaN())
	if !math.IsInf(float64(maxPart[T, [4]Complex[T]](x)), 1) {
		t.Fatal("nonfinite part")
	}
	if _, err = polish[T, [4]Complex[T]](x); !errors.Is(err, ErrNoValue) {
		t.Fatal("nonfinite polish", err)
	}
}

func TestLinalgPolishReachesAUnitaryMatrix(t *testing.T) {
	polishProperties[float64](t)
	polishProperties[float32](t)
}

func magicProperties[T Float](t *testing.T) {
	t.Helper()
	p := magicP[T]()
	q := mul[T, [4]Complex[T]](adjoint[T, [4]Complex[T]](p), p)
	for i := range q {
		for j := range q[i] {
			want := T(0)
			if i == j {
				want = 2
			}
			if q[i][j].Sub(ComplexReal(want)).Abs() > 0 {
				t.Fatal("magic basis")
			}
		}
	}
	id := identity4[T]()
	if maxDiff4(toMagic(id), id) > 0 || maxDiff4(fromMagic(id), id) > 0 {
		t.Fatal("identity transform")
	}
	u := id
	u[0][1] = NewComplex(T(.3), T(-.7))
	if !within(maxDiff4(fromMagic(toMagic(u)), u), 8*eps[T]()) {
		t.Fatal("magic roundtrip")
	}
}

func TestLinalgMagicBasisIsUnitary(t *testing.T) {
	magicProperties[float64](t)
	magicProperties[float32](t)
}
