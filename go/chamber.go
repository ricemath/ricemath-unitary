package unitary

import "math"

// WeylChamber reduces eigenvalue phases of U_B^T U_B to pi/4 >= C[0] >= C[1] >= |C[2]|.
// Phases, Theta = phases/2 (adjusted by pi), Raw and C are in radians.
// InvalidInputError names phases for nonfinite inputs or an adjusted half sum > 2^-10.
// The C[0] face snap permits overshoot of at most 4096 machine epsilons.
func WeylChamber[T Float](phases [4]T) (ChamberReduction[T], error) {
	var r ChamberReduction[T]
	for _, p := range phases {
		if err := checkFinite("phases", p); err != nil {
			return r, err
		}
	}
	theta, err := chamberAdjust(phases)
	if err != nil {
		return r, err
	}
	r.Theta = theta
	r.Raw = [3]T{T((theta[0] + theta[1]) * T(0.5)), T((theta[1] + theta[3]) * T(0.5)), T((theta[0] + theta[3]) * T(0.5))}
	r.C = r.Raw
	for axis := range r.C {
		chamberShift(&r, axis)
	}
	for _, pair := range [][2]int{{0, 1}, {1, 2}, {0, 1}} {
		i, j := pair[0], pair[1]
		if abs(r.C[i]) < abs(r.C[j]) {
			r.C[i], r.C[j] = r.C[j], r.C[i]
			chamberPush(&r, NewChamberMoveSwap(i, j))
		}
	}
	if r.C[0] < 0 {
		chamberFlip(&r, 0, 2)
	}
	if r.C[1] < 0 {
		chamberFlip(&r, 1, 2)
	}
	if r.C[0] >= T(math.Pi/4)-T(4096)*epsilon[T]() && r.C[2] < 0 {
		r.C[0] -= T(math.Pi / 2)
		chamberPush(&r, NewChamberMoveShift(0, 1))
		chamberFlip(&r, 0, 2)
	}
	return r, nil
}

func chamberAdjust[T Float](p [4]T) ([4]T, error) {
	for i := range p {
		p[i] = T(p[i] * T(0.5))
	}
	for _, largest := range []bool{true, false} {
		for {
			s := ((T(0) + p[0]) + p[1]) + p[2] + p[3]
			if (largest && s <= T(math.Pi/2)) || (!largest && s >= -T(math.Pi/2)) {
				break
			}
			k := 0
			for i := 1; i < 4; i++ {
				if (largest && p[i] > p[k]) || (!largest && p[i] < p[k]) {
					k = i
				}
			}
			if largest {
				p[k] -= T(math.Pi)
			} else {
				p[k] += T(math.Pi)
			}
		}
	}
	s := ((T(0) + p[0]) + p[1]) + p[2] + p[3]
	if abs(s) > unitaryTolerance[T]() {
		return p, invalid("phases", "must be the phases of a matrix of determinant 1")
	}
	return p, nil
}

func chamberPush[T Float](r *ChamberReduction[T], m ChamberMove) {
	if r.Count < MaxMoves {
		r.Moves[r.Count] = m
		r.Count++
	}
}

func chamberFlip[T Float](r *ChamberReduction[T], i, j int) {
	r.C[i], r.C[j] = -r.C[i], -r.C[j]
	chamberPush(r, NewChamberMoveFlip(i, j))
}

func chamberShift[T Float](r *ChamberReduction[T], axis int) {
	x, k := r.C[axis], int32(0)
	for x > T(math.Pi/4) {
		x -= T(math.Pi / 2)
		k++
	}
	for x <= -T(math.Pi/4) {
		x += T(math.Pi / 2)
		k--
	}
	r.C[axis] = x
	if k != 0 {
		chamberPush(r, NewChamberMoveShift(axis, k))
	}
}
