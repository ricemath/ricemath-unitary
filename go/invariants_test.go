package unitary

import "testing"

func invariantCall[T Float](name string, a []T) ([]T, error) {
	var g [3]T
	var v T
	var err error
	switch name {
	case "makhlin_invariants":
		g, err = MakhlinInvariants(m4(a))
		return g[:], err
	case "makhlin_from_weyl":
		g, err = MakhlinFromWeyl([3]T(a))
		return g[:], err
	case "entangling_power_from_weyl":
		v, err = EntanglingPowerFromWeyl([3]T(a))
	case "entangling_power":
		v, err = EntanglingPower(m4(a))
	case "locally_equivalent":
		var b bool
		b, err = LocallyEquivalent(m4(a[:32]), m4(a[32:64]), a[64])
		if b {
			v = 1
		}
	default:
		panic(name)
	}
	return []T{v}, err
}

func invariantsReplay[T Float](t *testing.T) {
	for _, name := range []string{"makhlin_invariants", "makhlin_from_weyl"} {
		r := replay[T](t, name, func(_ string, _ []int, a []T) ([]T, error) { return invariantCall(name, a) })
		t.Logf("%s: %+v", name, r)
		want := 21
		if name == "makhlin_from_weyl" {
			want = 9
		}
		if r.rows != want {
			t.Fatal(r)
		}
	}
	replayGateData(t, "ent_power", invariantCall[T], 144)
}

func TestEntanglingPowerMakhlinReplay(t *testing.T) {
	invariantsReplay[float64](t)
	invariantsReplay[float32](t)
}

func invariantProperties[T Float](t *testing.T) {
	for i, cols := range [][4]int{{0, 1, 2, 3}, {0, 1, 3, 2}, {0, 2, 1, 3}} {
		u := permutationGate[T](cols)
		g := must(MakhlinInvariants(u))
		want := [3][3]T{{1, 0, 3}, {0, 0, 1}, {-1, 0, -3}}[i]
		if !within(maxDiff(g[:], want[:]), 64*eps[T]()) {
			t.Fatal("named invariants", g)
		}
		power := [3]T{0, T(2.0 / 9), 0}[i]
		if !closeValue(must(EntanglingPower(u)), power, 64) {
			t.Fatal("named power")
		}
	}
	left := must(Kron(must(U3(T(.4), T(-.7), T(1.2))), must(U3(T(1.3), T(.2), T(-.6)))))
	right := must(Kron(must(U3(T(-.8), T(1.1), T(.3))), must(U3(T(2), T(-.4), T(.9)))))
	for _, c := range [][3]T{{}, {T(.7853981633974483), 0, 0}, {T(.7853981633974483), T(.7853981633974483), T(.7853981633974483)}, {T(.6), T(.3), T(-.2)}, {T(.4), T(.4), T(1e-7)}} {
		u := must(CanonicalGate(c[0], c[1], c[2]))
		g, h := must(MakhlinInvariants(u)), must(MakhlinFromWeyl(c))
		if !within(maxDiff(g[:], h[:]), 64*eps[T]()) {
			t.Fatal("coordinates", g, h)
		}
		v := mul4(mul4(left, u), right)
		if !must(LocallyEquivalent(u, v, T(256)*epsilon[T]())) {
			t.Fatal("local invariance")
		}
		if !closeValue(must(EntanglingPower(u)), must(EntanglingPowerFromWeyl(c)), 256) {
			t.Fatal("power agreement")
		}
	}
	for _, a := range []T{T(1e-7), T(1e-9), T(1e-12)} {
		leading := T(8.0/9) * T(a*a)
		if !within(float64(abs(must(EntanglingPowerFromWeyl([3]T{a, 0, 0}))/leading-1)), 16*eps[T]()+2*float64(a*a)) {
			t.Fatal("small power")
		}
	}
}

func TestEntanglingPowerMakhlinLocalProperties(t *testing.T) {
	invariantProperties[float64](t)
	invariantProperties[float32](t)
}

func TestEntanglingPowerLocalToleranceBoundaries(t *testing.T) {
	u, v := must(CanonicalGate(.2, .1, 0.0)), must(CanonicalGate(.5, .3, .1))
	a, b := must(MakhlinInvariants(u)), must(MakhlinInvariants(v))
	delta := maxDiff(a[:], b[:])
	if !must(LocallyEquivalent(u, v, delta)) || must(LocallyEquivalent(u, v, delta*.99)) || !must(LocallyEquivalent(u, u, -num("0"))) {
		t.Fatal("tolerance boundary")
	}
}
