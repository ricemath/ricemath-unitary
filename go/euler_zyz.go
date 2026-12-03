package unitary

import "math"

func wrapOuter[T Float](angle T, phase *T) T {
	if angle > T(math.Pi) {
		angle -= T(2 * math.Pi)
		*phase += T(math.Pi)
	}
	if angle <= -T(math.Pi) {
		angle += T(2 * math.Pi)
		*phase += T(math.Pi)
	}
	return angle
}

// ZyzAngles extracts u = exp(i*Phase) Rz(Phi) Ry(Theta) Rz(Lambda), in radians.
// Theta is in [0,pi], others in (-pi,pi]. Zero u10 gives Phi=Lambda;
// zero u11 gives Lambda=-Phi. No polishing is performed.
// InvalidInputError names "u" for nonfinite entries or any real or imaginary
// component of u†u-I exceeding 2^-10 in magnitude, checked in that order.
func ZyzAngles[T Float](u Mat2[T]) (EulerAngles[T], error) {
	if err := checkEulerUnitary(u); err != nil {
		return EulerAngles[T]{}, err
	}
	return extractEuler(u, false), nil
}

// U3Angles extracts u = exp(i*Phase) U3(Theta,Phi,Lambda), in radians.
// U3 = exp(i*(Phi+Lambda)/2) Rz(Phi) Ry(Theta) Rz(Lambda).
// Ranges and pole conventions follow ZyzAngles; the input is not polished.
// InvalidInputError names "u" for nonfinite entries or a unitarity violation.
func U3Angles[T Float](u Mat2[T]) (EulerAngles[T], error) {
	e, err := ZyzAngles(u)
	if err != nil {
		return EulerAngles[T]{}, err
	}
	e.Phase -= T((e.Phi + e.Lambda) * T(.5))
	if e.Phase > T(math.Pi) {
		e.Phase -= T(2 * math.Pi)
	}
	if e.Phase <= -T(math.Pi) {
		e.Phase += T(2 * math.Pi)
	}
	return e, nil
}

// ZsxAngles extracts [a2,a1,a0,phase] for u = exp(i*phase) Rz(a2) SX Rz(a1) SX Rz(a0).
// Angles are radians in (-pi,pi]; SX = exp(i*pi/4) Rx(pi/2).
// The input is not polished; free angles follow U3Angles at the poles.
// InvalidInputError names "u" for nonfinite entries or a unitarity violation.
func ZsxAngles[T Float](u Mat2[T]) ([4]T, error) { return sxAngles(u, false) }

// PsxAngles extracts [a2,a1,a0,phase] for u = exp(i*phase) P(a2) SX P(a1) SX P(a0).
// P(a)=diag(1,exp(i*a)); SX = exp(i*pi/4) Rx(pi/2).
// Angles are radians in (-pi,pi]; pole conventions follow U3Angles, without polishing.
// InvalidInputError names "u" for nonfinite entries or a unitarity violation.
func PsxAngles[T Float](u Mat2[T]) ([4]T, error) { return sxAngles(u, true) }

func sxAngles[T Float](u Mat2[T], phaseGates bool) ([4]T, error) {
	e, err := U3Angles(u)
	if err != nil {
		return [4]T{}, err
	}
	var phase T
	if phaseGates {
		phase = e.Phase - T((e.Theta+T(math.Pi))*T(.5))
	} else {
		phase = e.Phase + T((e.Phi+e.Lambda)*T(.5)) + T(math.Pi/2)
	}
	wrapPhase := T(0)
	a2 := wrapOuter(e.Phi+T(math.Pi), &wrapPhase)
	a1 := sxShift(e.Theta, &wrapPhase)
	if !phaseGates {
		phase += wrapPhase
	}
	for phase > T(math.Pi) {
		phase -= T(2 * math.Pi)
	}
	for phase <= -T(math.Pi) {
		phase += T(2 * math.Pi)
	}
	return [4]T{a2, a1, e.Lambda, phase}, nil
}

func sxShift[T Float](angle T, phase *T) T {
	if angle > 0 {
		*phase += T(math.Pi)
		return fmax(angle-T(math.Pi), -T(math.Pi)+T(epsilon[T]()*T(math.Pi)))
	}
	return angle + T(math.Pi)
}
