package unitary

import "testing"

func localReplay[T Float](t *testing.T) {
	r := replay[T](t, "kron_factor", func(_ string, _ []int, a []T) ([]T, error) {
		f, err := KronFactor(m4(a))
		return []T{f.A[0][0].Abs(), f.A[0][1].Abs(), f.B[0][0].Abs(), f.B[0][1].Abs()}, err
	})
	t.Logf("kron_factor: %+v", r)
	if r.rows != 13 || r.errorRows != 4 {
		t.Fatal(r)
	}
}
func TestKronFactorReplay(t *testing.T) { localReplay[float64](t); localReplay[float32](t) }
func TestOperatorEntanglementSchmidtIdentity(t *testing.T) {
	c := [3]float64{}
	s := must(OperatorSchmidtFromWeyl(c))
	if !closeValue(s[0], 1.0, 8) {
		t.Fatal(s)
	}
	e := must(OperatorEntanglementFromWeyl(c))
	u := must(CanonicalGate(0.0, 0.0, 0.0))
	if !closeValue(e, 0.0, 8) || !closeValue(must(OperatorEntanglement(u)), e, 8) {
		t.Fatal(e)
	}
}
