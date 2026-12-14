package helmholtz_test

import (
	"fmt"

	helmholtz "github.com/ricemath/ricemath-helmholtz-rust/go"
)

// These examples are the page examples of go/README.md. The made-up fluid is exampleFluid.

func ExampleIdeal_Check_page() {
	// docs:start
	fluid := exampleFluid()
	fmt.Println(fluid.Ideal.Check())
	// docs:end

	// Output:
	// <nil>
}

func ExampleResidual_Check_page() {
	// docs:start
	fluid := exampleFluid()
	fmt.Println(fluid.Residual.Check())
	// docs:end

	// Output:
	// <nil>
}

func ExampleFluid_Check_page() {
	// docs:start
	fluid := exampleFluid()
	fmt.Println(fluid.Check())
	// docs:end

	// Output:
	// <nil>
}

func ExampleDerivsZero_page() {
	// docs:start
	z := helmholtz.DerivsZero[float64]()
	fmt.Println(z.ToArray())
	// docs:end

	// Output:
	// [0 0 0 0 0 0]
}

func ExampleDerivs_Plus_page() {
	// docs:start
	a := helmholtz.Derivs[float64]{A: 1, AD: 2}
	b := helmholtz.Derivs[float64]{A: 0.5, AT: 3}
	fmt.Println(a.Plus(b).ToArray())
	// docs:end

	// Output:
	// [1.5 2 3 0 0 0]
}

func ExampleDerivs_ToArray_page() {
	// docs:start
	d := helmholtz.Derivs[float64]{A: 1, AD: 2, AT: 3, ADd: 4, ADt: 5, ATt: 6}
	fmt.Println(d.ToArray())
	// docs:end

	// Output:
	// [1 2 3 4 5 6]
}

func ExampleAlpha0_page() {
	// docs:start
	fluid := exampleFluid()
	v, err := helmholtz.Alpha0(&fluid.Ideal, 0.5, 0.8)
	if err != nil {
		panic(err)
	}
	fmt.Printf("alpha0 = %.10g\n", v.A)
	// docs:end

	// Output:
	// alpha0 = -0.9896246281
}

func ExampleAlphar_page() {
	// docs:start
	fluid := exampleFluid()
	v, err := helmholtz.Alphar(&fluid.Residual, 0.5, 0.8)
	if err != nil {
		panic(err)
	}
	fmt.Printf("alphar = %.10g\n", v.A)
	// docs:end

	// Output:
	// alphar = -0.3733297538
}

func ExamplePowerTerms_page() {
	// docs:start
	fluid := exampleFluid()
	v, err := helmholtz.PowerTerms(fluid.Residual.Power, 0.5, 0.8)
	if err != nil {
		panic(err)
	}
	fmt.Printf("power sum = %.10g\n", v.A)
	// docs:end

	// Output:
	// power sum = -0.3733297538
}

func ExampleGaussTerms_page() {
	// docs:start
	terms := []helmholtz.GaussTerm[float64]{{N: 0.3, D: 3, T: 0, Eta: 0.5, Beta: 0, Gamma: 1, Epsilon: 2}}
	v, err := helmholtz.GaussTerms(terms, 0.5, 0.8)
	if err != nil {
		panic(err)
	}
	fmt.Printf("gauss sum = %.10g\n", v.A)
	// docs:end

	// Output:
	// gauss sum = 0.01217446753
}

func ExampleNonanalyticTerms_page() {
	// docs:start
	terms := []helmholtz.NonAnalyticTerm[float64]{{N: -0.01, A: 3.5, B: 0.9, Beta: 0.3, BigA: 0.3, BigB: 0.2, BigC: 30, BigD: 1}}
	v, err := helmholtz.NonanalyticTerms(terms, 0.5, 0.8)
	if err != nil {
		panic(err)
	}
	fmt.Printf("nonanalytic sum = %.10g\n", v.A)
	// docs:end

	// Output:
	// nonanalytic sum = -1.932400663e-07
}

