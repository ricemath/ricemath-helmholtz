package helmholtz

import "math"

// Water transport properties and the water sublimation and melting curves, ported from the Rust
// crate (IAPWS R12-08, R15-11, R14-08(2011)). Density is mass density in kg/m^3.

// waterViscH holds the sparse coefficients of IAPWS R12-08 table 2 as i, j, h.
var waterViscH = [][3]float64{
	{0, 0, 0.520094},
	{1, 0, 0.0850895},
	{2, 0, -1.08374},
	{3, 0, -0.289555},
	{0, 1, 0.222531},
	{1, 1, 0.999115},
	{2, 1, 1.88797},
	{3, 1, 1.26613},
	{5, 1, 0.120573},
	{0, 2, -0.281378},
	{1, 2, -0.906851},
	{2, 2, -0.772479},
	{3, 2, -0.489837},
	{4, 2, -0.257040},
	{0, 3, 0.161913},
	{1, 3, 0.257399},
	{0, 4, -0.0325372},
	{3, 4, 0.0698452},
	{4, 5, 0.00872102},
	{3, 6, -0.00435673},
	{5, 6, -0.000593264},
}

// waterCondL holds the coefficients of IAPWS R15-11 table 2; each row is a power of (1/Tr - 1).
var waterCondL = [5][6]float64{
	{1.60397357, -0.646013523, 0.111443906, 0.102997357, -0.0504123634, 0.00609859258},
	{2.33771842, -2.78843778, 1.53616167, -0.463045512, 0.0832827019, -0.00719201245},
	{2.19650529, -4.54580785, 3.55777244, -1.40944978, 0.275418278, -0.0205938816},
	{-1.21051378, 1.60812989, -0.621178141, 0.0716373224, 0.0, 0.0},
	{-2.7203370, 4.57586331, -3.18369245, 1.1168348, -0.19268305, 0.012913842},
}

func transportResult[T Float](v float64) (T, error) {
	out := fromF64[T](v)
	if !isFinite(out) || out <= 0 {
		return 0, &NoValueError{Reason: "nonpositive or nonfinite transport property"}
	}
	return out, nil
}

func waterViscosityF64(t, rho float64) float64 {
	tr := t / 647.096
	r := rho / 322.0
	inv := 1 / tr
	gas := 1.67752 + inv*(2.20462+inv*(0.6366564-inv*0.241605))
	sum := 0.0
	for _, h := range waterViscH {
		sum += h[2] * math.Pow(inv-1, h[0]) * math.Pow(r-1, h[1])
	}
	return 1e-4 * math.Sqrt(tr) / gas * math.Exp(r*sum)
}

// WaterViscosity is the shear viscosity of ordinary water in Pa s, without critical enhancement.
// Inputs: t in K, finite and above 0; rho in kg/m^3, finite and at least 0 (rho = 0 gives the
// dilute-gas limit). Errors: InvalidInputError for a bad input; NoValueError for a result that
// is not positive and finite.
func WaterViscosity[T Float](t, rho T) (T, error) {
	if err := firstError(checkPositive("t", t), checkNonNegative("rho", rho)); err != nil {
		return 0, err
	}
	return transportResult[T](waterViscosityF64(toF64(t), toF64(rho)))
}

// correlationLength is the correlation length in nm, R12-08 (20) to (21a) and R15-11.
func correlationLength(t, rho, derivative, reference float64) (float64, error) {
	chi := rho / 322.0 * (22.064e6 / 322.0) * (derivative - reference*970.644/t)
	if math.IsNaN(chi) || math.IsInf(chi, 0) {
		return 0, &NoValueError{Reason: "nonfinite susceptibility difference"}
	}
	xi := 0.0
	if chi > 0 {
		xi = 0.13 * math.Pow(chi/0.06, 0.630/1.239)
	}
	if math.IsNaN(xi) || math.IsInf(xi, 0) {
		return 0, &NoValueError{Reason: "nonfinite correlation length"}
	}
	return xi, nil
}

