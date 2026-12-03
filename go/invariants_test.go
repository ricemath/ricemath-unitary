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
