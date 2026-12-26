package helmholtz

import "math"

func lambdaDual(t, rho dual) dual {
	tr := t.scale(1 / 647.096)
	r := rho.scale(1 / 322.0)
	inv := dk(1).div(tr)
	gas := dk(0.0004096266)
	for _, c := range [4]float64{-0.003454586, 0.006770357, 0.01323095, 0.002443221} {
		gas = gas.mul(inv).addc(c)
	}
	sum := dk(0)
	for k := len(condL) - 1; k >= 0; k-- {
		poly := dk(0)
		for j := len(condL[k]) - 1; j >= 0; j-- {
			poly = poly.mul(r.addc(-1)).addc(condL[k][j])
		}
		sum = sum.mul(inv.addc(-1)).add(poly)
	}
	return tr.sqrt().scale(0.001).div(gas).mul(r.mul(sum).exp())
}

func enhancementDual(t, rho, cp, cv, visc, y dual) dual {
	r := rho.scale(1 / 322.0)
	ratio := cv.div(cp)
	one := dk(1)
	inner := one.div(one.div(y).add(y.mul(y).div(r.mul(r).scale(3)))).neg()
	z := dk(2).div(y.scale(math.Pi)).mul(one.sub(ratio).mul(y.atan()).add(ratio.mul(y)).add(inner.expm1()))
	return r.scale(0.001 * 177.8514).mul(cp.scale(1 / 461.51805)).mul(t.scale(1 / 647.096)).div(visc.scale(1e6)).mul(z)
}

// WaterConductivity gives the thermal conductivity (W/(m K)) of ordinary water without critical
// enhancement (IAPWS R15-11). t in K, finite and > 0; rho in kg/m^3, finite and >= 0.
func WaterConductivity(t, rho float64) (float64, error) {
	if err := firstError(checkPositive("t", t), checkNonNegative("rho", rho)); err != nil {
		return 0, err
	}
	return transportResult(lambdaDual(dk(t), dk(rho)).v)
}

// WaterConductivityEnhanced gives the conductivity with the critical enhancement. cp >= cv > 0
// (J/(kg K)), viscosity > 0 (Pa s, with enhancement), drhoDp and drhoDpRef >= 0 (kg m^-3 Pa^-1).
func WaterConductivityEnhanced(t, rho, cp, cv, viscosity, drhoDp, drhoDpRef float64) (float64, error) {
	if err := firstError(checkPositive("t", t), checkNonNegative("rho", rho), checkPositive("cp", cp),
		checkPositive("cv", cv), checkRule("cv", cv <= cp, "must not exceed cp"),
		checkPositive("viscosity", viscosity), checkNonNegative("drho_dp", drhoDp),
		checkNonNegative("drho_dp_ref", drhoDpRef)); err != nil {
		return 0, err
	}
	xi, err := correlationLength(t, rho, drhoDp, drhoDpRef)
	if err != nil {
		return 0, err
	}
	y := xi / 0.40
	base, err := WaterConductivity(t, rho)
	if err != nil {
		return 0, err
	}
	if y < ySeam || rho == 0 {
		return base, nil
	}
	e := enhancementDual(dk(t), dk(rho), dk(cp), dk(cv), dk(viscosity), dk(y)).v
	return transportResult(base + e)
}

var condNames = []string{"t", "rho", "cp", "cv", "viscosity", "drho_dp", "drho_dp_ref"}

func conductivityRun(t, rho Measured, corr [][]float64, strict bool) (Propagated, error) {
	in := []trInput{{"t", true, t.Value, t.StdDev}, {"rho", false, rho.Value, rho.StdDev}}
	if err := trCheck(in, corr); err != nil {
		return Propagated{}, err
	}
	value, err := WaterConductivity(t.Value, rho.Value)
	if err != nil {
		return Propagated{}, err
	}
	return trFinish(value, lambdaDual(dvar(0, t.Value), dvar(1, rho.Value)), in, corr, strict, nil, "")
}

