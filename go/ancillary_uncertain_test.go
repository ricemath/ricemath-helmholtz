package helmholtz

import (
	"errors"
	"math"
	"os"
	"strings"
	"testing"
)

var ancTerms = []AncillaryTerm[float64]{{N: -4, T: 1.5}, {N: 1.25, T: 2.5}, {N: 0.75, T: 1.75}}

const (
	ancTc = 250.0
	ancXc = 2.0e6
)

type ancCase struct {
	name  string
	plain func(t float64) (float64, error)
	u     func(t Measured) (Uncertain, error)
	prop  func(t, s []float64, c [][]float64) (Propagated, error)
}

func ancCases(terms []AncillaryTerm[float64]) []ancCase {
	return []ancCase{
		{
			"ancillary_pressure",
			func(t float64) (float64, error) { return AncillaryPressure(terms, ancTc, ancXc, t) },
			func(t Measured) (Uncertain, error) { return AncillaryPressureU(terms, ancTc, ancXc, t) },
			func(t, s []float64, c [][]float64) (Propagated, error) {
				return AncillaryPressurePropagate(terms, ancTc, ancXc, t, s, c)
			},
		},
		{
			"ancillary_pressure_dt",
			func(t float64) (float64, error) { return AncillaryPressureDt(terms, ancTc, ancXc, t) },
			func(t Measured) (Uncertain, error) { return AncillaryPressureDtU(terms, ancTc, ancXc, t) },
			func(t, s []float64, c [][]float64) (Propagated, error) {
				return AncillaryPressureDtPropagate(terms, ancTc, ancXc, t, s, c)
			},
		},
		{
			"ancillary_liquid_density",
			func(t float64) (float64, error) { return AncillaryLiquidDensity(terms, ancTc, ancXc, t) },
			func(t Measured) (Uncertain, error) { return AncillaryLiquidDensityU(terms, ancTc, ancXc, t) },
			func(t, s []float64, c [][]float64) (Propagated, error) {
				return AncillaryLiquidDensityPropagate(terms, ancTc, ancXc, t, s, c)
			},
		},
		{
			"ancillary_liquid_density_dt",
			func(t float64) (float64, error) { return AncillaryLiquidDensityDt(terms, ancTc, ancXc, t) },
			func(t Measured) (Uncertain, error) { return AncillaryLiquidDensityDtU(terms, ancTc, ancXc, t) },
			func(t, s []float64, c [][]float64) (Propagated, error) {
				return AncillaryLiquidDensityDtPropagate(terms, ancTc, ancXc, t, s, c)
			},
		},
		{
			"ancillary_vapor_density",
			func(t float64) (float64, error) { return AncillaryVaporDensity(terms, ancTc, ancXc, t) },
			func(t Measured) (Uncertain, error) { return AncillaryVaporDensityU(terms, ancTc, ancXc, t) },
			func(t, s []float64, c [][]float64) (Propagated, error) {
				return AncillaryVaporDensityPropagate(terms, ancTc, ancXc, t, s, c)
			},
		},
		{
			"ancillary_vapor_density_dt",
			func(t float64) (float64, error) { return AncillaryVaporDensityDt(terms, ancTc, ancXc, t) },
			func(t Measured) (Uncertain, error) { return AncillaryVaporDensityDtU(terms, ancTc, ancXc, t) },
			func(t, s []float64, c [][]float64) (Propagated, error) {
				return AncillaryVaporDensityDtPropagate(terms, ancTc, ancXc, t, s, c)
			},
		},
		{
			"surface_tension",
			func(t float64) (float64, error) { return SurfaceTension(terms, ancTc, t) },
			func(t Measured) (Uncertain, error) { return SurfaceTensionU(terms, ancTc, t) },
			func(t, s []float64, c [][]float64) (Propagated, error) {
				return SurfaceTensionPropagate(terms, ancTc, t, s, c)
			},
		},
		{
			"surface_tension_dt",
			func(t float64) (float64, error) { return SurfaceTensionDt(terms, ancTc, t) },
			func(t Measured) (Uncertain, error) { return SurfaceTensionDtU(terms, ancTc, t) },
			func(t, s []float64, c [][]float64) (Propagated, error) {
				return SurfaceTensionDtPropagate(terms, ancTc, t, s, c)
			},
		},
	}
}

func ancByName(t *testing.T, name string) ancCase {
	for _, c := range ancCases(ancTerms) {
		if c.name == name {
			return c
		}
	}
	t.Fatalf("unknown function %s", name)
	return ancCase{}
}

// Replays the rows anc of tests/data/uncertain_reference.tsv (the table is read in place).
func TestAncillaryUncertainReplay(t *testing.T) {
	data, err := os.ReadFile(repoPath(t, "tests/data/uncertain_reference.tsv"))
	if err != nil {
		t.Fatal(err)
	}
	rows := 0
	for _, line := range strings.Split(string(data), "\n") {
		if !strings.HasPrefix(line, "anc\t") {
			continue
		}
		f := strings.Split(line, "\t")
		tv, u, g, want := number(f[2]), number(f[3]), number(f[4]), number(f[5])
		c := ancByName(t, f[1])
		r, err := c.u(Measured{Value: tv, StdDev: u})
		if err != nil || math.Abs(r.StdDev-want) > 1e-9*math.Abs(want) {
			t.Fatalf("%s: U got %v %v", line, r, err)
		}
		p, err := c.prop([]float64{tv}, []float64{u}, nil)
		if err != nil || math.Abs(p.Gradient[0]-g) > 1e-9*math.Abs(g) {
			t.Fatalf("%s: gradient %v %v", line, p.Gradient, err)
		}
		if math.Abs(p.Output.StdDev-want) > 1e-9*math.Abs(want) {
			t.Fatalf("%s: propagate std_dev %v", line, p.Output.StdDev)
		}
		plain, perr := c.plain(tv)
		if perr != nil {
			t.Fatalf("%s: plain: %v", line, perr)
		}
		if math.Float64bits(r.Value) != math.Float64bits(plain) || math.Float64bits(p.Output.Value) != math.Float64bits(plain) {
			t.Fatalf("%s: nominal bits differ", line)
		}
		rows++
	}
	if rows != 48 {
		t.Fatalf("rows = %d", rows)
	}
}

