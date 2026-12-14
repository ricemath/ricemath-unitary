package main

import (
	"fmt"
	"math"

	unitary "ricemath.com/unitary"
)

var _ = math.Pi

func ex0() {
	u, err := unitary.Rx(math.Pi / 2)
	if err != nil {
		panic(err)
	}
	fmt.Printf("%.6f %.6f\n", u[0][0].Re, u[0][1].Im)
}

func ex1() {
	u, err := unitary.Ry(math.Pi / 2)
	if err != nil {
		panic(err)
	}
	fmt.Printf("%.6f %.6f\n", u[0][0].Re, u[1][0].Re)
}

func ex2() {
	u, err := unitary.Rz(math.Pi / 2)
	if err != nil {
		panic(err)
	}
	fmt.Printf("%.6f %.6f\n", u[0][0].Im, u[1][1].Im)
}

func ex3() {
	u, err := unitary.U3(math.Pi/2, 0, math.Pi)
	if err != nil {
		panic(err)
	}
	fmt.Printf("%.6f %.6f\n", u[0][0].Re, u[1][1].Re)
}

func ex4() {
	u, err := unitary.CanonicalGate(0.3, 0.2, 0.1)
	if err != nil {
		panic(err)
	}
	fmt.Printf("%.6f %.6f\n", u[0][0].Re, u[0][0].Im)
}

func ex5() {
	x, _ := unitary.Rx(math.Pi)
	z, _ := unitary.Rz(math.Pi)
	k, err := unitary.Kron(x, z)
	if err != nil {
		panic(err)
	}
	fmt.Printf("%.6f %.6f\n", k[0][2].Im, k[1][3].Re)
}

func ex6() {
	u, _ := unitary.CanonicalGate(0.3, 0.2, 0.1)
	s, phase, err := unitary.SpecialUnitary(u)
	if err != nil {
		panic(err)
	}
	fmt.Printf("%.6f %.6f\n", s[0][0].Re, phase)
}

func ex7() {
	u, _ := unitary.CanonicalGate(0.3, 0.2, 0.1)
	m, err := unitary.MagicBasis(u)
	if err != nil {
		panic(err)
	}
	fmt.Printf("%.6f %.6f\n", m[0][0].Re, m[0][0].Im)
}

func ex8() {
	u, _ := unitary.CanonicalGate(0.3, 0.2, 0.1)
	y, _ := unitary.MagicBasis(u)
	back, err := unitary.FromMagicBasis(y)
	if err != nil {
		panic(err)
	}
	fmt.Printf("%.6f %.6f\n", back[0][0].Re, back[0][0].Im)
}

func ex9() {
	u, _ := unitary.CanonicalGate(0.3, 0.2, 0.1)
	y, _ := unitary.MagicBasis(u)
	e, err := unitary.SymmetricUnitaryEigen(y)
	if err != nil {
		panic(err)
	}
	fmt.Printf("%.6f %.6f\n", e.Phases[0], e.Phases[3])
}

func ex10() {
	u := []unitary.Complex[float64]{{Re: 0.9641003012657166, Im: 0.26553842425346375}}
	defect, err := unitary.UnitarityDefect(1, u)
	if err != nil {
		panic(err)
	}
	fmt.Printf("%.6g\n", defect)
}

func ex11() {
	a, _ := unitary.Rx(0.30)
	b, _ := unitary.Rx(0.31)
	u := []unitary.Complex[float64]{a[0][0], a[0][1], a[1][0], a[1][1]}
	v := []unitary.Complex[float64]{b[0][0], b[0][1], b[1][0], b[1][1]}
	t, err := unitary.TraceOverlap(2, u, v)
	if err != nil {
		panic(err)
	}
	fmt.Printf("%.6f %.6f\n", t.Re, t.Im)
}

func ex12() {
	a, _ := unitary.Rx(0.30)
	b, _ := unitary.Rx(0.31)
	u := []unitary.Complex[float64]{a[0][0], a[0][1], a[1][0], a[1][1]}
	v := []unitary.Complex[float64]{b[0][0], b[0][1], b[1][0], b[1][1]}
	f, err := unitary.ProcessFidelity(2, u, v)
	if err != nil {
		panic(err)
	}
	fmt.Printf("%.8f\n", f)
}

func ex13() {
	a, _ := unitary.Rx(0.30)
	b, _ := unitary.Rx(0.31)
	u := []unitary.Complex[float64]{a[0][0], a[0][1], a[1][0], a[1][1]}
	v := []unitary.Complex[float64]{b[0][0], b[0][1], b[1][0], b[1][1]}
	f, err := unitary.AverageGateFidelity(2, u, v)
	if err != nil {
		panic(err)
	}
	fmt.Printf("%.8f\n", f)
}

func ex14() {
	a, _ := unitary.Rx(0.30)
	b, _ := unitary.Rx(0.31)
	u := []unitary.Complex[float64]{a[0][0], a[0][1], a[1][0], a[1][1]}
	v := []unitary.Complex[float64]{b[0][0], b[0][1], b[1][0], b[1][1]}
	f, err := unitary.AverageGateInfidelity(2, u, v)
	if err != nil {
		panic(err)
	}
	fmt.Printf("%.6g\n", f)
}

