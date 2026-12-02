package helmholtz

import (
	"errors"
	"math"
	"testing"

	"github.com/ricemath/ricemath-helmholtz-rust/go/internal/fixture"
)

func stateReplay[T Float](t *testing.T) {
	one := func(a []T) (T, error) {
		f := fluidData[T](float64(a[0]))
		s, err := NewState(&f, a[1], a[2])
		return s.ToArray()[index(float64(a[3]))], err
	}
	strictStateErrors(t, "../tests/fixtures/"+fileOf[T](), "state", one)
	r := replay[T](t, "state", one)
	t.Logf("state: %+v", r)
	requireFluid(t, r.Rows == 940 && r.ErrorRows == 17 && r.XRows == 923)
	suffix := ".tsv"
	if is32[T]() {
		suffix = "_f32.tsv"
	}
	derived := func(a []T) (T, error) {
		f := fluidData[T](float64(a[0]))
		d, err := NewStateDerived(&f, a[1], a[2])
		return d.ToArray()[index(float64(a[3]))], err
	}
	path := "../tests/data/state_derived" + suffix
	strictStateErrors(t, path, "state_derived", derived)
	r = replayFile(t, path, "state_derived", derived)
	t.Logf("state_derived: %+v", r)
	requireFluid(t, r.Rows == 429 && r.ErrorRows == 3)
}

// Given both precisions, when replayed, then all state and response rows meet O, X and P bounds.
func TestNewStateReplay(t *testing.T) {
	stateReplay[float64](t)
	stateReplay[float32](t)
}

func stateClose(t *testing.T, a, b, tolerance float64) {
	t.Helper()
	if !(math.Abs(a-b) <= tolerance*math.Max(math.Abs(a), math.Abs(b))) {
		t.Fatalf("got %g want %g tolerance %g", a, b, tolerance)
	}
}

// Given stable states, when evaluated, then energy identities, heat capacities and pressure derivatives agree.
func TestNewStateIdentitiesAndPressureDifferences(t *testing.T) {
	for _, code := range []float64{1, 2} {
		f := fluidData[float64](code)
		for _, pair := range [][2]float64{{0.8, 0.02}, {0.8, 2}, {1.5, 1}} {
			temp, rho := pair[0]*f.TCrit, pair[1]*f.RhoCrit
			s := must(NewState(&f, temp, rho))
			requireFluid(t, math.Abs(s.H-(s.U+s.P/rho)) <= 64*epsilon[float64]()*math.Max(math.Abs(s.H), math.Max(math.Abs(s.U), math.Abs(s.P/rho))))
			requireFluid(t, math.Abs(s.G-(s.H-temp*s.S)) <= 64*epsilon[float64]()*math.Max(math.Abs(s.G), math.Max(math.Abs(s.H), math.Abs(temp*s.S))))
			requireFluid(t, s.Cp >= s.Cv)
			dr, dt := 1e-6*rho, 1e-6*temp
			pr := (must(NewState(&f, temp, rho+dr)).P - must(NewState(&f, temp, rho-dr)).P) / (2 * dr)
			pt := (must(NewState(&f, temp+dt, rho)).P - must(NewState(&f, temp-dt, rho)).P) / (2 * dt)
			stateClose(t, pr, s.DpDrho, 1e-6)
			stateClose(t, pt, s.DpDt, 1e-6)
		}
	}
}

// Given dilute states, when evaluated, then gas limits and response identities hold.
func TestNewStateDerivedDiluteLimits(t *testing.T) {
	for _, code := range []float64{1, 2} {
		f := fluidData[float64](code)
		for _, tr := range []float64{0.8, 1, 1.5} {
			s := must(NewState(&f, tr*f.TCrit, 1e-4*f.RhoCrit))
			requireFluid(t, math.Abs(s.LnPhi) < 1e-3 && math.Abs(s.Z-1) < 1e-3)
		}
		temp, rho := 0.8*f.TCrit, 1e-6*f.RhoCrit
		d := must(NewStateDerived(&f, temp, rho))
		requireFluid(t, math.Abs(d.KappaT*rho*f.R*temp-1) < 1e-5 && math.Abs(d.AlphaP*temp-1) < 1e-5)
		stateClose(t, d.KappaT/d.KappaS, d.Gamma, 1e-10)
	}
}

// Given invalid or unstable states, when constructed, then both APIs report the first input or NoValue.
func TestNewStateDerivedInputChecksAndInstability(t *testing.T) {
	f := fluidData[float64](1)
	for _, call := range []func(*Fluid[float64], float64, float64) error{
		func(f *Fluid[float64], temp, rho float64) error { _, e := NewState(f, temp, rho); return e },
		func(f *Fluid[float64], temp, rho float64) error { _, e := NewStateDerived(f, temp, rho); return e },
	} {
		requireFluid(t, errors.Is(call(&f, 0.8*f.TCrit, f.RhoCrit), ErrNoValue))
		for _, bad := range []float64{0, -1, math.NaN(), math.Inf(1)} {
			for _, c := range []struct {
				temp, rho float64
				name      string
			}{{bad, 0, "t"}, {f.TCrit, bad, "rho"}} {
				var e *InvalidInputError
				requireFluid(t, errors.As(call(&f, c.temp, c.rho), &e) && e.Name == c.name)
			}
		}
		bad := f
		bad.R = 0
		requireFluid(t, errorMatches("InvalidInput:r", call(&bad, 0, 0)))
	}
}

// The shared replay helper groups solver failures; this row also verifies their exact kinds.
func strictStateErrors[T Float](t *testing.T, path, name string, call func([]T) (T, error)) {
	t.Helper()
	for _, r := range must(fixture.Read(path)).Rows {
		if r[0] != name || r[8] == "-" {
			continue
		}
		args := make([]T, 0, 7)
		for _, v := range r[1:8] {
			if v != "-" {
				args = append(args, T(number(v)))
			}
		}
		_, err := call(args)
		switch r[8] {
		case "NoValue":
			requireFluid(t, errors.Is(err, ErrNoValue))
		case "NoConvergence":
			requireFluid(t, errors.Is(err, ErrNoConvergence))
		default:
			requireFluid(t, errorMatches(r[8], err))
		}
	}
}
