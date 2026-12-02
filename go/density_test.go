package helmholtz

import (
	"math"
	"testing"
)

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
	_, err = SpinodalDensities(&f, -1)
	requireFluid(t, errorMatches("InvalidInput:t", err))
}
