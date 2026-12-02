package helmholtz

import (
	"errors"
	"math"
	"testing"

	"github.com/ricemath/ricemath-helmholtz-rust/go/internal/fixture"
)

func saturationTReplay[T Float](t *testing.T) {
	one := func(a []T) (T, error) {
		f := fluidData[T](float64(a[0]))
		s, err := SaturationT(&f, a[1], a[2], a[3])
		return [3]T{s.P, s.RhoL, s.RhoV}[index(float64(a[4]))], err
	}
	strictStateErrors(t, "../tests/fixtures/"+fileOf[T](), "saturation_t", one)
	r := replay[T](t, "saturation_t", one)
	t.Logf("saturation_t: %+v", r)
	rows := 36
	if is32[T]() {
		rows = 35
	}
	requireFluid(t, r.Rows == rows && r.ErrorRows == 6 && r.XRows == rows-6)
	for _, name := range []string{"vaporization", "saturation_slopes"} {
		saturationPropertyReplay[T](t, name)
	}
}

func saturationPropertyReplay[T Float](t *testing.T, name string) {
	suffix := ".tsv"
	if is32[T]() {
		suffix = "_f32.tsv"
	}
	table := must(fixture.Read("../tests/data/" + name + suffix))
	report := replayReport{}
	for _, r := range table.Rows {
		f := fluidData[T](number(r[1]))
		temp, liquid, vapor := T(number(r[3])), T(number(r[4])), T(number(r[5]))
		var values []T
		var err error
		if name == "vaporization" {
			var v Vaporization[T]
			v, err = NewVaporization(&f, temp, liquid, vapor)
			values = []T{v.Dh, v.Ds, v.DpDt}
		} else {
			var s SaturationSlopes[T]
			s, err = NewSaturationSlopes(&f, temp, liquid, vapor)
			values = []T{s.DrhoLDt, s.DrhoVDt, s.DhLDt, s.DhVDt, s.CSatL, s.CSatV}
		}
		report.Rows++
		if r[7] != "-" {
			report.ErrorRows++
			requireFluid(t, errorMatches(r[7], err))
			continue
		}
		requireFluid(t, err == nil)
		got, want, bound := float64(values[index(number(r[6]))]), number(r[8]), number(r[10])*float64(epsilon[T]())*number(r[9])
		report.Worst = math.Max(report.Worst, math.Abs(got-want)/(float64(epsilon[T]())*number(r[9])))
		if !(math.Abs(got-want) <= bound) {
			t.Errorf("%s %v: got %g want %g bound %g", name, r[1:7], got, want, bound)
		}
		if name == "saturation_slopes" && !is32[T]() && r[11] != "-" {
			report.XRows++
			stateClose(t, got, number(r[11]), 1e-4)
		}
	}
	t.Logf("%s: %+v", name, report)
	wantRows := 52
	if name == "saturation_slopes" {
		wantRows = 100
	}
	requireFluid(t, report.Rows == wantRows && report.ErrorRows == 4)
}

// Given both precisions, when all saturation functions are replayed, then the reference bounds hold.
func TestSaturationReplay(t *testing.T) {
	saturationTReplay[float64](t)
	saturationTReplay[float32](t)
}

// Given two fluids below criticality, when solved, then phase pressures and Gibbs energies agree.
func TestSaturationEquilibriumAndIterationBounds(t *testing.T) {
	for _, code := range []float64{1, 2} {
		f := fluidData[float64](code)
		for _, c := range [][3]float64{{0.6, 2.5, 1e-3}, {0.9, 1.9, 0.3}} {
			temp := c[0] * f.TCrit
			s := must(SaturationT(&f, temp, c[1]*f.RhoCrit, c[2]*f.RhoCrit))
			requireFluid(t, s.Iterations >= 1 && s.Iterations <= 100 && s.RhoL > s.RhoV && s.RhoV > 0)
			l, v := must(NewState(&f, temp, s.RhoL)), must(NewState(&f, temp, s.RhoV))
			stateClose(t, l.P, v.P, 1e-8)
			stateClose(t, s.P, v.P, 1e-8)
			requireFluid(t, math.Abs((l.G-v.G)/(f.R*temp)) <= 1e-8)
		}
		_, err := SaturationT(&f, 0.9*f.TCrit, 1.0000000001*f.RhoCrit, f.RhoCrit)
		requireFluid(t, errors.Is(err, ErrNoConvergence))
	}
}

// Given invalid inputs, when each saturation API runs, then errors preserve signature order and names.
func TestNewSaturationSlopesInputErrorsPassThrough(t *testing.T) {
	f := fluidData[float64](1)
	for _, call := range []func(*Fluid[float64], float64, float64, float64) error{
		func(f *Fluid[float64], temp, l, v float64) error { _, e := SaturationT(f, temp, l, v); return e },
		func(f *Fluid[float64], temp, l, v float64) error { _, e := NewVaporization(f, temp, l, v); return e },
		func(f *Fluid[float64], temp, l, v float64) error {
			_, e := NewSaturationSlopes(f, temp, l, v)
			return e
		},
	} {
		temp, liquid := 0.9*f.TCrit, 1.9*f.RhoCrit
		for _, bad := range []float64{0, -1, math.NaN(), math.Inf(1), f.TCrit, 2 * f.TCrit} {
			requireFluid(t, errorMatches("InvalidInput:t", call(&f, bad, 0, math.NaN())))
		}
		for _, bad := range []float64{0, -1, math.NaN(), math.Inf(1)} {
			requireFluid(t, errorMatches("InvalidInput:rho_l0", call(&f, temp, bad, math.NaN())))
		}
		for _, bad := range []float64{0, -1, math.NaN(), math.Inf(1), liquid, 2 * liquid} {
			requireFluid(t, errorMatches("InvalidInput:rho_v0", call(&f, temp, liquid, bad)))
		}
		bad := f
		bad.R = 0
		requireFluid(t, errorMatches("InvalidInput:r", call(&bad, math.NaN(), liquid, 1)))
	}
}

// Given saturation states, when temperature changes, then analytic slopes and Clapeyron agree with differences.
func TestNewVaporizationAndSaturationSlopesCentralDifferences(t *testing.T) {
	f := fluidData[float64](1)
	temp, l, v := 0.8*f.TCrit, 2.1*f.RhoCrit, 0.12*f.RhoCrit
	s := must(NewSaturationSlopes(&f, temp, l, v))
	requireFluid(t, s.DrhoLDt < 0 && s.DrhoVDt > 0)
	h := 1e-4 * temp
	plus, minus := must(NewVaporization(&f, temp+h, l, v)), must(NewVaporization(&f, temp-h, l, v))
	stateClose(t, (plus.Sat.RhoL-minus.Sat.RhoL)/(2*h), s.DrhoLDt, 1e-5)
	stateClose(t, (plus.Sat.RhoV-minus.Sat.RhoV)/(2*h), s.DrhoVDt, 1e-5)
	stateClose(t, (plus.Dh-minus.Dh)/(2*h), s.DhVDt-s.DhLDt, 1e-5)
	stateClose(t, s.Vap.Dh, temp*s.Vap.Ds, 1e-8)
	stateClose(t, (plus.Sat.P-minus.Sat.P)/(2*h), s.Vap.DpDt, 1e-6)
}
