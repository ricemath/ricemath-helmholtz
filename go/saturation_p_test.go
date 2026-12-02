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

// Given invalid arguments, when checked, then the first bad one in signature order is named.
func TestNewSaturationPInputChecksInSignatureOrder(t *testing.T) {
	f := fluidData[float64](2)
	p, tt, rl, rv := f.PCrit*0.5, f.TCrit*0.7, f.RhoCrit*2, f.RhoCrit*0.1
	for _, c := range []struct {
		name string
		args [4]float64
	}{
		{"p", [4]float64{0, 0, 0, 0}}, {"p", [4]float64{f.PCrit, tt, rl, rv}}, {"p", [4]float64{math.NaN(), tt, rl, rv}},
		{"t0", [4]float64{p, 0, 0, 0}}, {"t0", [4]float64{p, f.TCrit, rl, rv}},
		{"rho_l0", [4]float64{p, tt, 0, 0}}, {"rho_v0", [4]float64{p, tt, rl, rl}}, {"rho_v0", [4]float64{p, tt, rl, -1}},
	} {
		_, err := NewSaturationP(&f, c.args[0], c.args[1], c.args[2], c.args[3])
		requireFluid(t, errorMatches("InvalidInput:"+c.name, err))
	}
}

func TestDeterminantWithZeroDiagonalAndSingularMatrix(t *testing.T) {
	requireFluid(t, math.Float64bits(det3([3][3]float64{{0, 2, 3}, {4, 0, 6}, {7, 8, 0}})) == math.Float64bits(180))
	requireFluid(t, math.Float32bits(det3([3][3]float32{{1, 2, 3}, {2, 4, 6}, {3, 6, 9}})) == 0)
}

func TestStepHalvingPreservesTheDomain(t *testing.T) {
	next, e, err := haltStep([3]float64{0.5, 3, 1}, [3]float64{0, -3, 1}, 1)
	third := 1.0 / 3.0
	requireFluid(t, err == nil && next == [3]float64{0.5, 2.25, 1.25} && e == third)
	_, _, err = haltStep([3]float32{0.5, 3, 1}, [3]float32{float32(math.NaN()), 0, 0}, 1)
	requireFluid(t, errorMatches("NoConvergence", err))
}

func TestAncillaryTemperatureInvertsPressureAndFromAncillary(t *testing.T) {
	terms := []AncillaryTerm[float64]{{-4, 1}}
	p := must(AncillaryPressure(terms, 400, 1e6, 300))
	requireFluid(t, math.Abs(must(AncillaryTemperature(terms, 400, 1e6, 200, p))-300) < 1e-10)
	_, err := AncillaryTemperature(terms, 400, 1e6, 200, 1e6)
	requireFluid(t, errorMatches("InvalidInput:p", err))
}
