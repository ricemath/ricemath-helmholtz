package helmholtz

import (
	"fmt"
	"math"
)

// IceForm is the solid phase of ordinary water on a melting curve (IAPWS R14-08(2011)).
type IceForm int

// The ice forms with a melting curve.
const (
	IceIh IceForm = iota
	IceIII
	IceV
	IceVI
	IceVII
)

const (
	meltTTriple = 273.16
	meltPTriple = 611.657
)

var (
	meltIhTerms = [3][2]float64{{1.19539337e6, 3.0}, {8.08183159e4, 25.75}, {3.33826860e3, 103.75}}
	subTerms    = [3][2]float64{{-21.2144006, 3.33333333e-3}, {27.3203819, 1.20666667}, {-6.10598130, 1.70333333}}
)

// MeltingRange gives the lowest and highest temperature (K) of the melting curve of ice.
func MeltingRange(ice IceForm) (lo, hi float64) {
	switch ice {
	case IceIh:
		return 251.165, meltTTriple
	case IceIII:
		return 251.165, 256.164
	case IceV:
		return 256.164, 273.31
	case IceVI:
		return 273.31, 355.0
	case IceVII:
		return 355.0, 715.0
	}
	return 355.0, 715.0
}

// meltEval gives the pressure and its derivative with respect to t (exact, chain rule).
func meltEval(ice IceForm, t float64) (p, dp float64) {
	switch ice {
	case IceIh:
		th := t / meltTTriple
		pi, dpi := 1.0, 0.0
		for _, a := range meltIhTerms {
			pi += a[0] * (1 - math.Pow(th, a[1]))
			dpi -= a[0] * a[1] * math.Pow(th, a[1]-1) / meltTTriple
		}
		return pi * meltPTriple, dpi * meltPTriple
	case IceIII:
		th := t / 251.165
		return (1 - 0.299948*(1-math.Pow(th, 60))) * 208.566e6,
			0.299948 * 60 * math.Pow(th, 59) / 251.165 * 208.566e6
	case IceV:
		th := t / 256.164
		return (1 - 1.18721*(1-math.Pow(th, 8))) * 350.1e6,
			1.18721 * 8 * math.Pow(th, 7) / 256.164 * 350.1e6
	case IceVI:
		th := t / 273.31
		return (1 - 1.07476*(1-math.Pow(th, 4.6))) * 632.4e6,
			1.07476 * 4.6 * math.Pow(th, 3.6) / 273.31 * 632.4e6
	case IceVII:
	}
	th := t / 355.0
	ln := 1.73683*(1-1/th) - 5.44606e-2*(1-math.Pow(th, 5)) + 8.06106e-8*(1-math.Pow(th, 22))
	dln := (1.73683/(th*th) + 5.44606e-2*5*math.Pow(th, 4) - 8.06106e-8*22*math.Pow(th, 21)) / 355.0
	p = math.Exp(ln) * 2216e6
	return p, p * dln
}

// MeltingPressure gives the melting pressure (Pa) of ice at temperature t (K). t must be finite
// and inside MeltingRange. Errors: *InvalidInputError (t), *NoValueError.
func MeltingPressure(ice IceForm, t float64) (float64, error) {
	lo, hi := MeltingRange(ice)
	if notFinite(t) || t < lo || t > hi {
		return 0, &InvalidInputError{Name: "t", Reason: "must be finite and inside the melting range of the ice form"}
	}
	p, _ := meltEval(ice, t)
	if notFinite(p) {
		return 0, &NoValueError{Reason: "melting pressure is not finite"}
	}
	return p, nil
}

func subEval(t float64) (p, dp float64) {
	th := t / meltTTriple
	var s, ds float64
	for _, a := range subTerms {
		s += a[0] * math.Pow(th, a[1])
		ds += a[0] * a[1] * math.Pow(th, a[1]-1)
	}
	// ln(p/p*) = s/th
	dln := (ds/th - s/(th*th)) / meltTTriple
	p = math.Exp(s/th) * meltPTriple
	return p, p * dln
}

