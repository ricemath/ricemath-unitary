package unitary

// SymmetricUnitaryEigen returns m=O diag(exp(i*Phases)) O^T, phases ascending
// in [-pi,pi] radians and det(O)=1, for the polished lower triangle.
// InvalidInputError names m for nonfinite, nonunitary or nonsymmetric inputs;
// NoValueError reports polar or joint Jacobi convergence failure.
func SymmetricUnitaryEigen[T Float](m Mat4[T]) (SymmetricEigen[T], error) {
	if err := checkUnitary("m", 4, gateEntries4(m)); err != nil {
		return SymmetricEigen[T]{}, err
	}
	if err := checkSymmetric("m", m); err != nil {
		return SymmetricEigen[T]{}, err
	}
	for i := 0; i < 4; i++ {
		for j := 0; j < i; j++ {
			m[j][i] = m[i][j]
		}
	}
	p, err := polish[T, [4]Complex[T]](m)
	if err != nil {
		return SymmetricEigen[T]{}, err
	}
	return jointEigen(p)
}

func jointRotate[T Float](m *RealMat4[T], p, q int, c, s T, rows bool) {
	for k := 0; k < 4; k++ {
		u, v := m[k][p], m[k][q]
		m[k][p] = T(c*u) - T(s*v)
		m[k][q] = T(s*u) + T(c*v)
	}
	if rows {
		for k := 0; k < 4; k++ {
			u, v := m[p][k], m[q][k]
			m[p][k] = T(c*u) - T(s*v)
			m[q][k] = T(s*u) + T(c*v)
		}
	}
}

func jointSum[T Float](a, b RealMat4[T], diagonal bool) T {
	var s T
	for i := 0; i < 4; i++ {
		for j := 0; j < 4; j++ {
			if diagonal || i != j {
				x, y := a[i][j], b[i][j]
				s += T(x*x) + T(y*y)
			}
		}
	}
	return s
}

func jointSweep[T Float](a, b, o *RealMat4[T]) {
	for p := 0; p < 3; p++ {
		for q := p + 1; q < 4; q++ {
			apq, bpq := a[p][q], b[p][q]
			if apq == 0 && bpq == 0 {
				continue
			}
			x1, y1 := a[p][p]-a[q][q], T(2)*apq
			x2, y2 := b[p][p]-b[q][q], T(2)*bpq
			gxx, gxy, gyy := T(x1*x1)+T(x2*x2), T(x1*y1)+T(x2*y2), T(y1*y1)+T(y2*y2)
			t := atan2(-(T(2)*gxy), gxx-gyy) * T(.25)
			c, s := cos(t), sin(t)
			jointRotate(a, p, q, c, s, true)
			jointRotate(b, p, q, c, s, true)
			jointRotate(o, p, q, c, s, false)
		}
	}
}

func jointEigen[T Float](m Mat4[T]) (SymmetricEigen[T], error) {
	var a, b RealMat4[T]
	var e SymmetricEigen[T]
	for i := 0; i < 4; i++ {
		e.O[i][i] = 1
		for j := 0; j <= i; j++ {
			z := m[i][j]
			a[i][j] = z.Re
			a[j][i] = z.Re
			b[i][j] = z.Im
			b[j][i] = z.Im
		}
	}
	tol := T(T(64)*T(epsilon[T]()*epsilon[T]())) * jointSum(a, b, true)
	for sweeps := 0; jointSum(a, b, false) > tol; sweeps++ {
		if sweeps == 32 {
			return e, noValue("the Jacobi sweeps did not converge")
		}
		jointSweep(&a, &b, &e.O)
	}
	for k := 0; k < 4; k++ {
		e.Phases[k] = NewComplex(a[k][k], b[k][k]).Arg()
	}
	for i := 1; i < 4; i++ {
		for j := i; j > 0 && e.Phases[j-1] > e.Phases[j]; j-- {
			e.Phases[j-1], e.Phases[j] = e.Phases[j], e.Phases[j-1]
			for row := range e.O {
				e.O[row][j-1], e.O[row][j] = e.O[row][j], e.O[row][j-1]
			}
		}
	}
	if rdet4(e.O) < 0 {
		for row := range e.O {
			e.O[row][0] = -e.O[row][0]
		}
	}
	return e, nil
}
