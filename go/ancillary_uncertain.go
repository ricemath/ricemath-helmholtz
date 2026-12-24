package helmholtz

import (
	"fmt"
	"math"
)

// ancKind names the ancillary function that a shared routine works for.
type ancKind int

const (
	ancPressure ancKind = iota
	ancPressureDt
	ancLiquid
	ancLiquidDt
	ancVapor
	ancVaporDt
	ancTension
	ancTensionDt
)

func ancPlain(k ancKind, terms []AncillaryTerm[float64], tc, xc, t float64) (float64, error) {
	switch k {
	case ancPressure:
		return AncillaryPressure(terms, tc, xc, t)
	case ancPressureDt:
		return AncillaryPressureDt(terms, tc, xc, t)
	case ancLiquid:
		return AncillaryLiquidDensity(terms, tc, xc, t)
	case ancLiquidDt:
		return AncillaryLiquidDensityDt(terms, tc, xc, t)
	case ancVapor:
		return AncillaryVaporDensity(terms, tc, xc, t)
	case ancVaporDt:
		return AncillaryVaporDensityDt(terms, tc, xc, t)
	case ancTension:
		return SurfaceTension(terms, tc, t)
	case ancTensionDt:
	}
	return SurfaceTensionDt(terms, tc, t)
}

// ancSlope is the exact derivative of the function with respect to t. It is infinite or NaN
// where a term has an infinite slope (at t = t_crit). The inputs are already checked.
func ancSlope(k ancKind, terms []AncillaryTerm[float64], tc, xc, t float64) float64 {
	theta := (tc - t) / tc
	var s, s1, s2 float64
	for _, term := range terms {
		n, e := term.N, term.T
		if math.Abs(n) <= 0 {
			continue
		}
		s += n * math.Pow(theta, e)
		s1 += n * e * math.Pow(theta, e-1)
		if math.Abs(e-1) > 0 {
			s2 += n * e * (e - 1) * math.Pow(theta, e-2)
		}
	}
	a1 := -s1/t - tc*s/(t*t)
	a2 := s2/(tc*t) + 2*s1/(t*t) + 2*tc*s/(t*t*t)
	switch k {
	case ancPressure:
		return xc * math.Exp(tc*s/t) * a1
	case ancPressureDt:
		return xc * math.Exp(tc*s/t) * (a1*a1 + a2)
	case ancLiquid:
		return -xc * s1 / tc
	case ancLiquidDt:
		return xc * s2 / (tc * tc)
	case ancVapor:
		return -xc * math.Exp(s) * s1 / tc
	case ancVaporDt:
		return xc * math.Exp(s) * (s1*s1 + s2) / (tc * tc)
	case ancTension:
		return -s1 / tc
	case ancTensionDt:
	}
	return s2 / (tc * tc)
}

func notFinite(v float64) bool { return math.IsInf(v, 0) || math.IsNaN(v) }

// ancRun is the shared routine of the uncertain forms. strict is the Propagate rule: an
// infinite slope gives UnavailableError also for an exact t.
func ancRun(k ancKind, terms []AncillaryTerm[float64], tc, xc float64, t Measured, corr [][]float64, strict bool) (Uncertain, float64, error) {
	if err := t.Validate("t"); err != nil {
		return Uncertain{}, 0, err
	}
	u := t.StdDev
	// checks the correlation matrix
	if _, err := Propagate([]float64{0}, []float64{u}, corr); err != nil {
		return Uncertain{}, 0, err
	}
	value, err := ancPlain(k, terms, tc, xc, t.Value)
	if err != nil {
		return Uncertain{}, 0, err
	}
	g := ancSlope(k, terms, tc, xc, t.Value)
	unavailable := &UnavailableError{Reason: "the slope with respect to t is infinite at t = t_crit"}
	var sd float64
	if !notFinite(g) {
		if sd, err = Propagate([]float64{g}, []float64{u}, corr); err != nil {
			return Uncertain{}, 0, err
		}
	} else if strict || u > 0 {
		return Uncertain{}, 0, unavailable
	}
	if notFinite(sd) {
		return Uncertain{}, 0, unavailable
	}
	out := Uncertain{Value: value, StdDev: sd}
	if u > 0 && (t.Value-2*u <= 0 || t.Value+2*u > tc) {
		out.Warning = &Warning{Kind: WarningNearLimit, Input: "t"}
	}
	if notFinite(g) {
		g = 0
	}
	return out, g, nil
}

