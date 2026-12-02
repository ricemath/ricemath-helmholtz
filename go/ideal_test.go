package helmholtz

import (
	"math"
	"testing"
)

// Given generated ideal references, when evaluated in either precision, then O, X and P pass.
func idealReplay[T Float](t *testing.T) {
	r := replay[T](t, "alpha0", func(a []T) (T, error) {
		data := idealData[T](float64(a[0]))
		d, err := Alpha0(&data, a[1], a[2])
		return d.ToArray()[index(float64(a[3]))], err
	})
	t.Logf("alpha0: %+v", r)
	requireFluid(t, r.Rows == 456 && r.ErrorRows == 6 && r.XRows == 444)
}
func TestAlpha0ReplayF64(t *testing.T) { idealReplay[float64](t) }
func TestAlpha0ReplayF32(t *testing.T) { idealReplay[float32](t) }

// Given an ideal model, when differenced, then plain derivatives agree.
func TestAlpha0DerivativesAgreeWithDifferences(t *testing.T) {
	data := idealData[float64](2)
	for _, p := range [][2]float64{{0.5, 0.7}, {2, 1.3}, {1, 3}} {
		dl, tau := p[0], p[1]
		d := must(Alpha0(&data, dl, tau))
		requireFluid(t, math.Float64bits(d.ADt) == 0 && d.AD == 1/dl && d.ADd == -1/(dl*dl))
		h := 1e-5
		up, down := must(Alpha0(&data, dl, tau+h)), must(Alpha0(&data, dl, tau-h))
		requireFluid(t, math.Abs((up.A-down.A)/(2*h)-d.AT) <= 1e-8*(1+math.Abs(d.AT)))
		requireFluid(t, math.Abs((up.AT-down.AT)/(2*h)-d.ATt) <= 1e-6*(1+math.Abs(d.ATt)))
	}
}

func planckLimits[T Float](t *testing.T, v, theta, big, small, tolerance T) {
	ideal := Ideal[T]{Planck: []PlanckEinstein[T]{{v, theta}}}
	far, near := must(Alpha0(&ideal, 1, big)), must(Alpha0(&ideal, 1, small))
	requireFluid(t, abs(far.A) < 1e-30 && abs(far.AT) < 1e-30 && abs(far.ATt) < 1e-30)
	want := v * ln(theta*small)
	requireFluid(t, abs(near.A-want) <= tolerance*(1+abs(want)))
}

func TestAlpha0PlanckEinsteinLimits(t *testing.T) {
	planckLimits[float64](t, 1, 1, 2000, 1e-12, 1e-12)
	planckLimits[float32](t, 2, 0.5, 400, 1e-5, 1e-4)
}

// Given invalid fields and points, when evaluated, then the first Rust input name is preserved.
func TestAlpha0InputChecks(t *testing.T) {
	for _, c := range []struct {
		data       Ideal[float64]
		delta, tau float64
		name       string
	}{
		{Ideal[float64]{Planck: []PlanckEinstein[float64]{{1, -1}}}, math.NaN(), 0, "theta"},
		{Ideal[float64]{A1: math.Inf(1)}, 0, 0, "a1"},
		{Ideal[float64]{A2: math.NaN()}, 0, 0, "a2"},
		{Ideal[float64]{C: math.Inf(-1)}, 0, 0, "c"},
		{Ideal[float64]{Power: []IdealPower[float64]{{math.NaN(), 0}}}, 0, 0, "n"},
		{Ideal[float64]{Power: []IdealPower[float64]{{1, math.NaN()}}}, 0, 0, "t"},
		{Ideal[float64]{Planck: []PlanckEinstein[float64]{{math.NaN(), 0}}}, 0, 0, "v"},
		{Ideal[float64]{}, math.NaN(), 1, "delta"},
		{Ideal[float64]{}, 0, 1, "delta"},
		{Ideal[float64]{}, 1, -2, "tau"},
		{Ideal[float64]{}, 1, math.Inf(1), "tau"},
	} {
		_, err := Alpha0(&c.data, c.delta, c.tau)
		requireFluid(t, errorMatches("InvalidInput:"+c.name, err))
	}
	_, err := Alpha0(&Ideal[float64]{}, math.SmallestNonzeroFloat64, 1)
	requireFluid(t, errorMatches("NoValue", err))
}

func sinhRow[T Float](r []string) (Derivs[T], error) {
	s := []PlanckEinstein[T]{{T(1.5), T(0.01)}, {T(-0.25), 2}}
	c := []PlanckEinstein[T]{{T(0.75), T(0.5)}, {T(0.125), 40}}
	switch r[1] {
	case "2":
		s = []PlanckEinstein[T]{{T(0.5), 40}, {2, T(0.25)}}
		c = []PlanckEinstein[T]{{T(-0.5), T(0.01)}, {T(1.25), 2}}
	case "3":
		s[0].V = T(math.NaN())
	case "4":
		s[0].Theta = 0
	case "5":
		c[0].V = T(math.Inf(1))
	case "6":
		c[0].Theta = -1
	case "7":
		s[0].Theta = 40
	}
	return SinhCoshTerms(s, c, T(number(r[3])))
}

func TestSinhCoshTermsReplayF64(t *testing.T) {
	supplementReplay[float64](t, "sinh_cosh", 36, 6, sinhRow[float64])
}

func TestSinhCoshTermsReplayF32(t *testing.T) {
	supplementReplay[float32](t, "sinh_cosh", 36, 6, sinhRow[float32])
}

func sinhCoshProperties[T Float](t *testing.T) {
	requireFluid(t, must(SinhCoshTerms[T](nil, nil, 1)) == DerivsZero[T]())
	term := []PlanckEinstein[T]{{2, 1}}
	for _, v := range []float64{1e-6, 0.1, 0.3} {
		x := T(v)
		d := must(SinhCoshTerms(term, term, x))
		m := expM1(-2 * x)
		want := 2 * ln(-m/(2+m))
		requireFluid(t, d.A < 0 && abs(d.A-want) <= 32*epsilon[T]()*abs(want))
	}
	for _, s := range []bool{true, false} {
		var a, b []PlanckEinstein[T]
		if s {
			a = term
		} else {
			b = term
		}
		d := must(SinhCoshTerms(a, b, 800))
		requireFluid(t, isFinite(d.A) && isFinite(d.AT) && abs(d.ATt) <= epsilon[T]())
	}
	for _, tau := range []float64{0, -1, math.NaN(), math.Inf(1)} {
		_, err := SinhCoshTerms[T](nil, nil, T(tau))
		requireFluid(t, errorMatches("InvalidInput:tau", err))
	}
}

func TestSinhCoshTermsIdentitiesLimitsAndInputs(t *testing.T) {
	sinhCoshProperties[float64](t)
	sinhCoshProperties[float32](t)
}
