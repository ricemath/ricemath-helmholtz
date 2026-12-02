package helmholtz

import (
	"math"
	"testing"
)

func saturationReplay[T Float](t *testing.T) {
	r := replay[T](t, "saturation_p", func(a []T) (T, error) {
		f := fluidData[T](float64(a[0]))
		s, err := NewSaturationP(&f, a[1], a[2], a[3], a[4])
		return [3]T{s.T, s.RhoL, s.RhoV}[index(float64(a[5]))], err
	})
	t.Logf("saturation_p: %+v", r)
	requireFluid(t, [3]int{r.Rows, r.ErrorRows, r.XRows} == [3]int{28, 4, 24})
}

func TestNewSaturationPReplay(t *testing.T) {
	saturationReplay[float64](t)
	saturationReplay[float32](t)
}

// Given each value case, when solved, then both pressures and chemical potentials agree.
func TestNewSaturationPPhaseEquilibriumAndIterationBounds(t *testing.T) {
	cases := 0
	for _, a := range valueRows("saturation_p") {
		if a[5] != 0 {
			continue
		}
		f := fluidData[float64](a[0])
		s := must(NewSaturationP(&f, a[1], a[2], a[3], a[4]))
		requireFluid(t, s.Iterations >= 1 && s.Iterations <= 100)
		requireFluid(t, s.T > 0 && s.T < f.TCrit && s.RhoL > s.RhoV && s.RhoV > 0)
		var k [2]float64
		for i, rho := range []float64{s.RhoL, s.RhoV} {
			delta := rho / f.RhoRed
			r := must(Alphar(&f.Residual, delta, f.TRed/s.T))
			p := rho * f.R * s.T * (1 + delta*r.AD)
			requireFluid(t, math.Abs(p/a[1]-1) <= 1e-8)
			k[i] = delta*r.AD + r.A + math.Log(delta)
		}
		requireFluid(t, math.Abs(k[0]-k[1]) <= 1e-8)
		cases++
	}
	requireFluid(t, cases == 8)
}

// Given invalid starts, when checked, then the first bad argument is named.
func TestNewSaturationPInputChecksInSignatureOrder(t *testing.T) {
	f := fluidData[float64](2)
	p, tt, rl, rv := f.PCrit*0.5, f.TCrit*0.7, f.RhoCrit*2, f.RhoCrit*0.1
	bads := []float64{0, -1, math.NaN(), math.Inf(1)}
	for name, c := range map[string]struct {
		extra []float64
		call  func(b float64) error
	}{
		"p":      {[]float64{f.PCrit}, func(b float64) error { _, err := NewSaturationP(&f, b, tt, rl, rv); return err }},
		"t0":     {[]float64{f.TCrit}, func(b float64) error { _, err := NewSaturationP(&f, p, b, rl, rv); return err }},
		"rho_l0": {nil, func(b float64) error { _, err := NewSaturationP(&f, p, tt, b, rv); return err }},
		"rho_v0": {[]float64{rl, rl * 2}, func(b float64) error { _, err := NewSaturationP(&f, p, tt, rl, b); return err }},
	} {
		for _, b := range append(append([]float64{}, bads...), c.extra...) {
			requireFluid(t, errorMatches("InvalidInput:"+name, c.call(b)))
		}
	}
}

// Given several invalid inputs, when checked, then signature order takes precedence.
func TestNewSaturationPFirstInvalidInputIsReported(t *testing.T) {
	f := fluidData[float64](2)
	p, tt := f.PCrit*0.5, f.TCrit*0.7
	bad := f
	bad.R = 0
	type in struct {
		f         *Fluid[float64]
		p, t0, rl float64
	}
	for name, c := range map[string]in{"r": {&bad, 0, 0, 0}, "p": {&f, 0, 0, 0}, "t0": {&f, p, 0, 0}, "rho_l0": {&f, p, tt, 0}} {
		_, err := NewSaturationP(c.f, c.p, c.t0, c.rl, 0)
		requireFluid(t, errorMatches("InvalidInput:"+name, err))
	}
}

func TestDeterminantWithZeroDiagonalAndSingularMatrix(t *testing.T) {
	requireFluid(t, math.Float64bits(det3([3][3]float64{{0, 2, 3}, {4, 0, 6}, {7, 8, 0}})) == math.Float64bits(180))
	requireFluid(t, math.Float32bits(det3([3][3]float32{{1, 2, 3}, {2, 4, 6}, {3, 6, 9}})) == 0)
}

func TestStepHalvingPreservesTheDomain(t *testing.T) {
	next, e, err := haltStep([3]float64{0.5, 3, 1}, [3]float64{0, -3, 1}, 1)
	requireFluid(t, err == nil && next == [3]float64{0.5, 2.25, 1.25} && e == 1.0/3.0)
	_, _, err = haltStep([3]float32{0.5, 3, 1}, [3]float32{float32(math.NaN()), 0, 0}, 1)
	requireFluid(t, errorMatches("NoConvergence", err))
}

func TestAncillaryTemperatureInvertsPressureAndFromAncillary(t *testing.T) {
	terms := []AncillaryTerm[float64]{{-4, 1}}
	p := must(AncillaryPressure(terms, 400, 1e6, 300))
	requireFluid(t, math.Abs(must(AncillaryTemperature(terms, 400, 1e6, 200, p))-300) < 1e-10)
	_, err := AncillaryTemperature(terms, 400, 1e6, 200, 1e-300)
	requireFluid(t, errorMatches("NoValue", err))
	_, err = AncillaryTemperature(terms, 400, 1e6, 200, 1e6)
	requireFluid(t, errorMatches("InvalidInput:p", err))
	f := fluidData[float64](2)
	_, err = SaturationPFromAncillary(&f, []AncillaryTerm[float64]{{math.NaN(), 1}}, nil, nil, 1, 1)
	requireFluid(t, errorMatches("InvalidInput:n", err))
}
