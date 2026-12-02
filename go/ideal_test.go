package helmholtz

import (
	"math"
	"testing"
)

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
	if r[1] == "2" {
		s, c = []PlanckEinstein[T]{{T(0.5), 40}, {2, T(0.25)}}, []PlanckEinstein[T]{{T(-0.5), T(0.01)}, {T(1.25), 2}}
	}
	for _, v := range []struct {
		code  string
		p     *T
		value T
	}{
		{"3", &s[0].V, T(math.NaN())}, {"4", &s[0].Theta, 0}, {"5", &c[0].V, T(math.Inf(1))}, {"6", &c[0].Theta, -1}, {"7", &s[0].Theta, 40},
	} {
		if r[1] == v.code {
			*v.p = v.value
		}
	}
	return SinhCoshTerms(s, c, T(number(r[3])))
}

func TestAlpha0SinhCoshTermsReplay(t *testing.T) {
	idealResidualReplay[float64](t)
	idealResidualReplay[float32](t)
	supplementReplay[float64](t, "sinh_cosh", 36, 6, sinhRow[float64])
	supplementReplay[float32](t, "sinh_cosh", 36, 6, sinhRow[float32])
}
