package helmholtz_test

import (
	"errors"
	"fmt"

	helmholtz "github.com/ricemath/ricemath-helmholtz-rust/go"
)

// Examples use inputs copied programmatically from the generated reference tables.
// The coefficients are made up and describe no real fluid.
func ExampleAncillaryPressure() {
	// docs:start
	terms := []helmholtz.AncillaryTerm[float64]{{N: -6.0, T: 1.0}, {N: 1.5, T: 1.5}, {N: -1.2000000476837158, T: 2.5}, {N: -3.0, T: 5.0}}
	p, err := helmholtz.AncillaryPressure(terms, 400.0, 4000000.0, 40.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("pressure = %.10g Pa\n", p)
	// docs:end

	// Output:
	// pressure = 1.033121248e-23 Pa
}

func ExampleAlpha0() {
	ideal := helmholtz.Ideal[float64]{A1: -3.0, A2: 4.5, C: 2.5, Planck: []helmholtz.PlanckEinstein[float64]{{V: 1.2000000476837158, Theta: 1.7999999523162842}, {V: 0.6000000238418579, Theta: 4.699999809265137}}}
	d, err := helmholtz.Alpha0(&ideal, 9.999999974752427e-07, 0.05000000074505806)
	if err != nil {
		panic(err)
	}
	fmt.Printf("alpha0 = %.10g\n", d.A)
	// Output:
	// alpha0 = -27.96099301
}

func ExampleDensityPt() {
	fluid := exampleFluid()
	rho, err := helmholtz.DensityPt(&fluid, 156325.375, 283.1173095703125, helmholtz.PhaseLiquid)
	if err != nil {
		panic(err)
	}
	fmt.Printf("density = %.10g mol/m^3\n", rho)
	// Output:
	// density = 9075.341587 mol/m^3
}

// State responses have their own generated table: tests/data/state_derived.tsv.
func ExampleNewStateDerived() {
	fluid := exampleFluid()
	s, err := helmholtz.NewStateDerived(&fluid, 202.226654052734375, 0.51786041259765625)
	if err != nil {
		panic(err)
	}
	fmt.Printf("isothermal compressibility = %.10g 1/Pa\n", s.KappaT)
	// Output:
	// isothermal compressibility = 0.001149511248 1/Pa
}

func Example_errors() {
	// docs:start
	ideal := helmholtz.Ideal[float64]{A1: -3.0, A2: 4.5, C: 2.5, Planck: []helmholtz.PlanckEinstein[float64]{{V: 1.2000000476837158, Theta: 1.7999999523162842}, {V: 0.6000000238418579, Theta: 4.699999809265137}}}
	_, err := helmholtz.Alpha0(&ideal, 0.0, 1.0)
	fmt.Printf("invalid input: %t\n", errors.Is(err, helmholtz.ErrInvalidInput))
	var input *helmholtz.InvalidInputError
	if errors.As(err, &input) {
		fmt.Printf("field = %s; reason = %s\n", input.Name, input.Reason)
	}
	// docs:end

	// Output:
	// invalid input: true
	// field = delta; reason = must be finite and greater than 0
}

func exampleFluid() helmholtz.Fluid[float64] {
	return helmholtz.Fluid[float64]{
		TRed:      400.0,
		RhoRed:    5000.0,
		R:         8.314462661743164,
		MolarMass: 0.05000000074505806,
		TCrit:     404.45330810546875,
		PCrit:     5036424.5,
		RhoCrit:   5178.60400390625,
		RhoMax:    30000.0,
		Ideal:     helmholtz.Ideal[float64]{A1: -3.0, A2: 4.5, C: 2.5, Planck: []helmholtz.PlanckEinstein[float64]{{V: 1.2000000476837158, Theta: 1.7999999523162842}, {V: 0.6000000238418579, Theta: 4.699999809265137}}},
		Residual:  helmholtz.Residual[float64]{Power: []helmholtz.PowerTerm[float64]{{N: 0.3499999940395355, D: 1, T: 0.25, L: 0, Gamma: 0.0}, {N: -1.7300000190734863, D: 1, T: 1.5, L: 0, Gamma: 0.0}, {N: 0.47999998927116394, D: 2, T: 1.0, L: 0, Gamma: 0.0}, {N: -0.09929999709129333, D: 3, T: 0.0, L: 0, Gamma: 0.0}, {N: 0.0010000000474974513, D: 8, T: 0.0, L: 0, Gamma: 0.0}, {N: -0.03999999910593033, D: 2, T: 2.0, L: 1, Gamma: 1.0}, {N: 0.014999999664723873, D: 3, T: 3.0, L: 2, Gamma: 1.0}, {N: -0.0020000000949949026, D: 1, T: 4.0, L: 3, Gamma: 1.2999999523162842}}},
	}
}
