package unitary

import (
	"os"
	"regexp"
	"strings"
	"testing"
)

func weylCall[T Float](name string, a []T) ([]T, error) {
	var c [3]T
	var v T
	var err error
	switch name {
	case "weyl_coordinates":
		c, err = WeylCoordinates(m4(a))
	case "mirror_weyl_coordinates":
		c, err = MirrorWeylCoordinates(m4(a))
	case "mirror_from_weyl":
		c, err = MirrorFromWeyl([3]T(a))
	case "cnot_count_from_weyl":
		n, e := CnotCountFromWeyl([3]T(a[:3]), a[3])
		return []T{T(n)}, e
	case "cnot_count":
		n, e := CnotCount(m4(a[:32]), a[32])
		return []T{T(n)}, e
	case "is_perfect_entangler":
		b, e := IsPerfectEntangler([3]T(a))
		if b {
			v = 1
		}
		return []T{v}, e
	default:
		panic(name)
	}
	return c[:], err
}
func weylReplay[T Float](t *testing.T) {
	r := replay[T](t, "weyl_coordinates", func(_ string, _ []int, a []T) ([]T, error) { return weylCall("weyl_coordinates", a) })
	t.Logf("weyl_coordinates: %+v", r)
	if r.rows != 21 || r.errorRows != 2 {
		t.Fatal(r)
	}
}
func TestWeylCoordinatesReplay(t *testing.T) { weylReplay[float64](t); weylReplay[float32](t) }