func ex15() {
	a, _ := unitary.Rx(0.30)
	b, _ := unitary.Rx(0.31)
	u := []unitary.Complex[float64]{a[0][0], a[0][1], a[1][0], a[1][1]}
	v := []unitary.Complex[float64]{b[0][0], b[0][1], b[1][0], b[1][1]}
	x, err := unitary.FrobeniusDistance(2, u, v)
	if err != nil {
		panic(err)
	}
	fmt.Printf("%.6f\n", x)
}

func ex16() {
	a, _ := unitary.Rx(0.30)
	b, _ := unitary.Rx(0.31)
	u := []unitary.Complex[float64]{a[0][0], a[0][1], a[1][0], a[1][1]}
	v := []unitary.Complex[float64]{b[0][0], b[0][1], b[1][0], b[1][1]}
	x, err := unitary.PhaseInvariantDistance(2, u, v)
	if err != nil {
		panic(err)
	}
	fmt.Printf("%.6f\n", x)
}

func ex17() {
	u, _ := unitary.U3(0.7, 0.4, 0.2)
	a, err := unitary.ZyzAngles(u)
	if err != nil {
		panic(err)
	}
	fmt.Printf("%.6f %.6f %.6f %.6f\n", a.Theta, a.Phi, a.Lambda, a.Phase)
}

func ex18() {
	u, _ := unitary.U3(0.7, 0.4, 0.2)
	a, err := unitary.U3Angles(u)
	if err != nil {
		panic(err)
	}
	fmt.Printf("%.6f %.6f %.6f %.6f\n", a.Theta, a.Phi, a.Lambda, a.Phase)
}

func ex19() {
	u, _ := unitary.U3(0.7, 0.4, 0.2)
	a, err := unitary.ZxzAngles(u)
	if err != nil {
		panic(err)
	}
	fmt.Printf("%.6f %.6f %.6f %.6f\n", a.Theta, a.Phi, a.Lambda, a.Phase)
}

func ex20() {
	r, err := unitary.WeylChamber([4]float64{0, 0, 0, 0})
	if err != nil {
		panic(err)
	}
	fmt.Printf("%.6f %.6f %.6f\n", r.C[0], r.C[1], r.C[2])
}

func ex21() {
	u, _ := unitary.CanonicalGate(0.3, 0.2, 0.1)
	c, err := unitary.WeylCoordinates(u)
	if err != nil {
		panic(err)
	}
	fmt.Printf("%.6f %.6f %.6f\n", c[0], c[1], c[2])
}

func ex22() {
	u, _ := unitary.CanonicalGate(0.3, 0.2, 0.1)
	g, err := unitary.MakhlinInvariants(u)
	if err != nil {
		panic(err)
	}
	fmt.Printf("%.6f %.6f %.6f\n", g[0], g[1], g[2])
}

func ex23() {
	g, err := unitary.MakhlinFromWeyl([3]float64{0.3, 0.2, 0.1})
	if err != nil {
		panic(err)
	}
	fmt.Printf("%.6f %.6f %.6f\n", g[0], g[1], g[2])
}

func ex24() {
	u, _ := unitary.CanonicalGate(0.3, 0.2, 0.1)
	k, err := unitary.KakDecompose(u)
	if err != nil {
		panic(err)
	}
	fmt.Printf("%.6f %.6f %.6f %.6f\n", k.Phase, k.C[0], k.C[1], k.C[2])
}

func ex25() {
	x, _ := unitary.Rx(0.4)
	y, _ := unitary.Ry(0.9)
	u, _ := unitary.Kron(x, y)
	f, err := unitary.KronFactor(u)
	if err != nil {
		panic(err)
	}
	fmt.Printf("%.6f %.6f\n", f.Phase, f.A[0][0].Re)
}

func main() {
	fmt.Println("=== 0")
	ex0()
	fmt.Println("=== 1")
	ex1()
	fmt.Println("=== 2")
	ex2()
	fmt.Println("=== 3")
	ex3()
	fmt.Println("=== 4")
	ex4()
	fmt.Println("=== 5")
	ex5()
	fmt.Println("=== 6")
	ex6()
	fmt.Println("=== 7")
	ex7()
	fmt.Println("=== 8")
	ex8()
	fmt.Println("=== 9")
	ex9()
	fmt.Println("=== 10")
	ex10()
	fmt.Println("=== 11")
	ex11()
	fmt.Println("=== 12")
	ex12()
	fmt.Println("=== 13")
	ex13()
	fmt.Println("=== 14")
	ex14()
	fmt.Println("=== 15")
	ex15()
	fmt.Println("=== 16")
	ex16()
	fmt.Println("=== 17")
	ex17()
	fmt.Println("=== 18")
	ex18()
	fmt.Println("=== 19")
	ex19()
	fmt.Println("=== 20")
	ex20()
	fmt.Println("=== 21")
	ex21()
	fmt.Println("=== 22")
	ex22()
	fmt.Println("=== 23")
	ex23()
	fmt.Println("=== 24")
	ex24()
	fmt.Println("=== 25")
	ex25()
}
