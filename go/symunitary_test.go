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
					portCheck(t, !(!closeValue(gram, want, 64)), "orthogonality")
				}
			}
			portCheck(t, !(!within(maxDiff4(back, m), 64*eps[T]()+2*float64(matrixDefect[T, [4]Complex[T]](m))) || !closeValue(rdet4(e.O), T(1), 64)), "eigen rebuild or determinant")
			for i := 1; i < 4; i++ {
				portCheck(t, !(e.Phases[i] < e.Phases[i-1]), "phase ordering")
			}
		}
		return e.Phases[:], err
	})
	t.Logf("symmetric_unitary_eigen: %+v", r)
	portCheck(t, !(r.rows != 15 || r.errorRows != 3), r)
}

func TestSymmetricUnitaryEigenReplayRebuild(t *testing.T) {
	symmetricReplay[float64](t)
	symmetricReplay[float32](t)
}

func TestSymmetricUnitaryEigenDiagonalAndChecks(t *testing.T) {
	m := identity4[float64]()
	e := must(SymmetricUnitaryEigen(m))
	portCheck(t, !(maxDiff(e.Phases[:], make([]float64, 4)) > 0), e)
	n := identity4[float32]()
	n[1][1] = NewComplex(float32(0), float32(1))
	n[2][2] = NewComplex(float32(0), float32(-1))
	f := must(SymmetricUnitaryEigen(n))
	portCheck(t, !(!closeValue(f.Phases[0], float32(-1.5707963267948966), 0) || !closeValue(f.Phases[3], float32(1.5707963267948966), 0)), f)
	for _, u := range []Mat4[float64]{permutationGate[float64]([4]int{1, 0, 2, 3}), m} {
		u[0][1] = ComplexReal(.5)
		_, err := SymmetricUnitaryEigen(u)
		portCheck(t, !(!errorMatches(err, "InvalidInput:m")), err)
	}
	m = permutationGate[float64]([4]int{1, 0, 2, 3})
	m[1][0] = NewComplex(0.0, 1.0)
	_, err := SymmetricUnitaryEigen(m)
	portCheck(t, !(!errorMatches(err, "InvalidInput:m")), err)
}

func portCheck(t *testing.T, ok bool, detail ...any) {
	t.Helper()
	if !ok {
		t.Fatal(detail...)
	}
}
