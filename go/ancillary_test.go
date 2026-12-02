package helmholtz

import (
	"fmt"
	"math"
	"strings"
	"testing"
)

func ancillaryCalls[T Float]() map[string]func([]AncillaryTerm[T], T, T, T) (T, error) {
	return map[string]func([]AncillaryTerm[T], T, T, T) (T, error){
		"ancillary_pressure": AncillaryPressure[T], "ancillary_liquid_density": AncillaryLiquidDensity[T], "ancillary_vapor_density": AncillaryVaporDensity[T],
		"ancillary_pressure_dt": AncillaryPressureDt[T], "ancillary_liquid_density_dt": AncillaryLiquidDensityDt[T], "ancillary_vapor_density_dt": AncillaryVaporDensityDt[T],
		"surface_tension":    func(s []AncillaryTerm[T], tc, _, temp T) (T, error) { return SurfaceTension(s, tc, temp) },
		"surface_tension_dt": func(s []AncillaryTerm[T], tc, _, temp T) (T, error) { return SurfaceTensionDt(s, tc, temp) },
	}
}

func ancillaryReplay[T Float](t *testing.T) {
	for name, call := range ancillaryCalls[T]() {
		path := "../tests/fixtures/" + fileOf[T]()
		want := 11
		if name == "surface_tension" || name == "surface_tension_dt" || name[len(name)-3:] == "_dt" {
			path = "../tests/data/ancillary_slopes.tsv"
			if is32[T]() {
				path = "../tests/data/ancillary_slopes_f32.tsv"
			}
			want = 0
		}
		report := replayFile(t, path, name, func(a []T) (T, error) { return call(slopeTerms[T](float64(a[0])), a[1], a[2], a[3]) })
		t.Logf("%s: %+v", name, report)
		requireFluid(t, !(want != 0 && (report.Rows != want || report.ErrorRows != 3 || report.XRows != 8)))
		requireFluid(t, !(want == 0 && report.Rows < 40))
	}
}
func TestAncillaryReplayF64(t *testing.T) { ancillaryReplay[float64](t) }
func TestAncillaryReplayF32(t *testing.T) { ancillaryReplay[float32](t) }
func slopeTerms[T Float](code float64) []AncillaryTerm[T] {
	if code <= 3 {
		return ancillarySet[T](code)
	}
	switch code {
	case 4:
		return []AncillaryTerm[T]{{T(0.125), T(1.25)}, {T(-0.03125), T(2.5)}}
	case 5:
		return []AncillaryTerm[T]{{T(0.25), T(0.75)}}
	case 6:
		return []AncillaryTerm[T]{{T(math.NaN()), 0}}
	case 7:
		return []AncillaryTerm[T]{{1, 0}}
	default:
		return nil
	}
}

func TestAncillaryCriticalAndLinear(t *testing.T) {
	terms := []AncillaryTerm[float64]{{1.5, 1.25}, {-0.4, 2.5}}
	for _, f := range []func([]AncillaryTerm[float64], float64, float64, float64) (float64, error){AncillaryPressure[float64], AncillaryLiquidDensity[float64], AncillaryVaporDensity[float64]} {
		got, err := f(terms, 400, 5000, 400)
		requireFluid(t, !(err != nil || got != 5000))
	}
	s, err := sumOfPowers(terms, 4, 2, "p_crit", 4, false)
	requireFluid(t, !(err != nil || math.Float64bits(s) != 0))
	got, err := AncillaryLiquidDensity([]AncillaryTerm[float64]{{1, 1}}, 400, 5000, 300)
	want := 5000 * (2.0 - 300.0/400)
	requireFluid(t, !(err != nil || math.Abs(got-want) > 4*float64(epsilon[float64]())*(1+math.Abs(want))))
}

