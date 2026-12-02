package unitary

import (
	"errors"
	"fmt"
	"math"
	"strconv"
	"strings"

	"github.com/ricemath/ricemath-unitary-rust/go/internal/fixture"
)

// Numeric fields accept nan, inf and -inf; dash lists are empty; args round to T.
func must[V any](v V, err error) V {
	if err != nil {
		panic(err)
	}
	return v
}

func mapValues[A, B any](a []A, f func(A) B) []B {
	return generate(len(a), func(i int) B { return f(a[i]) })
}
func num(s string) float64    { return must(strconv.ParseFloat(s, 64)) }
func nums(s string) []float64 { return must(fixture.Floats(s, ";")) }
func ints(s string) []int {
	if s == "-" {
		return nil
	}
	return mapValues(strings.Split(s, ";"), func(v string) int {
		n := must(strconv.Atoi(v))
		if n < 0 {
			panic("negative integer")
		}
		return n
	})
}
func args[T Float](s string) []T { return mapValues(nums(s), func(v float64) T { return T(v) }) }

// within is false for NaN. eps is T's machine epsilon as float64.
func within(err, bound float64) bool { return err <= bound }
func eps[T Float]() float64          { return float64(epsilon[T]()) }

// cm drops an odd trailing value; flat emits row-major re,im pairs.
func generate[V any](n int, f func(int) V) []V {
	a := make([]V, n)
	for i := range a {
		a[i] = f(i)
	}
	return a
}

func cm[T Float](a []T) []Complex[T] {
	return generate(len(a)/2, func(i int) Complex[T] { return NewComplex(a[2*i], a[2*i+1]) })
}

func flat[T Float](z []Complex[T]) []T {
	return generate(2*len(z), func(i int) T { return [2]T{z[i/2].Re, z[i/2].Im}[i%2] })
}

// split clamps n to len(a); zeros returns n complex zeros.
func split[T any](a []T, n int) ([]T, []T) { n = min(n, len(a)); return a[:n], a[n:] }
func zeros[T Float](n int) []Complex[T]    { return make([]Complex[T], n) }
func m2[T Float](a []T) Mat2[T]            { z := cm(a); return Mat2[T]{{z[0], z[1]}, {z[2], z[3]}} }

func m4[T Float](a []T) Mat4[T] {
	var z [16]Complex[T]
	copy(z[:], cm(a))
	return Mat4[T]{[4]Complex[T](z[0:4]), [4]Complex[T](z[4:8]), [4]Complex[T](z[8:12]), [4]Complex[T](z[12:16])}
}
func flat2[T Float](m Mat2[T]) []T { return flat(append(m[0][:], m[1][:]...)) }
func flat4[T Float](m Mat4[T]) []T {
	return flat(append(append(append(m[0][:], m[1][:]...), m[2][:]...), m[3][:]...))
}

// matrixProduct shares the row-major multiply loop for both fixed matrix sizes.
func matrixProduct[T Float](a, b []Complex[T], d int) []T {
	m := zeros[T](d * d)
	for n := 0; n < d*d*d; n++ {
		i, j, k := n/(d*d), n/d%d, n%d
		m[i*d+j] = m[i*d+j].Add(a[i*d+k].Mul(b[k*d+j]))
	}
	return flat(m)
}
func mul2[T Float](a, b Mat2[T]) Mat2[T] { return m2(matrixProduct(cm(flat2(a)), cm(flat2(b)), 2)) }
func mul4[T Float](a, b Mat4[T]) Mat4[T] { return m4(matrixProduct(cm(flat4(a)), cm(flat4(b)), 4)) }
func adjoint4[T Float](a Mat4[T]) Mat4[T] {
	return m4(flat(generate(16, func(n int) Complex[T] { return a[n%4][n/4].Conj() })))
}

func maxDiff4[T Float](a, b Mat4[T]) float64 {
	d := generate(16, func(n int) Complex[T] { return a[n/4][n%4].Sub(b[n/4][n%4]) })
	return maxDiff(flat(d), make([]T, 32))
}

