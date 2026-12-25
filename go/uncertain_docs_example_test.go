package helmholtz_test

import (
	"fmt"

	helmholtz "ricemath.com/helmholtz"
)

// The same inputs as ExampleAncillaryPressure, with a measured t; docs/go.md shows this block.
func ExampleAncillaryPressureU() {
	// uncertain-docs:start
	terms := []helmholtz.AncillaryTerm[float64]{{N: -6.0, T: 1.0}, {N: 1.5, T: 1.5}, {N: -1.2000000476837158, T: 2.5}, {N: -3.0, T: 5.0}}
	plain, err := helmholtz.AncillaryPressure(terms, 400.0, 4000000.0, 40.0)
	if err != nil {
		panic(err)
	}
	u, err := helmholtz.AncillaryPressureU(terms, 400.0, 4000000.0, helmholtz.Measured{Value: 40.0, StdDev: 0.5})
	if err != nil {
		panic(err)
	}
	fmt.Printf("plain = %.10g Pa\n", plain)
	fmt.Printf("same value: %v; std_dev > 0: %v\n", u.Value == plain, u.StdDev > 0)
	// uncertain-docs:end

	// Output:
	// plain = 1.033121248e-23 Pa
	// same value: true; std_dev > 0: true
}

// The water example of docs/go.md.
func ExampleWaterViscosityU() {
	mu, err := helmholtz.WaterViscosity(400.0, 900.0)
	if err != nil {
		panic(err)
	}
	um, err := helmholtz.WaterViscosityU(helmholtz.Measured{Value: 400.0, StdDev: 0.5}, helmholtz.Measured{Value: 900.0, StdDev: 2.0})
	if err != nil {
		panic(err)
	}
	fmt.Printf("same value: %v; std_dev > 0: %v\n", um.Value == mu, um.StdDev > 0)
	// Output: same value: true; std_dev > 0: true
}
