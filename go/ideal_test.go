package helmholtz

import (
	"errors"
	"math"
	"testing"
)

// Given small and large Planck arguments, when evaluated, then both precisions retain their limits.
func TestAlpha0PlanckEinsteinLimits(t *testing.T) {
	i32 := Ideal[float32]{Planck: []PlanckEinstein[float32]{{2, 0.5}}}
	big := must(Alpha0(&i32, 1, 400))
	requireFluid(t, abs(big.A) < 1e-30 && abs(big.AT) < 1e-30)
	small := must(Alpha0(&i32, 1, 1e-5))
	want := 2 * ln(float32(0.5e-5))
	requireFluid(t, abs(small.A-want) <= 1e-4*abs(want))
	i64 := Ideal[float64]{Planck: []PlanckEinstein[float64]{{1, 1}}}
	far, near := must(Alpha0(&i64, 1, 2000)), must(Alpha0(&i64, 1, 1e-12))
	requireFluid(t, abs(far.A) <= 0x1p-1022 && abs(far.ATt) <= 0x1p-1022)
	requireFluid(t, abs(near.A-math.Log(1e-12)) < 1e-11)
}

// Given multiple invalid inputs, when Alpha0 checks them, then errors.As names the first Rust field.
func TestAlpha0ErrorTypesAndOrder(t *testing.T) {
	for _, c := range []struct {
		name  string
		ideal Ideal[float64]
	}{
		{"a1", Ideal[float64]{A1: math.NaN(), A2: math.Inf(1)}},
		{"a2", Ideal[float64]{A2: math.Inf(1), C: math.NaN()}},
		{"c", Ideal[float64]{C: math.NaN(), Power: []IdealPower[float64]{{math.NaN(), 0}}}},
		{"n", Ideal[float64]{Power: []IdealPower[float64]{{math.NaN(), math.NaN()}}}},
		{"t", Ideal[float64]{Power: []IdealPower[float64]{{1, math.Inf(-1)}}}},
		{"v", Ideal[float64]{Planck: []PlanckEinstein[float64]{{math.NaN(), 0}}}},
		{"theta", Ideal[float64]{Planck: []PlanckEinstein[float64]{{1, 0}}}},
	} {
		_, err := Alpha0(&c.ideal, math.NaN(), 0)
		requireFluid(t, errorMatches("InvalidInput:"+c.name, err))
	}
	for _, c := range [][2]float64{{math.NaN(), 1}, {0, 1}, {1, -2}, {1, math.Inf(1)}} {
		_, err := Alpha0(&Ideal[float64]{}, c[0], c[1])
		requireFluid(t, errorMatches("InvalidInput:"+map[bool]string{true: "tau", false: "delta"}[c[0] == 1], err))
	}
	_, err := Alpha0(&Ideal[float64]{}, math.SmallestNonzeroFloat64, 1)
	var noValue *NoValueError
	requireFluid(t, errors.As(err, &noValue))
}

func sinhRow[T Float](r []string) (Derivs[T], error) {
	s := []PlanckEinstein[T]{{T(1.5), T(0.01)}, {T(-0.25), 2}}
	c := []PlanckEinstein[T]{{T(0.75), T(0.5)}, {T(0.125), 40}}
	if r[1] == "2" {
		s, c = []PlanckEinstein[T]{{T(0.5), 40}, {2, T(0.25)}}, []PlanckEinstein[T]{{T(-0.5), T(0.01)}, {T(1.25), 2}}
	}
	if p := map[string]*T{"3": &s[0].V, "4": &s[0].Theta, "5": &c[0].V, "6": &c[0].Theta, "7": &s[0].Theta}[r[1]]; p != nil {
		*p = map[string]T{"3": T(math.NaN()), "4": 0, "5": T(math.Inf(1)), "6": -1, "7": 40}[r[1]]
	}
	return SinhCoshTerms(s, c, T(number(r[3])))
}

func TestAlpha0SinhCoshTermsReplay(t *testing.T) {
	idealResidualReplay[float64](t)
	idealResidualReplay[float32](t)
	supplementReplay[float64](t, "sinh_cosh", 36, 6, sinhRow[float64])
	supplementReplay[float32](t, "sinh_cosh", 36, 6, sinhRow[float32])
}
