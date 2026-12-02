package unitary

import "testing"

func TestEulerAnglesLocalFactorsKakDecompositionSymmetricEigenChamberReduction(t *testing.T) {
	var e EulerAngles[float64]
	if e.Theta != 0 || e.Phase != 0 || MaxDim != 16 {
		t.Fatal("defaults")
	}
	m := Mat2[float32]{{ComplexOne[float32](), ComplexZero[float32]()}, {ComplexZero[float32](), ComplexOne[float32]()}}
	l := LocalFactors[float32]{A: m, B: m}
	if l.A != l.B {
		t.Fatal("local factors")
	}
	var k KakDecomposition[float64]
	var s SymmetricEigen[float32]
	var r ChamberReduction[float64]
	if len(k.C) != 3 || len(s.Phases) != 4 || len(r.Moves) != MaxMoves || r.Moves[0] != NewChamberMoveNone() || r.Count != 0 {
		t.Fatal("result shapes")
	}
}

func TestChamberMove(t *testing.T) {
	if NewChamberMoveSwap(0, 1) == NewChamberMoveFlip(0, 1) || NewChamberMoveShift(0, 1) == NewChamberMoveNone() {
		t.Fatal("variants")
	}
	if v := NewChamberMoveShift(2, -1); v.Kind != ChamberMoveShift || v.Axis != 2 || v.K != -1 {
		t.Fatal(v)
	}
	if v := NewChamberMoveSwap(0, 2); v.I != 0 || v.J != 2 {
		t.Fatal(v)
	}
}