// viscosityY is the critical enhancement exponent term of R12-08 (15) to (19).
func viscosityY(xi float64) float64 {
	a := xi / 1.9
	b := xi / 1.1
	if xi <= 0.3817016416 {
		return a * math.Pow(b, 5) / 5 * (1 - a + a*a - 765.0/504.0*b*b)
	}
	psi := math.Atan(b)
	s := b / math.Sqrt(1+b*b)
	cos := 1 / math.Sqrt(1+b*b)
	w := math.Sqrt(math.Abs((a-1)/(a+1))) * b / (math.Sqrt(1+b*b) + 1)
	var l float64
	if a > 1 {
		l = math.Log1p(w) - math.Log1p(-w)
	} else {
		l = 2 * math.Atan(w)
	}
	return (3*s-4*s*s*s)/12 - (2*s*cos)/(4*a) + (1-1.25*a*a)*s/(a*a) -
		((1-1.5*a*a)*psi-math.Pow(math.Abs(a*a-1), 1.5)*l)/(a*a*a)
}

// WaterViscosityEnhanced is the shear viscosity of ordinary water in Pa s with the IAPWS critical
// enhancement. drhoDp and drhoDpRef are finite, non-negative (d rho / d p) at T in kg m^-3 Pa^-1,
// at t and at 970.644 K for the same density. Errors: InvalidInputError in argument order;
// NoValueError for a nonfinite correlation length or a result that is not positive and finite.
func WaterViscosityEnhanced[T Float](t, rho, drhoDp, drhoDpRef T) (T, error) {
	if err := firstError(checkPositive("t", t), checkNonNegative("rho", rho),
		checkNonNegative("drho_dp", drhoDp), checkNonNegative("drho_dp_ref", drhoDpRef)); err != nil {
		return 0, err
	}
	xi, err := correlationLength(toF64(t), toF64(rho), toF64(drhoDp), toF64(drhoDpRef))
	if err != nil {
		return 0, err
	}
	base, err := WaterViscosity(t, rho)
	if err != nil {
		return 0, err
	}
	return transportResult[T](toF64(base) * math.Exp(0.068*viscosityY(xi)))
}

// WaterConductivityCritical holds the caller inputs of the critical enhancement of the thermal
// conductivity: cp and cv in J kg^-1 K^-1, viscosity in Pa s, and the two density derivatives.
type WaterConductivityCritical[T Float] struct {
	Cp, Cv, Viscosity, DrhoDp, DrhoDpRef T
}

func waterConductivityF64(t, rho float64) float64 {
	tr := t / 647.096
	r := rho / 322.0
	inv := 1 / tr
	gas := 0.002443221 + inv*(0.01323095+inv*(0.006770357+inv*(-0.003454586+inv*0.0004096266)))
	sum := 0.0
	for i := len(waterCondL) - 1; i >= 0; i-- {
		poly := 0.0
		for j := len(waterCondL[i]) - 1; j >= 0; j-- {
			poly = poly*(r-1) + waterCondL[i][j]
		}
		sum = sum*(inv-1) + poly
	}
	return 0.001 * math.Sqrt(tr) / gas * math.Exp(r*sum)
}

// WaterConductivity is the thermal conductivity of ordinary water in W m^-1 K^-1, without
// critical enhancement. Inputs: t in K, finite and above 0; rho in kg/m^3, finite and at least 0.
// Errors: InvalidInputError for a bad input; NoValueError for a result that is not positive and finite.
func WaterConductivity[T Float](t, rho T) (T, error) {
	if err := firstError(checkPositive("t", t), checkNonNegative("rho", rho)); err != nil {
		return 0, err
	}
	return transportResult[T](waterConductivityF64(toF64(t), toF64(rho)))
}

