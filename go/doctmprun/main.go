package main

import (
	"fmt"

	unitary "ricemath.com/unitary"
)

func main() {
	reduction, err := unitary.WeylChamber([4]float64{0, 0, 0, 0})
	if err != nil {
		panic(err)
	}
	fmt.Printf("weyl: %.10g %.10g %.10g\n", reduction.C[0], reduction.C[1], reduction.C[2])
}