func ancU(k ancKind, terms []AncillaryTerm[float64], tc, xc float64, t Measured) (Uncertain, error) {
	r, _, err := ancRun(k, terms, tc, xc, t, nil, false)
	return r, err
}

func ancPropagate(k ancKind, terms []AncillaryTerm[float64], tc, xc float64, t, stdDev []float64, corr [][]float64) (Propagated, error) {
	if len(t) != 1 || len(stdDev) != 1 {
		return Propagated{}, &InvalidInputError{Name: "t", Reason: fmt.Sprintf("needs one value and one standard deviation, got %d and %d", len(t), len(stdDev))}
	}
	r, g, err := ancRun(k, terms, tc, xc, Measured{Value: t[0], StdDev: stdDev[0]}, corr, true)
	if err != nil {
		return Propagated{}, err
	}
	return Propagated{Output: r, Gradient: []float64{g}}, nil
}

// AncillaryPressureU gives AncillaryPressure with its standard deviation for a measured t.
// The value has the bits of the plain result. Errors: *StdDevError, the plain input errors,
// and *UnavailableError when the slope is infinite at t = t_crit and t has a standard deviation above 0.
// A near_limit warning names t when t plus or minus 2 standard deviations leaves 0 < t <= t_crit.
func AncillaryPressureU(terms []AncillaryTerm[float64], tCrit, pCrit float64, t Measured) (Uncertain, error) {
	return ancU(ancPressure, terms, tCrit, pCrit, t)
}

// AncillaryPressurePropagate gives AncillaryPressure with its standard deviation and gradient from slices of value and standard deviation of t and an optional 1 by 1 correlation matrix (nil is independent). The gradient has one entry.
func AncillaryPressurePropagate(terms []AncillaryTerm[float64], tCrit, pCrit float64, t, stdDev []float64, corr [][]float64) (Propagated, error) {
	return ancPropagate(ancPressure, terms, tCrit, pCrit, t, stdDev, corr)
}

// AncillaryPressureDtU is the U form of AncillaryPressureDt (Pa/K); see AncillaryPressureU.
func AncillaryPressureDtU(terms []AncillaryTerm[float64], tCrit, pCrit float64, t Measured) (Uncertain, error) {
	return ancU(ancPressureDt, terms, tCrit, pCrit, t)
}

// AncillaryPressureDtPropagate is the Propagate form of AncillaryPressureDt; see AncillaryPressurePropagate.
func AncillaryPressureDtPropagate(terms []AncillaryTerm[float64], tCrit, pCrit float64, t, stdDev []float64, corr [][]float64) (Propagated, error) {
	return ancPropagate(ancPressureDt, terms, tCrit, pCrit, t, stdDev, corr)
}

// AncillaryLiquidDensityU is the U form of AncillaryLiquidDensity (mol/m^3); see AncillaryPressureU.
func AncillaryLiquidDensityU(terms []AncillaryTerm[float64], tCrit, rhoCrit float64, t Measured) (Uncertain, error) {
	return ancU(ancLiquid, terms, tCrit, rhoCrit, t)
}

// AncillaryLiquidDensityPropagate is the Propagate form of AncillaryLiquidDensity; see AncillaryPressurePropagate.
func AncillaryLiquidDensityPropagate(terms []AncillaryTerm[float64], tCrit, rhoCrit float64, t, stdDev []float64, corr [][]float64) (Propagated, error) {
	return ancPropagate(ancLiquid, terms, tCrit, rhoCrit, t, stdDev, corr)
}

