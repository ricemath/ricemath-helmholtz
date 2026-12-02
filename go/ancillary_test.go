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
		ancillaryCheck(t, !(want != 0 && (report.Rows != want || report.ErrorRows != 3 || report.XRows != 8)), "counts: %+v", report)
		ancillaryCheck(t, !(want == 0 && report.Rows < 40), "slopes count: %+v", report)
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
		ancillaryCheck(t, !(err != nil || got != 5000), "critical: %g %v", got, err)
	}
	s, err := sumOfPowers(terms, 4, 2, "p_crit", 4, false)
	ancillaryCheck(t, !(err != nil || math.Float64bits(s) != 0), "sum: %g %v", s, err)
	got, err := AncillaryLiquidDensity([]AncillaryTerm[float64]{{1, 1}}, 400, 5000, 300)
	want := 5000 * (2.0 - 300.0/400)
	ancillaryCheck(t, !(err != nil || math.Abs(got-want) > 4*float64(epsilon[float64]())*(1+math.Abs(want))), "linear: %g %v", got, err)
}

func TestAncillaryInputChecks(t *testing.T) {
	for name, f := range ancillaryCalls[float64]() {
		for _, c := range []struct {
			terms        []AncillaryTerm[float64]
			tc, xc, temp float64
			want         string
		}{
			{[]AncillaryTerm[float64]{{math.NaN(), 0}}, 0, 0, 0, "InvalidInput:n"},
			{[]AncillaryTerm[float64]{{1, 0}}, 400, 5000, 300, "InvalidInput:t"},
			{nil, 0, 0, 0, "InvalidInput:t_crit"},
			{nil, 400, 5000, 401, "InvalidInput:t"},
		} {
			_, err := f(c.terms, c.tc, c.xc, c.temp)
			ancillaryCheck(t, !(!errorMatches(c.want, err)), "%s: want %s got %v", name, c.want, err)
		}
	}
	for _, c := range []struct {
		f    func([]AncillaryTerm[float64], float64, float64, float64) (float64, error)
		want string
	}{
		{AncillaryPressure[float64], "InvalidInput:p_crit"}, {AncillaryLiquidDensity[float64], "InvalidInput:rho_crit"}, {AncillaryVaporDensity[float64], "InvalidInput:rho_crit"},
	} {
		_, err := c.f(nil, 400, -1, 300)
		ancillaryCheck(t, !(!errorMatches(c.want, err)), err)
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
				ancillaryCheck(t, !(e1 != nil || e2 != nil || e3 != nil || math.Abs((plus-minus)/(2*h)-slope) > 1e-6*math.Max(math.Abs(slope), 1e-12)), "%s central difference", name)
			}
		}
		got, err := SurfaceTension(terms, 400, 400)
		ancillaryCheck(t, !(err != nil || math.Float64bits(got) != 0), "surface critical %g %v", got, err)
	}
	terms := slopeTerms[float64](5)
	slope, err := SurfaceTensionDt(terms, 400, 300)
	ancillaryCheck(t, !(err != nil || math.Abs(slope-(-0.25*0.75*math.Pow(0.25, -0.25)/400)) >= 1e-18), "fractional slope", slope, err)
	_, err = SurfaceTensionDt(terms, 400, 400)
	ancillaryCheck(t, !(!errorMatches("NoValue", err)), err)
}

func ancillaryCheck(t *testing.T, ok bool, args ...any) {
	t.Helper()
	if !ok {
		t.Error(args...)
	}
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
		ancillaryCheck(t, len(c.messages) == 1 && strings.HasPrefix(c.messages[0], "failed rows"), c.messages)
	}
	c := new(replayCapture)
	replayFile(c, "../tests/fixtures/values.tsv", "missing", func([]float64) (float64, error) { t.Fatal("called without row"); return 0, nil })
	ancillaryCheck(t, len(c.messages) == 1 && strings.Contains(c.messages[0], "no rows"), c.messages)
	f := fluidData[float64](2)
	ancillaryCheck(t, phase(2) == PhaseStable && len(idealData[float64](2).Power) == 3 && len(powerSet[float64](3)) == 3 && len(gaussSet[float64](1)) == 2 && len(nonanalyticSet[float64](2)) == 1 && len(ancillarySet[float64](1)) == 4 && f.Check() == nil && len(f.Residual.Nonanalytic) == 1, "case readers")
}
