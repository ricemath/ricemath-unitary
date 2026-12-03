package unitary

import "math"

type (
	complexRow[T Float] interface {
		~[2]Complex[T] | ~[4]Complex[T]
	}
	squareMatrix[T Float, R complexRow[T]] interface{ ~[2]R | ~[4]R }
)

// Out-of-range access follows the Rust internal helpers: zero reads, ignored writes.
func at[T Float, R complexRow[T], M squareMatrix[T, R]](m M, i, j int) Complex[T] {
	if i < 0 || i >= len(m) || j < 0 || j >= len(m[0]) {
		return ComplexZero[T]()
	}
	return m[i][j]
}

func put[T Float, R complexRow[T], M squareMatrix[T, R]](m *M, i, j int, v Complex[T]) {
	if i >= 0 && i < len(*m) && j >= 0 && j < len((*m)[0]) {
		(*m)[i][j] = v
	}
}

func rat[T Float](m RealMat4[T], i, j int) T {
	if i < 0 || i >= 4 || j < 0 || j >= 4 {
		return 0
	}
	return m[i][j]
}

func rput[T Float](m *RealMat4[T], i, j int, v T) {
	if i >= 0 && i < 4 && j >= 0 && j < 4 {
		m[i][j] = v
	}
}

func sat[T Float](u []Complex[T], i int) Complex[T] {
	if i < 0 || i >= len(u) {
		return ComplexZero[T]()
	}
	return u[i]
}

// Products accumulate k in ascending order, preserving the Rust rounding points.
func mul[T Float, R complexRow[T], M squareMatrix[T, R]](a, b M) M {
	var out M
	for i := 0; i < len(out); i++ {
		for j := 0; j < len(out[i]); j++ {
			s := ComplexZero[T]()
			for k := 0; k < len(a); k++ {
				s = s.Add(a[i][k].Mul(b[k][j]))
			}
			out[i][j] = s
		}
	}
	return out
}

func adjoint[T Float, R complexRow[T], M squareMatrix[T, R]](a M) M {
	var out M
	for i := 0; i < len(out); i++ {
		for j := 0; j < len(out[i]); j++ {
			out[i][j] = a[j][i].Conj()
		}
	}
	return out
}

func gramMinusIdentity[T Float, R complexRow[T], M squareMatrix[T, R]](u M) M {
	var g M
	for i := 0; i < len(g); i++ {
		for j := 0; j < len(g[i]); j++ {
			s := ComplexZero[T]()
			for k := 0; k < len(u); k++ {
				s = s.Add(u[k][i].Conj().Mul(u[k][j]))
			}
			if i == j {
				s = s.Sub(ComplexOne[T]())
			}
			g[i][j] = s
		}
	}
	return g
}

func maxPart[T Float, R complexRow[T], M squareMatrix[T, R]](m M) T {
	var e T
	for i := 0; i < len(m); i++ {
		for j := 0; j < len(m[i]); j++ {
			z := m[i][j]
			if !z.IsFinite() {
				return T(math.Inf(1))
			}
			e = fmax(fmax(e, abs(z.Re)), abs(z.Im))
		}
	}
	return e
}

func matrixDefect[T Float, R complexRow[T], M squareMatrix[T, R]](u M) T {
	return maxPart[T, R](gramMinusIdentity[T, R](u))
}

func minor[T Float](m Mat4[T], r, j, k int) Complex[T] {
	return m[r][j].Mul(m[r+1][k]).Sub(m[r][k].Mul(m[r+1][j]))
}

func det4[T Float](m Mat4[T]) Complex[T] {
	top := func(j, k int) Complex[T] { return minor(m, 0, j, k) }
	low := func(j, k int) Complex[T] { return minor(m, 2, j, k) }
	return top(0, 1).Mul(low(2, 3)).Sub(top(0, 2).Mul(low(1, 3))).Add(top(0, 3).Mul(low(1, 2))).Add(top(1, 2).Mul(low(0, 3))).Sub(top(1, 3).Mul(low(0, 2))).Add(top(2, 3).Mul(low(0, 1)))
}

func rdet4[T Float](m RealMat4[T]) T {
	var c Mat4[T]
	for i := range c {
		for j := range c[i] {
			c[i][j] = ComplexReal(m[i][j])
		}
	}
	return det4(c).Re
}

const maxPolish = 8

// Newton-Schulz polar iteration: x <- x - x*(x†x-I)/2, at most eight steps.
func polish[T Float, R complexRow[T], M squareMatrix[T, R]](x M) (M, error) {
	stop := T(16) * epsilon[T]()
	e := matrixDefect[T, R](x)
	steps := 0
	for isNaN(e) || e > stop {
		if steps == maxPolish {
			var zero M
			return zero, noValue("the unitary polish did not converge")
		}
		xg := mul[T, R](x, gramMinusIdentity[T, R](x))
		for i := 0; i < len(x); i++ {
			for j := 0; j < len(x[i]); j++ {
				x[i][j] = x[i][j].Sub(xg[i][j].Scale(T(.5)))
			}
		}
		e = matrixDefect[T, R](x)
		steps++
	}
	return x, nil
}

func magicP[T Float]() Mat4[T] {
	o, one, i := ComplexZero[T](), ComplexOne[T](), NewComplex(T(0), T(1))
	return Mat4[T]{{one, o, o, i}, {o, i, one, o}, {o, i, one.Neg(), o}, {one, o, o, i.Neg()}}
}

func toMagic[T Float](u Mat4[T]) Mat4[T] {
	p := magicP[T]()
	y := mul[T, [4]Complex[T]](adjoint[T, [4]Complex[T]](p), mul[T, [4]Complex[T]](u, p))
	for i := range y {
		for j := range y[i] {
			y[i][j] = y[i][j].Scale(T(.5))
		}
	}
	return y
}

func fromMagic[T Float](y Mat4[T]) Mat4[T] {
	p := magicP[T]()
	u := mul[T, [4]Complex[T]](p, mul[T, [4]Complex[T]](y, adjoint[T, [4]Complex[T]](p)))
	for i := range u {
		for j := range u[i] {
			u[i][j] = u[i][j].Scale(T(.5))
		}
	}
	return u
}
