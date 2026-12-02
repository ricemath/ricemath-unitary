package unitary

// Complex is Re + i Im, dimensionless; construction and arithmetic do not validate or return errors.
type Complex[T Float] struct{ Re, Im T }

// NewComplex returns re + i im, dimensionless; no errors.
func NewComplex[T Float](re, im T) Complex[T] { return Complex[T]{re, im} }

// ComplexReal returns re + i 0, dimensionless; no errors.
func ComplexReal[T Float](re T) Complex[T] { return NewComplex(re, T(0)) }

// ComplexZero returns 0 + i 0, dimensionless; no errors.
func ComplexZero[T Float]() Complex[T] { return ComplexReal(T(0)) }

// ComplexOne returns 1 + i 0, dimensionless; no errors.
func ComplexOne[T Float]() Complex[T] { return ComplexReal(T(1)) }

// Conj returns Re - i Im, in the same units; no errors.
func (z Complex[T]) Conj() Complex[T] { return NewComplex(z.Re, -z.Im) }

// NormSqr returns Re squared + Im squared, in squared units; no errors.
func (z Complex[T]) NormSqr() T { return T(z.Re*z.Re) + T(z.Im*z.Im) }

// Abs returns hypot(Re, Im), in the same units; no errors.
func (z Complex[T]) Abs() T { return hypot(z.Re, z.Im) }

// Scale returns (Re*s, Im*s), in product units; no errors.
func (z Complex[T]) Scale(s T) Complex[T] { return NewComplex(z.Re*s, z.Im*s) }

// IsFinite reports whether both components are finite; unitless, no errors.
func (z Complex[T]) IsFinite() bool { return isFinite(z.Re) && isFinite(z.Im) }

// Arg returns atan2(Im + 0, Re + 0) in [-pi, pi] radians; no errors.
func (z Complex[T]) Arg() T { return atan2(z.Im+T(0), z.Re+T(0)) }

// ComplexCis returns exp(i*t) = cos(t) + i sin(t), dimensionless, t in radians; no errors.
func ComplexCis[T Float](t T) Complex[T] { return NewComplex(cos(t), sin(t)) }

// MulI returns (-Im, Re), in the same units; no errors.
func (z Complex[T]) MulI() Complex[T] { return NewComplex(-z.Im, z.Re) }

// Add returns z + q, in the same units; no errors.
func (z Complex[T]) Add(q Complex[T]) Complex[T] { return NewComplex(z.Re+q.Re, z.Im+q.Im) }

// Sub returns z - q, in the same units; no errors.
func (z Complex[T]) Sub(q Complex[T]) Complex[T] { return NewComplex(z.Re-q.Re, z.Im-q.Im) }

// Mul returns (Re*q.Re - Im*q.Im) + i (Re*q.Im + Im*q.Re), in product units; no errors.
func (z Complex[T]) Mul(q Complex[T]) Complex[T] {
	return NewComplex(T(z.Re*q.Re)-T(z.Im*q.Im), T(z.Re*q.Im)+T(z.Im*q.Re))
}

// Neg returns -z, in the same units; no errors.
func (z Complex[T]) Neg() Complex[T] { return NewComplex(-z.Re, -z.Im) }