func defect4[T Float](u Mat4[T]) float64 {
	var id Mat4[T]
	for k := range id {
		id[k][k] = ComplexOne[T]()
	}
	return maxDiff4(mul4(adjoint4(u), u), id)
}

// close: |a-b| <= k*eps*max(1,|b|), evaluated in float64.
func closeValue[T Float](a, b T, k float64) bool {
	return within(math.Abs(float64(a)-float64(b)), k*eps[T]()*math.Max(1, math.Abs(float64(b))))
}

func maxDiff[T Float](a, b []T) float64 {
	if len(a) != len(b) {
		return math.Inf(1)
	}
	var e float64
	for i, v := range a {
		e = fmax(math.Abs(float64(v)-float64(b[i])), e)
	}
	return e
}

type (
	replayReport struct {
		rows, errorRows, xRows int
		worst                  float64
	}
	replaySink interface {
		Helper()
		Errorf(string, ...any)
	}
)

func errorMatches(err error, want string) bool {
	if name, ok := strings.CutPrefix(want, "InvalidInput:"); ok {
		var e *InvalidInputError
		return errors.As(err, &e) && e.Name == name
	}
	return errors.Is(err, ErrNoValue)
}

// replay accepts any argument shape through f(variant, ints, args). It collects all failures
// in one Errorf starting with "failed rows", rejects missing functions and returns counts.
func replay[T Float](t replaySink, function string, f func(string, []int, []T) ([]T, error)) replayReport {
	t.Helper()
	file := "values.tsv"
	if is32[T]() {
		file = "values_f32.tsv"
	}
	table := must(fixture.Read("../tests/fixtures/" + file))
	var report replayReport
	var failures []string
	for _, row := range table.Rows {
		field := func(name string) string { return row[table.Col(name)] }
		if field("function") != function {
			continue
		}
		report.rows++
		at := fmt.Sprintf("%s %s variant=%s case=%s ints=%s", file, function, field("variant"), field("case"), field("ints"))
		got, err := f(field("variant"), ints(field("ints")), args[T](field("args")))
		if field("error") != "-" {
			report.errorRows++
			failures = checkReplay(failures, errorMatches(err, field("error")), "%s: expected %s, got %v", at, field("error"), err)
			continue
		}
		if err != nil {
			failures = append(failures, fmt.Sprintf("%s: expected a value, got %v", at, err))
			continue
		}
		failures = append(failures, replayValues(&report, at, got, field("o"), field("scale"), field("k"), field("x"))...)
	}
	if report.rows == 0 {
		failures = append(failures, file+": no rows of "+function)
	}
	finish(t, file, failures)
	return report
}

func finish(t replaySink, file string, failures []string) {
	t.Helper()
	if len(failures) > 0 {
		t.Errorf("failed rows: %s: %d\n%s", file, len(failures), strings.Join(failures, "\n"))
	}
}

func replayValues[T Float](report *replayReport, at string, got []T, oField, scaleField, kField, xField string) []string {
	var failures []string
	y := mapValues(got, func(v T) float64 { return float64(v) })
	o := nums(oField)
	unit := eps[T]() * num(scaleField)
	bound := num(kField) * unit
	e := maxDiff(y, o)
	report.worst = math.Max(report.worst, e/unit)
	failures = checkReplay(failures, within(e, bound), "%s: route O: error %e, bound %e (%d values, oracle %d)", at, e, bound, len(y), len(o))
	if xField != "-" {
		report.xRows++
		x := nums(xField)
		failures = checkReplay(failures, within(maxDiff(y, x), bound+maxDiff(x, o)), "%s: route X: error %e", at, maxDiff(y, x))
	}
	return failures
}

func checkReplay(f []string, ok bool, format string, a ...any) []string {
	if !ok {
		return append(f, fmt.Sprintf(format, a...))
	}
	return f
}
