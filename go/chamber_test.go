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

// The independent canonical gate is exp(i*a*XX) exp(i*b*YY) exp(i*c*ZZ).
func testCanonical(c [3]float64) Mat4[float64] {
	u := testIdentity()
	for k, x := range c {
		pp := testKron(testPauli(k), testPauli(k))
		f := testIdentity()
		for n := 0; n < 16; n++ {
			i, j := n/4, n%4
			f[i][j] = f[i][j].Scale(math.Cos(x)).Add(pp[i][j].Scale(math.Sin(x)).MulI())
		}
		u = mul4(u, f)
	}
	return u
}

func testIdentity() (m Mat4[float64]) {
	for i := range m {
		m[i][i] = ComplexOne[float64]()
	}
	return m
}

func testPauli(k int) Mat2[float64] {
	o, l, i := ComplexZero[float64](), ComplexOne[float64](), NewComplex(0.0, 1.0)
	return [3]Mat2[float64]{{{o, l}, {l, o}}, {{o, i.Neg()}, {i, o}}, {{l, o}, {o, l.Neg()}}}[k]
}

func testKron(a, b Mat2[float64]) (m Mat4[float64]) {
	for n := 0; n < 16; n++ {
		i, j := n/4, n%4
		m[i][j] = a[i/2][j/2].Mul(b[i%2][j%2])
	}
	return m
}

func TestWeylChamberStepsAreGateIdentities(t *testing.T) {
	shifted := 0
	for _, abc := range [][3]float64{{0.5, 0.25, -0.125}, {1.1, -0.4, 0.3}, {-0.2, 0.7, -0.65}, {2, 1.3, -0.9}, {math.Pi / 4, 0.3, -0.2}, {-1.4, -0.2, 0.75}, {0.3, 0.1, -0.05}} {
		p := chamberPhases(abc[0], abc[1], abc[2])
		for i, x := range p {
			p[i] = x - 2*math.Pi*math.Floor((x+math.Pi)/(2*math.Pi))
		}
		r, err := WeylChamber(p)
		assertChecks(t, err == nil)
		old := r.Raw
		for _, m := range r.Moves[:r.Count] {
			next := old
			v, rr := testIdentity(), testIdentity()
			switch m.Kind {
			case ChamberMoveShift:
				next[m.Axis] -= float64(m.K) * math.Pi / 2
				pp := testKron(testPauli(m.Axis), testPauli(m.Axis))
				angle := float64(m.K) * math.Pi / 2
				for n := 0; n < 16; n++ {
					i, j := n/4, n%4
					rr[i][j] = rr[i][j].Scale(math.Cos(angle)).Add(pp[i][j].Scale(math.Sin(angle)).MulI())
				}
				if m.Axis == 0 && m.K == 1 {
					shifted++
				}
			case ChamberMoveSwap:
				next[m.I], next[m.J] = next[m.J], next[m.I]
				axis := 3 - m.I - m.J
				pauli := testPauli(axis)
				var rot Mat2[float64]
				for n := 0; n < 4; n++ {
					i, j := n/2, n%2
					rot[i][j] = pauli[i][j].Scale(-math.Sin(math.Pi / 4)).MulI()
					if i == j {
						rot[i][j] = rot[i][j].Add(ComplexReal(math.Cos(math.Pi / 4)))
					}
				}
				v = testKron(rot, rot)
			case ChamberMoveFlip:
				next[m.I], next[m.J] = -next[m.I], -next[m.J]
				pauli := testPauli(3 - m.I - m.J)
				for i := range pauli {
					for j := range pauli[i] {
						pauli[i][j] = pauli[i][j].MulI()
					}
				}
				v = testKron(pauli, Mat2[float64]{{{Re: 1}, {}}, {{}, {Re: 1}}})
			case ChamberMoveNone:
				t.Fatal("unused move in active list")
			}
			assertChecks(t, maxDiff4(testCanonical(old), mul4(v, mul4(testCanonical(next), mul4(adjoint4(v), rr)))) < 64*eps[float64]())
			old = next
		}
		assertChecks(t, maxDiff(old[:], r.C[:]) < 1e-15, r.C[0] <= math.Pi/4+4096*eps[float64](), r.C[0] >= r.C[1], r.C[1] >= math.Abs(r.C[2]))
	}
	assertChecks(t, shifted > 0)
}