func ExampleDoubleExpTerms_page() {
	// docs:start
	terms := []helmholtz.DoubleExpTerm[float64]{{N: 0.01, D: 2, T: 1, Ld: 1, Gd: 0.5, Lt: 1, Gt: 0.5}}
	v, err := helmholtz.DoubleExpTerms(terms, 0.5, 0.8)
	if err != nil {
		panic(err)
	}
	fmt.Printf("double exponential sum = %.10g\n", v.A)
	// docs:end

	// Output:
	// double exponential sum = 0.001044091554
}

func ExampleSinhCoshTerms_page() {
	// docs:start
	sinh := []helmholtz.PlanckEinstein[float64]{{V: 1.2, Theta: 1.8}}
	cosh := []helmholtz.PlanckEinstein[float64]{{V: 0.6, Theta: 4.7}}
	v, err := helmholtz.SinhCoshTerms(sinh, cosh, 0.8)
	if err != nil {
		panic(err)
	}
	fmt.Printf("sinh/cosh sum = %.10g\n", v.A)
	// docs:end

	// Output:
	// sinh/cosh sum = -1.013539756
}

func ExampleNewState_page() {
	// docs:start
	fluid := exampleFluid()
	v, err := helmholtz.NewState(&fluid, 283.1173095703125, 9075.341587)
	if err != nil {
		panic(err)
	}
	fmt.Printf("pressure = %.10g Pa\n", v.P)
	fmt.Printf("enthalpy = %.10g J/mol\n", v.H)
	// docs:end

	// Output:
	// pressure = 156325.3745 Pa
	// enthalpy = 8405.151725 J/mol
}

func ExampleNewStateDerived_page() {
	// docs:start
	fluid := exampleFluid()
	v, err := helmholtz.NewStateDerived(&fluid, 202.226654052734375, 0.51786041259765625)
	if err != nil {
		panic(err)
	}
	fmt.Printf("isothermal compressibility = %.10g 1/Pa\n", v.KappaT)
	// docs:end

	// Output:
	// isothermal compressibility = 0.001149511248 1/Pa
}

func ExampleState_ToArray_page() {
	// docs:start
	fluid := exampleFluid()
	v, err := helmholtz.NewState(&fluid, 283.1173095703125, 9075.341587)
	if err != nil {
		panic(err)
	}
	a := v.ToArray()
	fmt.Printf("%d numbers; first (P) = %.10g\n", len(a), a[0])
	// docs:end

	// Output:
	// 13 numbers; first (P) = 156325.3745
}

func ExampleStateDerived_ToArray_page() {
	// docs:start
	fluid := exampleFluid()
	v, err := helmholtz.NewStateDerived(&fluid, 202.226654052734375, 0.51786041259765625)
	if err != nil {
		panic(err)
	}
	a := v.ToArray()
	fmt.Printf("%d numbers; first (KappaT) = %.10g\n", len(a), a[0])
	// docs:end

	// Output:
	// 6 numbers; first (KappaT) = 0.001149511248
}

func ExampleDensityPt_page() {
	// docs:start
	fluid := exampleFluid()
	v, err := helmholtz.DensityPt(&fluid, 156325.375, 283.1173095703125, helmholtz.PhaseLiquid)
	if err != nil {
		panic(err)
	}
	fmt.Printf("density = %.10g mol/m^3\n", v)
	// docs:end

	// Output:
	// density = 9075.341587 mol/m^3
}

func ExampleSpinodalDensities_page() {
	// docs:start
	fluid := exampleFluid()
	v, err := helmholtz.SpinodalDensities(&fluid, 283.1173095703125)
	if err != nil {
		panic(err)
	}
	fmt.Printf("spinodal densities = %.10g mol/m^3\n", v)
	// docs:end

	// Output:
	// spinodal densities = [1189.143409 7323.705223] mol/m^3
}

func ExampleFlashPt_page() {
	// docs:start
	fluid := exampleFluid()
	v, err := helmholtz.FlashPt(&fluid, 156325.375, 283.1173095703125)
	if err != nil {
		panic(err)
	}
	fmt.Printf("phase = %s; density = %.10g mol/m^3\n", v.Phase, v.Rho)
	// docs:end

	// Output:
	// phase = Vapor; density = 68.78966838 mol/m^3
}

