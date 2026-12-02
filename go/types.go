package unitary

// Mat2 is a dimensionless 2 by 2 complex operator, row-major; no validation or errors.
type (
	Mat2[T Float] [2][2]Complex[T]
	// Mat4 is a dimensionless 4 by 4 complex operator, row-major, index 2*q0+q1; no validation or errors.
	Mat4[T Float] [4][4]Complex[T]
	// RealMat4 is a dimensionless real 4 by 4 matrix, row-major; no validation or errors.
	RealMat4[T Float] [4][4]T
)

// MaxDim is the largest accepted slice operator dimension (16, four qubits).
const (
	MaxDim = 16
	// MaxMoves is the maximum number of chamber reduction steps (10).
	MaxMoves = 10
)

// EulerAngles holds theta in [0,pi] and phi, lambda, phase in (-pi,pi], in radians; no validation or errors.
type (
	EulerAngles[T Float] struct{ Theta, Phi, Lambda, Phase T }
	// LocalFactors represents u = exp(i*Phase) kron(A,B), A,B in SU(2); Phase in (-pi,pi] radians; no validation or errors.
	LocalFactors[T Float] struct {
		Phase T
		A, B  Mat2[T]
	}
)

// KakDecomposition represents u = exp(i*Phase) kron(A0,A1) Can(C) kron(B0,B1).
// Phase is in (-pi,pi] radians; pi/4 >= C[0] >= C[1] >= abs(C[2]); factors in SU(2). No validation or errors.
type KakDecomposition[T Float] struct {
	Phase  T
	A0, A1 Mat2[T]
	C      [3]T
	B0, B1 Mat2[T]
}

// SymmetricEigen represents m = O diag(exp(i*Phases)) O transpose.
// Phases ascend in [-pi,pi] radians; O is real orthogonal with determinant 1. No validation or errors.
type SymmetricEigen[T Float] struct {
	Phases [4]T
	O      RealMat4[T]
}

// ChamberMoveKind identifies a chamber transformation; dimensionless, no validation or errors.
type ChamberMoveKind uint8

const (
	// ChamberMoveNone leaves coordinates unchanged.
	ChamberMoveNone ChamberMoveKind = iota
	// ChamberMoveShift subtracts K*pi/2 radians from coordinate Axis.
	ChamberMoveShift
	// ChamberMoveSwap exchanges coordinates I and J.
	ChamberMoveSwap
	// ChamberMoveFlip negates coordinates I and J.
	ChamberMoveFlip
)

// ChamberMove records a transformation; axes are 0..2, I < J, K counts pi/2 turns; no validation or errors.
type ChamberMove struct {
	Kind       ChamberMoveKind
	Axis, I, J int
	K          int32
}

// NewChamberMoveNone returns the identity transformation; dimensionless, no errors.
func NewChamberMoveNone() ChamberMove { return ChamberMove{} }

// NewChamberMoveShift returns x[axis] -= k*pi/2 radians; no validation or errors.
func NewChamberMoveShift(axis int, k int32) ChamberMove {
	return ChamberMove{Kind: ChamberMoveShift, Axis: axis, K: k}
}

// NewChamberMoveSwap returns a swap of coordinates i,j; dimensionless, no validation or errors.
func NewChamberMoveSwap(i, j int) ChamberMove { return ChamberMove{Kind: ChamberMoveSwap, I: i, J: j} }

// NewChamberMoveFlip returns a sign flip of coordinates i,j; dimensionless, no validation or errors.
func NewChamberMoveFlip(i, j int) ChamberMove { return ChamberMove{Kind: ChamberMoveFlip, I: i, J: j} }

// ChamberReduction holds adjusted half phases Theta (sum zero), Raw = ((t0+t1)/2,(t1+t3)/2,(t0+t3)/2),
// and chamber C in radians: pi/4 >= C[0] >= C[1] >= abs(C[2]), with C[0] overshoot <= 4096*epsilon.
// Moves[:Count] records the ordered steps. No validation or errors.
type ChamberReduction[T Float] struct {
	Theta  [4]T
	Raw, C [3]T
	Moves  [MaxMoves]ChamberMove
	Count  int
}