// WaterConductivityEnhanced is the thermal conductivity of ordinary water in W m^-1 K^-1 with the
// IAPWS R15-11 critical enhancement. Errors: InvalidInputError (in argument order, then the fields
// of critical; cv must not exceed cp); NoValueError for a result that is not positive and finite.
func WaterConductivityEnhanced[T Float](t, rho T, critical WaterConductivityCritical[T]) (T, error) {
	if err := firstError(checkPositive("t", t), checkNonNegative("rho", rho),
		checkPositive("cp", critical.Cp), checkPositive("cv", critical.Cv),
		checkRule("cv", critical.Cv <= critical.Cp, "must not exceed cp"),
		checkPositive("viscosity", critical.Viscosity),
		checkNonNegative("drho_dp", critical.DrhoDp),
		checkNonNegative("drho_dp_ref", critical.DrhoDpRef)); err != nil {
		return 0, err
	}
	tf, rf := toF64(t), toF64(rho)
	xi, err := correlationLength(tf, rf, toF64(critical.DrhoDp), toF64(critical.DrhoDpRef))
	if err != nil {
		return 0, err
	}
	y := xi / 0.40
	base := waterConductivityF64(tf, rf)
	if y < 1.2e-7 || rf == 0 {
		return transportResult[T](base)
	}
	r := rf / 322.0
	cp, cv := toF64(critical.Cp), toF64(critical.Cv)
	ratio := cv / cp
	z := 2 / (math.Pi * y) * ((1-ratio)*math.Atan(y) + ratio*y +
		math.Expm1(-1/(1/y+y*y/(3*r*r))))
	enh := 0.001 * 177.8514 * r * (cp / 461.51805) * (tf / 647.096) / (toF64(critical.Viscosity) / 1e-6) * z
	return transportResult[T](base + enh)
}

func meltingPressureF64(ice IceForm, t float64) float64 {
	switch ice {
	case IceIh:
		theta := t / 273.16
		pi := 1.0
		for _, ab := range [3][2]float64{{1.19539337e6, 3}, {8.08183159e4, 25.75}, {3.33826860e3, 103.75}} {
			pi += ab[0] * (1 - math.Pow(theta, ab[1]))
		}
		return pi * 611.657
	case IceIII:
		return (1 - 0.299948*(1-math.Pow(t/251.165, 60))) * 208.566e6
	case IceV:
		return (1 - 1.18721*(1-math.Pow(t/256.164, 8))) * 350.1e6
	case IceVI:
		return (1 - 1.07476*(1-math.Pow(t/273.31, 4.6))) * 632.4e6
	case IceVII:
	}
	theta := t / 355.0
	lnPi := 1.73683*(1-1/theta) - 5.44606e-2*(1-math.Pow(theta, 5)) + 8.06106e-8*(1-math.Pow(theta, 22))
	return math.Exp(lnPi) * 2216e6
}

// MeltingPressure is the melting pressure in Pa of an ice form at t in K (IAPWS R14-08(2011)).
// t must be finite and inside MeltingRange of ice, ends included.
// Errors: InvalidInputError for a bad ice or t outside the range; NoValueError for a result that is not finite.
func MeltingPressure[T Float](ice IceForm, t T) (T, error) {
	r, err := MeltingRange[T](ice)
	if err != nil {
		return 0, err
	}
	if err = checkRule("t", isFinite(t) && t >= r.Lo && t <= r.Hi,
		"must be finite and inside the melting range of the ice form"); err != nil {
		return 0, err
	}
	p := fromF64[T](meltingPressureF64(ice, toF64(t)))
	if !isFinite(p) {
		return 0, &NoValueError{Reason: "melting pressure is not finite"}
	}
	return p, nil
}

func sublimationPressureF64(t float64) float64 {
	theta := t / 273.16
	sum := 0.0
	for _, ab := range [3][2]float64{{-21.2144006, 3.33333333e-3}, {27.3203819, 1.20666667}, {-6.10598130, 1.70333333}} {
		sum += ab[0] * math.Pow(theta, ab[1])
	}
	return math.Exp(sum/theta) * 611.657
}

// SublimationPressure is the sublimation pressure in Pa of ice Ih at t in K, for t from 50 K to
// 273.16 K, ends included (IAPWS R14-08(2011) Eq. 6).
// Errors: InvalidInputError for t outside the range; NoValueError for a result that is not positive and finite.
func SublimationPressure[T Float](t T) (T, error) {
	if err := checkRule("t", isFinite(t) && t >= 50 && t <= 273.16,
		"must be finite and in 50 K to 273.16 K"); err != nil {
		return 0, err
	}
	p := fromF64[T](sublimationPressureF64(toF64(t)))
	if !isFinite(p) || p <= 0 {
		return 0, &NoValueError{Reason: "sublimation pressure is not finite"}
	}
	return p, nil
}
