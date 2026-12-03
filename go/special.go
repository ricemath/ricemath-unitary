package unitary

// SpecialUnitary returns x=exp(-i*g)*polar(u), g=arg(det(polar(u)))/4 in radians.
// x is dimensionless. InvalidInputError names u for nonfinite entries or defect
// exceeding 2^-10; NoValueError reports polar iteration failure.
func SpecialUnitary[T Float](u Mat4[T]) (Mat4[T], T, error) {
	if err := checkUnitary("u", 4, gateEntries4(u)); err != nil {
		return Mat4[T]{}, 0, err
	}
	x, err := polish[T, [4]Complex[T]](u)
	if err != nil {
		return Mat4[T]{}, 0, err
	}
	g := det4(x).Arg() * T(.25)
	w := ComplexCis(-g)
	for i := range x {
		for j := range x[i] {
			x[i][j] = w.Mul(x[i][j])
		}
	}
	return x, g, nil
}

// MagicBasis returns Q†uQ=(P†(uP))/2, dimensionless, for the magic basis Q=P/sqrt(2).
// InvalidInputError names u for nonfinite entries; unitarity is not required.
func MagicBasis[T Float](u Mat4[T]) (Mat4[T], error) {
	if err := checkEntries("u", gateEntries4(u)); err != nil {
		return Mat4[T]{}, err
	}
	return toMagic(u), nil
}

// FromMagicBasis returns QyQ†=(P(yP†))/2, dimensionless.
// InvalidInputError names y for nonfinite entries; unitarity is not required.
func FromMagicBasis[T Float](y Mat4[T]) (Mat4[T], error) {
	if err := checkEntries("y", gateEntries4(y)); err != nil {
		return Mat4[T]{}, err
	}
	return fromMagic(y), nil
}
