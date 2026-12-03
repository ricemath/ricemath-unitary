package unitary

import "testing"

func symmetricReplay[T Float](t *testing.T) {
	r := replay[T](t, "symmetric_unitary_eigen", func(_ string, _ []int, a []T) ([]T, error) {
		m := m4(a)
		e, err := SymmetricUnitaryEigen(m)
		if err == nil {
			var back Mat4[T]
			for i := range back {
				for j := range back[i] {
					var gram T
					for k := 0; k < 4; k++ {
						back[i][j] = back[i][j].Add(ComplexCis(e.Phases[k]).Scale(T(e.O[i][k] * e.O[j][k])))
						gram += T(e.O[k][i] * e.O[k][j])
					}
					want := T(0)
					if i == j {
						want = 1
					}
					if !closeValue(gram, want, 64) {
						t.Fatal("orthogonality")
					}
				}
			}
			if !within(maxDiff4(back, m), 64*eps[T]()+2*float64(matrixDefect[T, [4]Complex[T]](m))) || !closeValue(rdet4(e.O), T(1), 64) {
				t.Fatal("eigen rebuild or determinant")
			}
			for i := 1; i < 4; i++ {
				if e.Phases[i] < e.Phases[i-1] {
					t.Fatal("phase ordering")
				}
			}
		}
		return e.Phases[:], err
	})
	t.Logf("symmetric_unitary_eigen: %+v", r)
	if r.rows != 15 || r.errorRows != 3 {
		t.Fatal(r)
	}
}

func TestSymmetricUnitaryEigenReplayRebuild(t *testing.T) {
	symmetricReplay[float64](t)
	symmetricReplay[float32](t)
}

func TestSymmetricUnitaryEigenDiagonalAndChecks(t *testing.T) {
	m := identity4[float64]()
	e := must(SymmetricUnitaryEigen(m))
	if maxDiff(e.Phases[:], make([]float64, 4)) > 0 {
		t.Fatal(e)
	}
	n := identity4[float32]()
	n[1][1] = NewComplex(float32(0), float32(1))
	n[2][2] = NewComplex(float32(0), float32(-1))
	f := must(SymmetricUnitaryEigen(n))
	if !closeValue(f.Phases[0], float32(-1.5707963267948966), 0) || !closeValue(f.Phases[3], float32(1.5707963267948966), 0) {
		t.Fatal(f)
	}
	for _, u := range []Mat4[float64]{permutationGate[float64]([4]int{1, 0, 2, 3}), m} {
		u[0][1] = ComplexReal(.5)
		_, err := SymmetricUnitaryEigen(u)
		if !errorMatches(err, "InvalidInput:m") {
			t.Fatal(err)
		}
	}
	m = permutationGate[float64]([4]int{1, 0, 2, 3})
	m[1][0] = NewComplex(0.0, 1.0)
	_, err := SymmetricUnitaryEigen(m)
	if !errorMatches(err, "InvalidInput:m") {
		t.Fatal(err)
	}
}
