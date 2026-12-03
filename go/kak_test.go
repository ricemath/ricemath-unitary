package unitary

import "testing"

func checkKak[T Float](t *testing.T, u Mat4[T]) KakDecomposition[T] {
	k := must(KakDecompose(u))
	left := must(Kron(k.A0, k.A1))
	right := must(Kron(k.B0, k.B1))
	back := mul4(mul4(left, must(CanonicalGate(k.C[0], k.C[1], k.C[2]))), right)
	for i := range back {
		for j := range back[i] {
			back[i][j] = ComplexCis(k.Phase).Mul(back[i][j])
		}
	}
	bound := 256*eps[T]() + 2*float64(matrixDefect[T, [4]Complex[T]](u))
	if !within(maxDiff4(back, u), bound) {
		t.Fatalf("KAK rebuild: %g > %g", maxDiff4(back, u), bound)
	}
	for _, m := range []Mat2[T]{k.A0, k.A1, k.B0, k.B1} {
		d := m[0][0].Mul(m[1][1]).Sub(m[0][1].Mul(m[1][0]))
		if !within(float64(d.Sub(ComplexOne[T]()).Abs()), 64*eps[T]()) {
			t.Fatal("local determinant")
		}
	}
	c := must(WeylCoordinates(u))
	if maxDiff(k.C[:], c[:]) > 0 || k.Phase <= -T(3.141592653589793) || k.Phase > T(3.141592653589793) {
		t.Fatal("coordinates or phase")
	}
	if err := checkChamber(k.C); err != nil {
		t.Fatal(err)
	}
	return k
}

func kakReplay[T Float](t *testing.T) {
	r := replay[T](t, "kak_decompose", func(_ string, _ []int, a []T) ([]T, error) {
		u := m4(a)
		k, err := KakDecompose(u)
		if err == nil {
			checkKak(t, u)
		}
		return k.C[:], err
	})
	t.Logf("kak_decompose: %+v", r)
	if r.rows != 21 || r.errorRows != 2 {
		t.Fatal(r)
	}
}
func TestKakDecomposeReplayRebuild(t *testing.T) { kakReplay[float64](t); kakReplay[float32](t) }
func kakCall[T Float](name string, a []T) ([]T, error) {
	switch name {
	case "three_cnot_angles":
		v, e := ThreeCnotAngles([3]T(a))
		return v[:], e
	case "three_cnot_circuit":
		v, e := ThreeCnotCircuit([3]T(a))
		return flat4(v), e
	case "synthesize":
		v, e := Synthesize(m4(a))
		return flat4(v), e
	default:
		return weylCall(name, a)
	}
}

func synthesisProperties[T Float](t *testing.T) {
	for _, c := range [][3]T{{}, {T(.3), T(.2), T(-.1)}, {T(.7), T(.4), T(.2)}} {
		u := must(CanonicalGate(c[0], c[1], c[2]))
		circuit := must(ThreeCnotCircuit(must(ThreeCnotAngles(c))))
		v := must(Synthesize(u))
		for i := range u {
			for j := range u[i] {
				u[i][j] = ComplexCis(-T(.7853981633974483)).Mul(u[i][j])
			}
		}
		if !within(maxDiff4(circuit, u), 64*eps[T]()) || !within(maxDiff4(v, u), 256*eps[T]()) {
			t.Fatal("circuit phase")
		}
	}
}

func TestSynthesizeThreeCnotProperties(t *testing.T) {
	synthesisProperties[float64](t)
	synthesisProperties[float32](t)
}