func TestAncillaryInputChecks(t *testing.T) {
	for _, c := range []struct {
		want string
		call func() (float64, error)
	}{
		{"InvalidInput:t", func() (float64, error) { return AncillaryPressure([]AncillaryTerm[float64]{{1, 0}}, 400, 1e6, 300) }},
		{"InvalidInput:n", func() (float64, error) {
			return AncillaryLiquidDensity([]AncillaryTerm[float64]{{math.NaN(), 1}}, 400, 5000, 300)
		}},
		{"InvalidInput:t", func() (float64, error) {
			return AncillaryVaporDensity([]AncillaryTerm[float64]{{1, 1}}, 400, 5000, 401)
		}},
		{"InvalidInput:p_crit", func() (float64, error) { return AncillaryPressure[float64](nil, 400, 0, 300) }},
		{"InvalidInput:rho_crit", func() (float64, error) { return AncillaryLiquidDensity[float64](nil, 400, -1, 300) }},
		{"InvalidInput:rho_crit", func() (float64, error) { return AncillaryVaporDensity[float64](nil, 400, -1, 300) }},
		{"InvalidInput:n", func() (float64, error) { return AncillaryPressure([]AncillaryTerm[float64]{{math.NaN(), 0}}, 0, 0, 0) }},
	} {
		_, err := c.call()
		requireFluid(t, errorMatches(c.want, err))
	}
}

func TestAncillarySlopesProperties(t *testing.T) {
	calls := ancillaryCalls[float64]()
	for code := 1; code <= 5; code++ {
		terms := slopeTerms[float64](float64(code))
		for _, temp := range []float64{120, 250, 396} {
			for _, name := range []string{"surface_tension", "ancillary_pressure", "ancillary_liquid_density", "ancillary_vapor_density"} {
				h := temp * 1e-5
				plus, e1 := calls[name](terms, 400, 5000, temp+h)
				minus, e2 := calls[name](terms, 400, 5000, temp-h)
				slope, e3 := calls[name+"_dt"](terms, 400, 5000, temp)
				requireFluid(t, !(e1 != nil || e2 != nil || e3 != nil || math.Abs((plus-minus)/(2*h)-slope) > 1e-6*math.Max(math.Abs(slope), 1e-12)))
			}
		}
		got, err := SurfaceTension(terms, 400, 400)
		requireFluid(t, !(err != nil || math.Float64bits(got) != 0))
	}
	terms := slopeTerms[float64](5)
	slope, err := SurfaceTensionDt(terms, 400, 300)
	requireFluid(t, !(err != nil || math.Abs(slope-(-0.25*0.75*math.Pow(0.25, -0.25)/400)) >= 1e-18))
	_, err = SurfaceTensionDt(terms, 400, 400)
	ancillaryCheck(t, !(!errorMatches("NoValue", err)), err)
}

type replayCapture struct{ messages []string }

func (c *replayCapture) Errorf(format string, args ...any) {
	c.messages = append(c.messages, fmt.Sprintf(format, args...))
}

func TestReplayGuard(t *testing.T) {
	for _, factor := range []float64{1 + 1e-6, 1 + 0x1p-40} {
		c := new(replayCapture)
		replayFile(c, "../tests/fixtures/values.tsv", "ancillary_pressure", func(a []float64) (float64, error) {
			v, e := AncillaryPressure(ancillarySet[float64](a[0]), a[1], a[2], a[3])
			return v * factor, e
		})
		requireFluid(t, len(c.messages) == 1 && strings.HasPrefix(c.messages[0]), c.messages)
	}
	c := new(replayCapture)
	replayFile(c, "../tests/fixtures/values.tsv", "missing", func([]float64) (float64, error) { t.Fatal("called without row"); return 0, nil })
	requireFluid(t, len(c.messages) == 1 && strings.Contains(c.messages[0]), c.messages)
	f := fluidData[float64](2)
	requireFluid(t, phase(2) == PhaseStable && len(idealData[float64](2).Power) == 3 && len(powerSet[float64](3)) == 3 && len(gaussSet[float64](1)) == 2 && len(nonanalyticSet[float64](2)) == 1 && len(ancillarySet[float64](1)) == 4 && f.Check() == nil && len(f.Residual.Nonanalytic) == 1)
}