func conductivityEnhancedRun(m []Measured, corr [][]float64, strict bool) (Propagated, error) {
	open := []bool{true, false, true, true, true, false, false}
	in := make([]trInput, 7)
	for i := range in {
		in[i] = trInput{condNames[i], open[i], m[i].Value, m[i].StdDev}
	}
	if err := trCheck(in, corr); err != nil {
		return Propagated{}, err
	}
	v := func(i int) float64 { return m[i].Value }
	value, err := WaterConductivityEnhanced(v(0), v(1), v(2), v(3), v(4), v(5), v(6))
	if err != nil {
		return Propagated{}, err
	}
	d := func(i int) dual { return dvar(i, m[i].Value) }
	t, rho, cp, cv, visc := d(0), d(1), d(2), d(3), d(4)
	chi, xi := chiXi(t, rho, d(5), d(6))
	y := xi.scale(1 / 0.40)
	base := lambdaDual(t, rho)
	warn := ""
	if sdChi := sdOf(chi, in, corr); sdChi > 0 && math.Abs(chi.v) <= 2*sdChi {
		warn = driverOf(chi, in)
	}
	onBase := y.v < ySeam || rho.v == 0
	if y.v <= 0 || rho.v == 0 {
		return trFinish(value, base, in, corr, strict, nil, warn)
	}
	full := base.add(enhancementDual(t, rho, cp, cv, visc, y))
	near, other := full, base
	if onBase {
		near, other = base, full
	}
	var seam *Seam
	if sdY := sdOf(y, in, corr); sdY > 0 && math.Abs(y.v-ySeam) <= 2*sdY {
		step := math.Abs(enhancementDual(t, rho, cp, cv, visc, dk(ySeam)).v)
		seam = &Seam{
			Input: driverOf(y, in), Decider: y.v, Location: ySeam, StdDev: sdY, Step: step,
			Sides: [][]float64{near.d[:], other.d[:]},
		}
	}
	return trFinish(value, near, in, corr, strict, seam, warn)
}

// WaterConductivityU gives WaterConductivity with its standard deviation for measured t and rho.
// The value has the bits of the plain result; see WaterViscosityU for the warning rule.
func WaterConductivityU(t, rho Measured) (Uncertain, error) {
	p, err := conductivityRun(t, rho, nil, false)
	return p.Output, err
}

// WaterConductivityPropagate is the Propagate form: (t, rho), an optional 2 by 2 matrix, two gradient entries.
func WaterConductivityPropagate(x, stdDev []float64, corr [][]float64) (Propagated, error) {
	if err := trPropagate(condNames[:2], x, stdDev); err != nil {
		return Propagated{}, err
	}
	m := measuredOf(x, stdDev)
	return conductivityRun(m[0], m[1], corr, true)
}

// WaterConductivityEnhancedU gives WaterConductivityEnhanced with its standard deviation. Seams: chi <= 0
// clamps xi to 0 (near_limit); the enhancement is dropped for y < 1.2e-7 and for rho = 0, a corner
// (near_limit and a step added to the standard deviation, or Err set on the output for a jump).
func WaterConductivityEnhancedU(t, rho, cp, cv, viscosity, drhoDp, drhoDpRef Measured) (Uncertain, error) {
	p, err := conductivityEnhancedRun([]Measured{t, rho, cp, cv, viscosity, drhoDp, drhoDpRef}, nil, false)
	return p.Output, err
}

// WaterConductivityEnhancedPropagate is the Propagate form: seven values (t, rho, cp, cv,
// viscosity, drho_dp, drho_dp_ref), an optional 7 by 7 matrix, seven gradient entries.
func WaterConductivityEnhancedPropagate(x, stdDev []float64, corr [][]float64) (Propagated, error) {
	if err := trPropagate(condNames, x, stdDev); err != nil {
		return Propagated{}, err
	}
	return conductivityEnhancedRun(measuredOf(x, stdDev), corr, true)
}
