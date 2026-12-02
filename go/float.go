package unitary

import "math"

// abs and floor are exact, and sqrt is correctly rounded (also for float32),
// matching libm for finite inputs. hypot, sin, cos and atan2 use Go algorithms
// rather than libm; float32 uses float64 intermediates then rounds to float32.
// These wrappers agree with Rust within fixture tolerances, not necessarily bits.
func is32[T Float]() bool { return T(1)+T(1.0/16777216) == T(1) }

func epsilon[T Float]() T {
	if is32[T]() {
		return fromF64[T](0x1p-23)
	}
	return fromF64[T](0x1p-52)
}
func fromF64[T Float](v float64) T { return T(v) }
func fromU32[T Float](v uint32) T  { return fromF64[T](float64(v)) }
func fromUsize[T Float](v uint) T {
	if v > math.MaxUint32 {
		return T(math.Inf(1))
	}
	return fromU32[T](uint32(v))
}
func toF64[T Float](v T) float64 { return float64(v) }
func fmin[T Float](x, y T) T {
	if x < y {
		return x
	}
	return y
}

func fmax[T Float](x, y T) T {
	if x > y {
		return x
	}
	return y
}
func abs[T Float](x T) T                { return T(math.Abs(float64(x))) }
func sqrt[T Float](x T) T               { return T(math.Sqrt(float64(x))) }
func hypot[T Float](x, y T) T           { return T(math.Hypot(float64(x), float64(y))) }
func sin[T Float](x T) T                { return T(math.Sin(float64(x))) }
func cos[T Float](x T) T                { return T(math.Cos(float64(x))) }
func atan2[T Float](y, x T) T           { return T(math.Atan2(float64(y), float64(x))) }
func floor[T Float](x T) T              { return T(math.Floor(float64(x))) }
func isNaN[T Float](x T) bool           { return math.IsNaN(float64(x)) }
func isFinite[T Float](x T) bool        { return !isNaN(x) && !math.IsInf(float64(x), 0) }
func unitaryTolerance[T Float]() T      { return fromF64[T](1.0 / 1024) }
func invalid(name, reason string) error { return &InvalidInputError{Name: name, Reason: reason} }
func noValue(reason string) error       { return &NoValueError{Reason: reason} }
func require(ok bool, name, reason string) error {
	if !ok {
		return invalid(name, reason)
	}
	return nil
}

func checkFinite[T Float](name string, x T) error {
	return require(isFinite(x), name, "must be finite")
}

func checkEntries[T Float](name string, m []Complex[T]) error {
	for _, z := range m {
		if !z.IsFinite() {
			return invalid(name, "each entry must be finite")
		}
	}
	return nil
}

func checkUnitary[T Float](name string, d int, m []Complex[T]) error {
	if err := checkEntries(name, m); err != nil {
		return err
	}
	return require(defect(d, m) <= unitaryTolerance[T](), name, "must be unitary")
}

func checkSymmetric[T Float](name string, m Mat4[T]) error {
	for i := 0; i < 4; i++ {
		for j := 0; j < i; j++ {
			e := m[i][j].Sub(m[j][i])
			if abs(e.Re) > unitaryTolerance[T]() || abs(e.Im) > unitaryTolerance[T]() {
				return invalid(name, "must be symmetric")
			}
		}
	}
	return nil
}

func checkDim(name string, d int) error {
	return require(d >= 1 && d <= MaxDim, name, "must be in 1 ..= MAX_DIM")
}

func checkSlice[T Float](name string, d int, u []Complex[T]) error {
	if len(u) != d*d {
		return invalid(name, "has the wrong length")
	}
	return checkEntries(name, u)
}

func checkSliceUnitary[T Float](name string, d int, u []Complex[T]) error {
	if err := checkSlice(name, d, u); err != nil {
		return err
	}
	return checkUnitary(name, d, u)
}

func defect[T Float](d int, u []Complex[T]) T {
	var e T
	for i := 0; i < d; i++ {
		for j := 0; j < d; j++ {
			s := ComplexZero[T]()
			for k := 0; k < d; k++ {
				s = s.Add(u[k*d+i].Conj().Mul(u[k*d+j]))
			}
			if i == j {
				s = s.Sub(ComplexOne[T]())
			}
			if !s.IsFinite() {
				return T(math.Inf(1))
			}
			e = fmax(fmax(e, abs(s.Re)), abs(s.Im))
		}
	}
	return e
}