// SublimationPressure gives the sublimation pressure (Pa) of ice Ih, 50 K to 273.16 K.
// Errors: *InvalidInputError (t), *NoValueError.
func SublimationPressure(t float64) (float64, error) {
	if notFinite(t) || t < 50 || t > meltTTriple {
		return 0, &InvalidInputError{Name: "t", Reason: "must be finite and in 50 K to 273.16 K"}
	}
	p, _ := subEval(t)
	if notFinite(p) || p <= 0 {
		return 0, &NoValueError{Reason: "sublimation pressure is not finite"}
	}
	return p, nil
}

func oneInputRun(plain func(float64) (float64, error), slope func(float64) float64, lo, hi float64, t Measured, corr [][]float64, strict bool) (Uncertain, float64, error) {
	if err := t.Validate("t"); err != nil {
		return Uncertain{}, 0, err
	}
	u := t.StdDev
	if _, err := Propagate([]float64{0}, []float64{u}, corr); err != nil {
		return Uncertain{}, 0, err
	}
	value, err := plain(t.Value)
	if err != nil {
		return Uncertain{}, 0, err
	}
	g := slope(t.Value)
	unavailable := &UnavailableError{Reason: "the slope with respect to t is not finite"}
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
	if u > 0 && (t.Value-2*u < lo || t.Value+2*u > hi) {
		out.Warning = &Warning{Kind: WarningNearLimit, Input: "t"}
	}
	if notFinite(g) {
		g = 0
	}
	return out, g, nil
}

func oneInputPropagate(run func(Measured, [][]float64) (Uncertain, float64, error), t, stdDev []float64, corr [][]float64) (Propagated, error) {
	if len(t) != 1 || len(stdDev) != 1 {
		return Propagated{}, &InvalidInputError{Name: "t", Reason: fmt.Sprintf("needs one value and one standard deviation, got %d and %d", len(t), len(stdDev))}
	}
	r, g, err := run(Measured{Value: t[0], StdDev: stdDev[0]}, corr)
	if err != nil {
		return Propagated{}, err
	}
	return Propagated{Output: r, Gradient: []float64{g}}, nil
}

func meltingRun(ice IceForm, t Measured, corr [][]float64, strict bool) (Uncertain, float64, error) {
	lo, hi := MeltingRange(ice)
	return oneInputRun(func(x float64) (float64, error) { return MeltingPressure(ice, x) },
		func(x float64) float64 { _, d := meltEval(ice, x); return d }, lo, hi, t, corr, strict)
}

// MeltingPressureU gives MeltingPressure with its standard deviation for a measured t. The value
// has the bits of the plain result. A near_limit warning names t when t plus or minus 2 standard
// deviations leaves the melting range. The ice form is plain, so no corner lies in one call.
func MeltingPressureU(ice IceForm, t Measured) (Uncertain, error) {
	r, _, err := meltingRun(ice, t, nil, false)
	return r, err
}

// MeltingPressurePropagate is the Propagate form of MeltingPressure: slices of value and standard
// deviation of t and an optional 1 by 1 correlation matrix. The gradient has one entry.
func MeltingPressurePropagate(ice IceForm, t, stdDev []float64, corr [][]float64) (Propagated, error) {
	return oneInputPropagate(func(m Measured, c [][]float64) (Uncertain, float64, error) {
		return meltingRun(ice, m, c, true)
	}, t, stdDev, corr)
}

func sublimationRun(t Measured, corr [][]float64, strict bool) (Uncertain, float64, error) {
	return oneInputRun(SublimationPressure, func(x float64) float64 { _, d := subEval(x); return d },
		50, meltTTriple, t, corr, strict)
}

// SublimationPressureU gives SublimationPressure with its standard deviation for a measured t.
// A near_limit warning names t when t plus or minus 2 standard deviations leaves 50 K to 273.16 K.
func SublimationPressureU(t Measured) (Uncertain, error) {
	r, _, err := sublimationRun(t, nil, false)
	return r, err
}

// SublimationPressurePropagate is the Propagate form of SublimationPressure; see MeltingPressurePropagate.
func SublimationPressurePropagate(t, stdDev []float64, corr [][]float64) (Propagated, error) {
	return oneInputPropagate(func(m Measured, c [][]float64) (Uncertain, float64, error) {
		return sublimationRun(m, c, true)
	}, t, stdDev, corr)
}
