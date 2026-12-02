package unitary

import (
	"math"
	"testing"
)

func TestWeylChamberReplay(t *testing.T) {
	chamberReplay[float64](t)
	chamberReplay[float32](t)
}

func chamberReplay[T Float](t *testing.T) {
	t.Helper()
	r := replay[T](t, "weyl_chamber", func(_ string, _ []int, a []T) ([]T, error) {
		c, err := WeylChamber([4]T(a))
		return c.C[:], err
	})
	assertChecks(t, r.rows == 12, r.errorRows == 2)
	t.Logf("%+v", r)
}

func TestWeylChamberIdentityAndSwapClasses(t *testing.T) {
	r, err := WeylChamber([4]float64{})
	assertChecks(t, err == nil, r.Count == 0, maxDiff(r.C[:], []float64{0, 0, 0}) <= 0)
	h := math.Pi / 2
	r, err = WeylChamber([4]float64{h, h, h, -3 * h})
	assertChecks(t, err == nil)
	for _, c := range r.C {
		assertChecks(t, math.Abs(c-math.Pi/4) < 1e-15)
	}
}

func TestWeylChamberSnapAndErrors(t *testing.T) {
	r, err := WeylChamber(chamberPhases(math.Pi/4, 0.1, -0.2))
	assertChecks(t, err == nil, math.Abs(r.C[0]-math.Pi/4) < 1e-15, math.Abs(r.C[1]-0.2) < 1e-15, math.Abs(r.C[2]-0.1) < 1e-15)
	for _, m := range r.Moves[:r.Count] {
		assertChecks(t, m.Kind != ChamberMoveNone)
	}
	for _, p := range [][4]float64{{0.5, 0, 0, 0}, {math.NaN(), 0, 0, 0}, {math.Inf(1), 0, 0, 0}, {0.5, 0, math.NaN(), 0}} {
		_, err := WeylChamber(p)
		assertChecks(t, errorMatches(err, "InvalidInput:phases"))
	}
	_, err = WeylChamber([4]float32{float32(math.NaN())})
	assertChecks(t, errorMatches(err, "InvalidInput:phases"))
}

func chamberPhases(a, b, c float64) [4]float64 {
	return [4]float64{2 * (a - b + c), 2 * (a + b - c), 2 * (-a - b - c), 2 * (-a + b + c)}
}