// AncillaryLiquidDensityDtU is the U form of AncillaryLiquidDensityDt (mol/(m^3 K)); see AncillaryPressureU.
func AncillaryLiquidDensityDtU(terms []AncillaryTerm[float64], tCrit, rhoCrit float64, t Measured) (Uncertain, error) {
	return ancU(ancLiquidDt, terms, tCrit, rhoCrit, t)
}

// AncillaryLiquidDensityDtPropagate is the Propagate form of AncillaryLiquidDensityDt; see AncillaryPressurePropagate.
func AncillaryLiquidDensityDtPropagate(terms []AncillaryTerm[float64], tCrit, rhoCrit float64, t, stdDev []float64, corr [][]float64) (Propagated, error) {
	return ancPropagate(ancLiquidDt, terms, tCrit, rhoCrit, t, stdDev, corr)
}

// AncillaryVaporDensityU is the U form of AncillaryVaporDensity (mol/m^3); see AncillaryPressureU.
func AncillaryVaporDensityU(terms []AncillaryTerm[float64], tCrit, rhoCrit float64, t Measured) (Uncertain, error) {
	return ancU(ancVapor, terms, tCrit, rhoCrit, t)
}

// AncillaryVaporDensityPropagate is the Propagate form of AncillaryVaporDensity; see AncillaryPressurePropagate.
func AncillaryVaporDensityPropagate(terms []AncillaryTerm[float64], tCrit, rhoCrit float64, t, stdDev []float64, corr [][]float64) (Propagated, error) {
	return ancPropagate(ancVapor, terms, tCrit, rhoCrit, t, stdDev, corr)
}

// AncillaryVaporDensityDtU is the U form of AncillaryVaporDensityDt (mol/(m^3 K)); see AncillaryPressureU.
func AncillaryVaporDensityDtU(terms []AncillaryTerm[float64], tCrit, rhoCrit float64, t Measured) (Uncertain, error) {
	return ancU(ancVaporDt, terms, tCrit, rhoCrit, t)
}

// AncillaryVaporDensityDtPropagate is the Propagate form of AncillaryVaporDensityDt; see AncillaryPressurePropagate.
func AncillaryVaporDensityDtPropagate(terms []AncillaryTerm[float64], tCrit, rhoCrit float64, t, stdDev []float64, corr [][]float64) (Propagated, error) {
	return ancPropagate(ancVaporDt, terms, tCrit, rhoCrit, t, stdDev, corr)
}

// SurfaceTensionU is the U form of SurfaceTension (N/m); see AncillaryPressureU.
func SurfaceTensionU(terms []AncillaryTerm[float64], tCrit float64, t Measured) (Uncertain, error) {
	return ancU(ancTension, terms, tCrit, 1, t)
}

// SurfaceTensionPropagate is the Propagate form of SurfaceTension; see AncillaryPressurePropagate.
func SurfaceTensionPropagate(terms []AncillaryTerm[float64], tCrit float64, t, stdDev []float64, corr [][]float64) (Propagated, error) {
	return ancPropagate(ancTension, terms, tCrit, 1, t, stdDev, corr)
}

// SurfaceTensionDtU is the U form of SurfaceTensionDt (N/(m K)); see AncillaryPressureU.
func SurfaceTensionDtU(terms []AncillaryTerm[float64], tCrit float64, t Measured) (Uncertain, error) {
	return ancU(ancTensionDt, terms, tCrit, 1, t)
}

// SurfaceTensionDtPropagate is the Propagate form of SurfaceTensionDt; see AncillaryPressurePropagate.
func SurfaceTensionDtPropagate(terms []AncillaryTerm[float64], tCrit float64, t, stdDev []float64, corr [][]float64) (Propagated, error) {
	return ancPropagate(ancTensionDt, terms, tCrit, 1, t, stdDev, corr)
}