func ExampleSaturationT_page() {
	// docs:start
	fluid := exampleFluid()
	v, err := helmholtz.SaturationT(&fluid, 283.1173095703125, 9540.697265625, 228.3997344970703)
	if err != nil {
		panic(err)
	}
	fmt.Printf("p = %.10g Pa; rho_l = %.10g; rho_v = %.10g mol/m^3\n", v.P, v.RhoL, v.RhoV)
	// docs:end

	// Output:
	// p = 521084.5735 Pa; rho_l = 9098.425765; rho_v = 252.9958163 mol/m^3
}

func ExampleNewSaturationP_page() {
	// docs:start
	fluid := exampleFluid()
	v, err := helmholtz.NewSaturationP(&fluid, 521084.5735207405, 283.1173095703125, 9540.697265625, 228.3997344970703)
	if err != nil {
		panic(err)
	}
	fmt.Printf("t = %.10g K; rho_l = %.10g; rho_v = %.10g mol/m^3\n", v.T, v.RhoL, v.RhoV)
	// docs:end

	// Output:
	// t = 283.1173096 K; rho_l = 9098.425765; rho_v = 252.9958163 mol/m^3
}

func ExampleNewVaporization_page() {
	// docs:start
	fluid := exampleFluid()
	v, err := helmholtz.NewVaporization(&fluid, 283.1173095703125, 9540.697265625, 228.3997344970703)
	if err != nil {
		panic(err)
	}
	fmt.Printf("dh = %.10g J/mol; dp/dt = %.10g Pa/K\n", v.Dh, v.DpDt)
	// docs:end

	// Output:
	// dh = 14602.60774 J/mol; dp/dt = 13422.22902 Pa/K
}

func ExampleNewSaturationSlopes_page() {
	// docs:start
	fluid := exampleFluid()
	v, err := helmholtz.NewSaturationSlopes(&fluid, 283.1173095703125, 9540.697265625, 228.3997344970703)
	if err != nil {
		panic(err)
	}
	fmt.Printf("liquid density slope = %.10g mol/(m^3 K)\n", v.DrhoLDt)
	// docs:end

	// Output:
	// liquid density slope = -15.26444005 mol/(m^3 K)
}