func TestAncillaryUncertainExactMixedAndIdentity(t *testing.T) {
	for _, c := range ancCases(ancTerms) {
		for _, tv := range []float64{50, 123.456, 200, 249} {
			r, err := c.u(Exact(tv))
			if err != nil || r.StdDev != 0 || r.Warning != nil {
				t.Fatalf("%s exact: %v %v", c.name, r, err)
			}
			a, err := c.u(Measured{Value: tv, StdDev: 0.25})
			if err != nil || !(a.StdDev > 0) {
				t.Fatalf("%s: %v %v", c.name, a, err)
			}
			b, err := c.prop([]float64{tv}, []float64{0.25}, [][]float64{{1}})
			if err != nil || b.Output.StdDev != a.StdDev || len(b.Gradient) != 1 {
				t.Fatalf("%s identity: %v %v", c.name, b, err)
			}
		}
	}
}

func TestAncillaryUncertainDiagnostics(t *testing.T) {
	p := ancByName(t, "ancillary_pressure")
	r, err := p.u(Measured{Value: 249, StdDev: 1})
	if err != nil || r.Warning == nil || r.Warning.Kind != WarningNearLimit || r.Warning.Input != "t" {
		t.Fatalf("upper warning: %v %v", r, err)
	}
	if r, err = p.u(Measured{Value: 1.5, StdDev: 1}); err != nil || r.Warning == nil {
		t.Fatalf("lower warning: %v %v", r, err)
	}
	if r, err = p.u(Measured{Value: 200, StdDev: 1}); err != nil || r.Warning != nil {
		t.Fatalf("no warning expected: %v %v", r, err)
	}
	// a nominal value outside the range is the plain error
	_, err = p.u(Measured{Value: 251, StdDev: 0.1})
	var in *InvalidInputError
	if !errors.As(err, &in) {
		t.Fatalf("want InvalidInputError, got %v", err)
	}
	for _, bad := range []float64{-1, math.NaN(), math.Inf(1)} {
		var se *StdDevError
		if _, err := p.u(Measured{Value: 200, StdDev: bad}); !errors.As(err, &se) || se.Input != "t" {
			t.Fatalf("std_dev %v: %v", bad, err)
		}
	}
	var ce *CorrelationError
	if _, err := p.prop([]float64{200}, []float64{1}, [][]float64{{2}}); !errors.As(err, &ce) {
		t.Fatalf("want CorrelationError, got %v", err)
	}
	if _, err := p.prop([]float64{200, 1}, []float64{1}, nil); !errors.As(err, &in) {
		t.Fatalf("want InvalidInputError for slice length, got %v", err)
	}
}

func TestAncillaryUncertainSlopeUnavailable(t *testing.T) {
	// the slope is infinite at t_crit for an exponent below 1
	terms := []AncillaryTerm[float64]{{N: 1, T: 0.5}}
	liq := ancCases(terms)[2]
	var ue *UnavailableError
	if r, err := liq.u(Exact(ancTc)); err != nil || r.StdDev != 0 {
		t.Fatalf("exact at t_crit: %v %v", r, err)
	}
	if _, err := liq.u(Measured{Value: ancTc, StdDev: 0.1}); !errors.As(err, &ue) || !errors.Is(err, ErrNoValue) {
		t.Fatalf("want UnavailableError, got %v", err)
	}
	if _, err := liq.prop([]float64{ancTc}, []float64{0}, nil); !errors.As(err, &ue) {
		t.Fatalf("propagate exact at t_crit: %v", err)
	}
	if r, err := liq.u(Measured{Value: 249.9, StdDev: 0.06}); err != nil || math.IsInf(r.StdDev, 0) || r.Warning == nil {
		t.Fatalf("inside the range: %v %v", r, err)
	}
	// plain input errors pass through unchanged
	_, perr := AncillaryPressure([]AncillaryTerm[float64]{{N: math.NaN(), T: 1}}, ancTc, ancXc, 200)
	_, uerr := AncillaryPressureU([]AncillaryTerm[float64]{{N: math.NaN(), T: 1}}, ancTc, ancXc, Exact(200))
	if perr == nil || uerr == nil || perr.Error() != uerr.Error() {
		t.Fatalf("plain %v, U %v", perr, uerr)
	}
}

func TestAncillaryUncertainTemperatureCorrelationDoesNotChangeOneInput(t *testing.T) {
	c := ancByName(t, "surface_tension")
	a, err1 := c.prop([]float64{200}, []float64{0.5}, nil)
	b, err2 := c.prop([]float64{200}, []float64{0.5}, [][]float64{{1}})
	if err1 != nil || err2 != nil || a.Output.StdDev != b.Output.StdDev {
		t.Fatalf("%v %v", err1, err2)
	}
}
