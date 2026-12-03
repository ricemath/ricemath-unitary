package unitary

import "math"

// WeylCoordinates returns c in radians, pi/4>=c0>=c1>=abs(c2), from the
// phases of y^T y, y the magic basis of the special unitary polar factor of u.
// InvalidInputError names u for nonfinite or nonunitary inputs;
// NoValueError reports polar, eigen decomposition, or chamber reduction failure.
func WeylCoordinates[T Float](u Mat4[T]) ([3]T, error) {
	x, _, err := SpecialUnitary(u)
	if err != nil {
		return [3]T{}, err
	}
	y, err := MagicBasis(x)
	if err != nil {
		return [3]T{}, err
	}
	e, err := SymmetricUnitaryEigen(transposeProduct(y))
	if err != nil {
		return [3]T{}, noValue("Weyl symmetric unitary eigen decomposition failed")
	}
	r, err := WeylChamber(e.Phases)
	if err != nil {
		return [3]T{}, noValue("Weyl chamber reduction failed")
	}
	return r.C, nil
}

func transposeProduct[T Float](y Mat4[T]) Mat4[T] {
	var m Mat4[T]
	for i := range m {
		for j := range m[i] {
			for k := 0; k < 4; k++ {
				m[i][j] = m[i][j].Add(y[k][i].Mul(y[k][j]))
			}
		}
	}
	return m
}

// MirrorWeylCoordinates returns the chamber coordinates of u*SWAP in radians.
// Errors follow WeylCoordinates, with InvalidInputError naming u.
func MirrorWeylCoordinates[T Float](u Mat4[T]) ([3]T, error) {
	var swap Mat4[T]
	swap[0][0] = ComplexOne[T]()
	swap[1][2] = ComplexOne[T]()
	swap[2][1] = ComplexOne[T]()
	swap[3][3] = ComplexOne[T]()
	return WeylCoordinates(mul[T, [4]Complex[T]](u, swap))
}

// MirrorFromWeyl returns coordinates of Can(c)*SWAP in radians.
// InvalidInputError names c for nonfinite or out-of-chamber coordinates;
// NoValueError reports decomposition failure.
func MirrorFromWeyl[T Float](c [3]T) ([3]T, error) {
	if err := checkChamber(c); err != nil {
		return [3]T{}, err
	}
	can, err := CanonicalGate(c[0], c[1], c[2])
	if err != nil {
		return [3]T{}, err
	}
	return MirrorWeylCoordinates(can)
}

func checkChamber[T Float](c [3]T) error {
	for _, v := range c {
		if err := checkFinite("c", v); err != nil {
			return err
		}
	}
	e := T(4096) * epsilon[T]()
	return require(c[0] <= T(math.Pi/4)+e && c[1] <= c[0]+e && abs(c[2]) <= c[1]+e, "c", "must be inside the Weyl chamber")
}

// CnotCountFromWeyl returns the dimensionless minimal CNOT count: 0 for
// |c|<=tol, 1 near (pi/4,0,0), 2 for |c2|<=tol, otherwise 3 (radians).
// InvalidInputError checks c in the chamber first, then finite nonnegative tol.
func CnotCountFromWeyl[T Float](c [3]T, tol T) (uint32, error) {
	if err := checkChamber(c); err != nil {
		return 0, err
	}
	if err := checkFinite("tol", tol); err != nil {
		return 0, err
	}
	if tol < 0 {
		return 0, invalid("tol", "must not be negative")
	}
	small := func(x T) bool { return abs(x) <= tol }
	switch {
	case small(c[0]) && small(c[1]) && small(c[2]):
		return 0, nil
	case small(c[0]-T(math.Pi/4)) && small(c[1]) && small(c[2]):
		return 1, nil
	case small(c[2]):
		return 2, nil
	default:
		return 3, nil
	}
}

// CnotCount returns CnotCountFromWeyl(WeylCoordinates(u),tol), dimensionless;
// tol is in radians. Errors check u before c and finite nonnegative tol.
func CnotCount[T Float](u Mat4[T], tol T) (uint32, error) {
	c, err := WeylCoordinates(u)
	if err != nil {
		return 0, err
	}
	return CnotCountFromWeyl(c, tol)
}

// IsPerfectEntangler reports whether the largest circular gap of sorted
// angles 2*(c0-c1+c2,c0+c1-c2,-c0-c1-c2,-c0+c1+c2) is <=pi+16*epsilon.
// Coordinates are radians; InvalidInputError names c for invalid chamber input.
func IsPerfectEntangler[T Float](c [3]T) (bool, error) {
	if err := checkChamber(c); err != nil {
		return false, err
	}
	angle := func(l T) T {
		t := T(2) * l
		if t > T(math.Pi) {
			return t - T(2*math.Pi)
		}
		if t <= -T(math.Pi) {
			return t + T(2*math.Pi)
		}
		return t
	}
	order := func(x, y T) (T, T) {
		if x <= y {
			return x, y
		}
		return y, x
	}
	c0, c1, c2 := c[0], c[1], c[2]
	a, b := order(angle(c0-c1+c2), angle(c0+c1-c2))
	d, e := order(angle(-c0-c1-c2), angle(-c0+c1+c2))
	first, p := order(a, d)
	q, last := order(b, e)
	second, third := order(p, q)
	limit := T(math.Pi) + T(16)*epsilon[T]()
	return second-first <= limit && third-second <= limit && last-third <= limit && first-last+T(2*math.Pi) <= limit, nil
}