func ExampleFlashPh_page() {
	// docs:start
	fluid := exampleFluid()
	s, err := helmholtz.NewState(&fluid, 283.1173095703125, 9075.341587)
	if err != nil {
		panic(err)
	}
	v, err := helmholtz.FlashPh(&fluid, s.P, s.H, 150.0, 500.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("t = %.10g K; density = %.10g mol/m^3; two phase = %t\n", v.T, v.Rho, v.Quality != nil)
	// docs:end

	// Output:
	// t = 243.7522595 K; density = 419.9926531 mol/m^3; two phase = true
}

func ExampleFlashPs_page() {
	// docs:start
	fluid := exampleFluid()
	st, err := helmholtz.NewState(&fluid, 283.1173095703125, 9075.341587)
	if err != nil {
		panic(err)
	}
	v, err := helmholtz.FlashPs(&fluid, st.P, st.S, 150.0, 500.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("t = %.10g K; density = %.10g mol/m^3; two phase = %t\n", v.T, v.Rho, v.Quality != nil)
	// docs:end

	// Output:
	// t = 243.7522595 K; density = 450.8046298 mol/m^3; two phase = true
}

func ExampleFlashTq_page() {
	// docs:start
	fluid := exampleFluid()
	v, err := helmholtz.FlashTq(&fluid, 283.1173095703125, 0.5, 9540.697265625, 228.3997344970703)
	if err != nil {
		panic(err)
	}
	fmt.Printf("p = %.10g Pa; bulk density = %.10g mol/m^3\n", v.P, v.Rho)
	// docs:end

	// Output:
	// p = 521084.5735 Pa; bulk density = 492.302402 mol/m^3
}

func ExampleFlashPq_page() {
	// docs:start
	fluid := exampleFluid()
	v, err := helmholtz.FlashPq(&fluid, 521084.5735207405, 0.5, 283.1173095703125, 9540.697265625, 228.3997344970703)
	if err != nil {
		panic(err)
	}
	fmt.Printf("t = %.10g K; bulk density = %.10g mol/m^3\n", v.T, v.Rho)
	// docs:end

	// Output:
	// t = 283.1173096 K; bulk density = 492.302402 mol/m^3
}

func ExampleFlashTrho_page() {
	// docs:start
	fluid := exampleFluid()
	v, err := helmholtz.FlashTrho(&fluid, 283.1173095703125, 5000.0, 9540.697265625, 228.3997344970703)
	if err != nil {
		panic(err)
	}
	fmt.Printf("kind = %d; quality = %.10g\n", v.Kind, v.Quality)
	// docs:end

	// Output:
	// kind = 1; quality = 0.02344452622
}

func ExampleAncillaryPressure_page() {
	// docs:start
	terms := []helmholtz.AncillaryTerm[float64]{{N: -6.0, T: 1.0}, {N: 1.5, T: 1.5}, {N: -1.2, T: 2.5}, {N: -3.0, T: 5.0}}
	v, err := helmholtz.AncillaryPressure(terms, 400.0, 4000000.0, 40.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("pressure = %.10g Pa\n", v)
	// docs:end

	// Output:
	// pressure = 1.033121627e-23 Pa
}

func ExampleAncillaryLiquidDensity_page() {
	// docs:start
	terms := []helmholtz.AncillaryTerm[float64]{{N: -6.0, T: 1.0}, {N: 1.5, T: 1.5}, {N: -1.2, T: 2.5}, {N: -3.0, T: 5.0}}
	v, err := helmholtz.AncillaryLiquidDensity(terms, 400.0, 5000.0, 300.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("liquid density = %.10g mol/m^3\n", v)
	// docs:end

	// Output:
	// liquid density = -1764.648438 mol/m^3
}

func ExampleAncillaryVaporDensity_page() {
	// docs:start
	terms := []helmholtz.AncillaryTerm[float64]{{N: -6.0, T: 1.0}, {N: 1.5, T: 1.5}, {N: -1.2, T: 2.5}, {N: -3.0, T: 5.0}}
	v, err := helmholtz.AncillaryVaporDensity(terms, 400.0, 5000.0, 300.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("vapor density = %.10g mol/m^3\n", v)
	// docs:end

	// Output:
	// vapor density = 1292.409396 mol/m^3
}

func ExampleAncillaryPressureDt_page() {
	// docs:start
	terms := []helmholtz.AncillaryTerm[float64]{{N: -6.0, T: 1.0}, {N: 1.5, T: 1.5}, {N: -1.2, T: 2.5}, {N: -3.0, T: 5.0}}
	v, err := helmholtz.AncillaryPressureDt(terms, 400.0, 4000000.0, 300.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("pressure slope = %.10g Pa/K\n", v)
	// docs:end

	// Output:
	// pressure slope = 15614.73024 Pa/K
}

func ExampleAncillaryLiquidDensityDt_page() {
	// docs:start
	terms := []helmholtz.AncillaryTerm[float64]{{N: -6.0, T: 1.0}, {N: 1.5, T: 1.5}, {N: -1.2, T: 2.5}, {N: -3.0, T: 5.0}}
	v, err := helmholtz.AncillaryLiquidDensityDt(terms, 400.0, 5000.0, 300.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("liquid density slope = %.10g mol/(m^3 K)\n", v)
	// docs:end

	// Output:
	// liquid density slope = 66.35742188 mol/(m^3 K)
}

func ExampleAncillaryVaporDensityDt_page() {
	// docs:start
	terms := []helmholtz.AncillaryTerm[float64]{{N: -6.0, T: 1.0}, {N: 1.5, T: 1.5}, {N: -1.2, T: 2.5}, {N: -3.0, T: 5.0}}
	v, err := helmholtz.AncillaryVaporDensityDt(terms, 400.0, 5000.0, 300.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("vapor density slope = %.10g mol/(m^3 K)\n", v)
	// docs:end

	// Output:
	// vapor density slope = 17.1521911 mol/(m^3 K)
}

func ExampleSurfaceTension_page() {
	// docs:start
	terms := []helmholtz.AncillaryTerm[float64]{{N: -6.0, T: 1.0}, {N: 1.5, T: 1.5}, {N: -1.2, T: 2.5}, {N: -3.0, T: 5.0}}
	v, err := helmholtz.SurfaceTension(terms, 400.0, 300.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("surface tension = %.10g N/m\n", v)
	// docs:end

	// Output:
	// surface tension = -1.352929688 N/m
}

func ExampleSurfaceTensionDt_page() {
	// docs:start
	terms := []helmholtz.AncillaryTerm[float64]{{N: -6.0, T: 1.0}, {N: 1.5, T: 1.5}, {N: -1.2, T: 2.5}, {N: -3.0, T: 5.0}}
	v, err := helmholtz.SurfaceTensionDt(terms, 400.0, 300.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("surface tension slope = %.10g N/(m K)\n", v)
	// docs:end

	// Output:
	// surface tension slope = 0.01327148437 N/(m K)
}

func ExampleAncillaryTemperature_page() {
	// docs:start
	terms := []helmholtz.AncillaryTerm[float64]{{N: -6.0, T: 1.0}, {N: 1.5, T: 1.5}, {N: -1.2, T: 2.5}, {N: -3.0, T: 5.0}}
	v, err := helmholtz.AncillaryTemperature(terms, 400.0, 4000000.0, 100.0, 1000000.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("temperature = %.10g K\n", v)
	// docs:end

	// Output:
	// temperature = 318.7546694 K
}

func ExampleSaturationPFromAncillary_page() {
	// docs:start
	fluid := exampleFluid()
	terms := []helmholtz.AncillaryTerm[float64]{{N: -6.0, T: 1.0}, {N: 1.5, T: 1.5}, {N: -1.2, T: 2.5}, {N: -3.0, T: 5.0}}
	liquid := []helmholtz.AncillaryTerm[float64]{{N: 1.0, T: 0.35}, {N: 0.44, T: 0.8}, {N: -0.17, T: 2.0}}
	vapor := []helmholtz.AncillaryTerm[float64]{{N: -2.5, T: 0.38}, {N: -6.0, T: 1.2}, {N: -15.0, T: 3.0}}
	v, err := helmholtz.SaturationPFromAncillary(&fluid, terms, liquid, vapor, 121.33599090576172, 22852.16720677706)
	if err != nil {
		panic(err)
	}
	fmt.Printf("t = %.10g K\n", v.T)
	// docs:end

	// Output:
	// t = 202.2266541 K
}

func ExampleVirialB_page() {
	// docs:start
	fluid := exampleFluid()
	v, err := helmholtz.VirialB(&fluid, 300.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("B = %.10g m^3/mol\n", v)
	// docs:end

	// Output:
	// B = -0.0004587461579 m^3/mol
}

func ExampleVirialC_page() {
	// docs:start
	fluid := exampleFluid()
	v, err := helmholtz.VirialC(&fluid, 300.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("C = %.10g m^6/mol^2\n", v)
	// docs:end

	// Output:
	// C = 4.551111009e-08 m^6/mol^2
}

func ExampleVirialBDt_page() {
	// docs:start
	fluid := exampleFluid()
	v, err := helmholtz.VirialBDt(&fluid, 300.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("dB/dT = %.10g m^3/(mol K)\n", v)
	// docs:end

	// Output:
	// dB/dT = 2.617681994e-06 m^3/(mol K)
}

func ExampleJouleThomsonZeroDensity_page() {
	// docs:start
	fluid := exampleFluid()
	v, err := helmholtz.JouleThomsonZeroDensity(&fluid, 300.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("coefficient = %.10g K/Pa\n", v)
	// docs:end

	// Output:
	// coefficient = 3.476974551e-05 K/Pa
}

func ExampleBoyleTemperature_page() {
	// docs:start
	fluid := exampleFluid()
	v, err := helmholtz.BoyleTemperature(&fluid, 100.0, 2000.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("Boyle temperature = %.10g K\n", v)
	// docs:end

	// Output:
	// Boyle temperature = 1436.345394 K
}

func ExampleJouleThomsonInversionZeroDensity_page() {
	// docs:start
	fluid := exampleFluid()
	v, err := helmholtz.JouleThomsonInversionZeroDensity(&fluid, 100.0, 4000.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("inversion temperature = %.10g K\n", v)
	// docs:end

	// Output:
	// inversion temperature = 2500.775259 K
}
