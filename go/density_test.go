package helmholtz

import (
	"math"
	"testing"

	"github.com/ricemath/ricemath-helmholtz-rust/go/internal/fixture"
)

// valueRows returns the numeric arguments of the non-error rows of one function in values.tsv.
func valueRows(name string) (out [][]float64) {
	for _, r := range must(fixture.Read("../tests/fixtures/values.tsv")).Rows {
		if r[0] != name || r[8] != "-" {
			continue
		}
		var args []float64
		for _, s := range r[1:8] {
			if s != "-" {
				args = append(args, number(s))
			}
		}
		out = append(out, args)
	}
	return
}

func densityReplay[T Float](t *testing.T) {
	r := replay[T](t, "density_pt", func(a []T) (T, error) {
		f := fluidData[T](float64(a[0]))
		return DensityPt(&f, a[1], a[2], phase(float64(a[3])))
	})
	t.Logf("density_pt: %+v", r)
	requireFluid(t, [3]int{r.Rows, r.ErrorRows, r.XRows} == [3]int{90, 6, 84})
}

func TestDensityPtReplay(t *testing.T) {
	densityReplay[float64](t)
	densityReplay[float32](t)
}

func pressureSlope(f *Fluid[float64], t, rho float64) (float64, float64) {
	delta := rho / f.RhoRed
	r := must(Alphar(&f.Residual, delta, f.TRed/t))
	return rho * f.R * t * (1 + delta*r.AD), 1 + 2*delta*r.AD + delta*delta*r.ADd
}

func gibbs(f *Fluid[float64], t, rho float64) float64 {
	delta, tau := rho/f.RhoRed, f.TRed/t
	r := must(Alphar(&f.Residual, delta, tau))
	return must(Alpha0(&f.Ideal, delta, tau)).A + r.A + 1 + delta*r.AD
}

// Given every fluid-1 value row, solving it reproduces pressure on a stable branch.
func TestDensityPtPressureEquationAndPositiveSlope(t *testing.T) {
	f := fluidData[float64](1)
	checked := 0
	for _, a := range valueRows("density_pt") {
		if a[0] != 1 {
			continue
		}
		rho := must(DensityPt(&f, a[1], a[2], phase(a[3])))
		got, slope := pressureSlope(&f, a[2], rho)
		requireFluid(t, math.Abs(got-a[1]) <= 1e-9*a[1] && slope > 0)
		checked++
	}
	requireFluid(t, checked == 42)
}

// Given a subcritical pressure between spinodals, phases select ordered stable roots.
func TestDensityPtTwoRootsAndLeastGibbsEnergy(t *testing.T) {
	f := fluidData[float64](2)
	tt := 0.7 * f.TCrit
	var p float64
	for _, a := range valueRows("density_pt") {
		if a[0] == 2 && math.Abs(a[2]-tt) < 1e-6*tt {
			p = a[1]
			break
		}
	}
	requireFluid(t, p > 0)
	var extrema []float64
	prev := 1.0
	for i := 1; i <= 1024; i++ {
		pressure, slope := pressureSlope(&f, tt, f.RhoMax*float64(i)/1024)
		if prev*slope < 0 {
			extrema = append(extrema, pressure)
		}
		prev = slope
	}
	requireFluid(t, len(extrema) == 2 && extrema[1] < p && p < extrema[0])
	l, v, s := must(DensityPt(&f, p, tt, PhaseLiquid)), must(DensityPt(&f, p, tt, PhaseVapor)), must(DensityPt(&f, p, tt, PhaseStable))
	want := v
	if gibbs(&f, tt, l) < gibbs(&f, tt, v) {
		want = l
	}
	requireFluid(t, l > v && s == want)
	for _, rho := range []float64{l, v} {
		got, slope := pressureSlope(&f, tt, rho)
		requireFluid(t, math.Abs(got-p) <= 1e-9*p && slope > 0)
	}
}

// Given an unreachable pressure or invalid arguments, return the documented error.
func TestDensityPtNoRootAndInputChecks(t *testing.T) {
	f := fluidData[float64](1)
	_, err := DensityPt(&f, 1e12, 0.7*f.TCrit, PhaseStable)
	requireFluid(t, errorMatches("NoValue", err))
	for _, b := range []float64{0, -1, math.NaN(), math.Inf(1)} {
		_, err = DensityPt(&f, b, -1, PhaseStable)
		requireFluid(t, errorMatches("InvalidInput:p", err))
		_, err = DensityPt(&f, 1, b, PhaseStable)
		requireFluid(t, errorMatches("InvalidInput:t", err))
	}
	f.TRed = 0
	_, err = DensityPt(&f, 0, -1, PhaseStable)
	requireFluid(t, errorMatches("InvalidInput:t_red", err))
}

func TestSpinodalDensitiesOrderAndInputs(t *testing.T) {
	f := fluidData[float64](2)
	s, err := SpinodalDensities(&f, 0.7*f.TCrit)
	requireFluid(t, err == nil && s[0] < s[1])
	for _, rho := range s {
		_, slope := pressureSlope(&f, 0.7*f.TCrit, rho)
		requireFluid(t, math.Abs(slope) < 1e-6)
	}
	_, err = SpinodalDensities(&f, -1)
	requireFluid(t, errorMatches("InvalidInput:t", err))
}
