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

func localProperties[T Float](t *testing.T) {
	for i := 0; i < 5; i++ {
		v := T(i)
		a := must(U3(v*T(.6), -v, T(.3)))
		if i == 0 {
			a = must(Rz(T(.7)))
		}
		b := must(U3(T(1.1), v*T(.4), -v))
		u := must(Kron(a, b))
		w := ComplexCis(v - T(2.1))
		for r := range u {
			for c := range u[r] {
				u[r][c] = w.Mul(u[r][c])
			}
		}
		f := must(KronFactor(u))
		rebuilt := must(Kron(f.A, f.B))
		w = ComplexCis(f.Phase)
		for r := range rebuilt {
			for c := range rebuilt[r] {
				rebuilt[r][c] = w.Mul(rebuilt[r][c])
			}
		}
		if !within(maxDiff4(u, rebuilt), 64*eps[T]()) {
			t.Fatal("product rebuild")
		}
		for _, m := range []Mat2[T]{f.A, f.B} {
			det := m[0][0].Mul(m[1][1]).Sub(m[0][1].Mul(m[1][0]))
			if !within(float64(det.Sub(ComplexOne[T]()).Abs()), 64*eps[T]()) {
				t.Fatal("determinant")
			}
		}
	}
	for _, u := range []Mat4[T]{permutationGate[T]([4]int{0, 1, 3, 2}), permutationGate[T]([4]int{0, 2, 1, 3}), must(CanonicalGate(T(.3), T(.2), T(.1)))} {
		_, err := KronFactor(u)
		if !errorMatches(err, "NoValue") {
			t.Fatal("nonproduct", err)
		}
	}
	for _, c := range [][3]T{{}, {T(.3), T(.2), T(-.1)}, {T(.7853981633974483), T(.7853981633974483), T(.7853981633974483)}} {
		s := must(OperatorSchmidtFromWeyl(c))
		var sum T
		for i, v := range s {
			sum += T(v * v)
			if v < 0 || (i > 0 && v > s[i-1]) {
				t.Fatal("Schmidt order")
			}
		}
		if !closeValue(sum, T(1), 16) {
			t.Fatal("Schmidt norm")
		}
		u := must(CanonicalGate(c[0], c[1], c[2]))
		if !closeValue(must(OperatorEntanglement(u)), must(OperatorEntanglementFromWeyl(c)), 64) {
			t.Fatal("entropy")
		}
	}
}

func TestKronFactorOperatorEntanglementProperties(t *testing.T) {
	localProperties[float64](t)
	localProperties[float32](t)
}
