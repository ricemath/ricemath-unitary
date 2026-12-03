package unitary_test

import (
	"errors"
	"fmt"
	"math"

	unitary "github.com/ricemath/ricemath-unitary-rust/go"
)

func ExampleWeylChamber() {
	// docs:start
	reduction, err := unitary.WeylChamber([4]float64{0, 0, 0, 0})
	if err != nil {
		panic(err)
	}
	fmt.Printf("weyl: %.10g %.10g %.10g\n", reduction.C[0], reduction.C[1], reduction.C[2])
	// docs:end

	// Output:
	// weyl: 0 0 0
}

func ExampleZxzAngles() {
	u := unitary.Mat2[float64]{
		{{Re: 1.0, Im: 0.0}, {Re: 0.0, Im: 0.0}},
		{{Re: 0.0, Im: 0.0}, {Re: 1.0, Im: 0.0}},
	}
	angles, err := unitary.ZxzAngles(u)
	if err != nil {
		panic(err)
	}
	fmt.Printf("zxz: %.10g %.10g %.10g %.10g\n", angles.Theta, angles.Phi, angles.Lambda, angles.Phase)
	// Output:
	// zxz: 0 0 0 0
}

func ExampleRx() {
	u, err := unitary.Rx(float64(0))
	if err != nil {
		panic(err)
	}
	fmt.Printf("rx: %.10g %.10g\n", u[0][0].Re, u[0][1].Im+0)
	// Output:
	// rx: 1 0
}

func ExampleUnitarityDefect() {
	u := []unitary.Complex[float64]{{Re: 0.9641003012657166, Im: 0.26553842425346375}}
	defect, err := unitary.UnitarityDefect(1, u)
	if err != nil {
		panic(err)
	}
	fmt.Printf("defect: %.10g\n", defect)
	// Output:
	// defect: 4.565565792e-08
}

func Example_errors() {
	// docs:start
	_, err := unitary.Rx(math.NaN())
	fmt.Printf("invalid input: %t\n", errors.Is(err, unitary.ErrInvalidInput))
	var detail *unitary.InvalidInputError
	if errors.As(err, &detail) {
		fmt.Printf("argument: %s; reason: %s\n", detail.Name, detail.Reason)
		fmt.Printf("error: %s\n", detail)
	}
	// docs:end

	// Output:
	// invalid input: true
	// argument: theta; reason: must be finite
	// error: invalid input theta: must be finite
}
