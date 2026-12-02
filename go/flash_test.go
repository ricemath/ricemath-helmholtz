package helmholtz

import (
	"math"
	"testing"
)

func flashOutput[T Float](name string, a []T) (T, error) {
	f := fluidData[T](float64(a[0]))
	switch name {
	case "flash_pt":
		r, e := FlashPt(&f, a[1], a[2])
		if e != nil {
			return 0, e
		}
		stateArray := r.State.ToArray()
		out := append([]T{r.Rho, T(r.Phase)}, stateArray[:]...)
		return out[int(a[3])], nil
	case "flash_ph", "flash_ps":
		fn := FlashPh[T]
		if name == "flash_ps" {
			fn = FlashPs[T]
		}
		r, e := fn(&f, a[1], a[2], a[3], a[4])
		if e != nil {
			return 0, e
		}
		out := []T{r.T, r.Rho}
		if r.Quality != nil {
			out = append(out, *r.Quality)
		}
		return out[int(a[5])], nil
	case "flash_tq", "flash_pq":
		var r QualityFlash[T]
		var e error
		if name == "flash_tq" {
			r, e = FlashTq(&f, a[1], a[2], a[4], a[5])
		} else {
			r, e = FlashPq(&f, a[1], a[2], a[3], a[4], a[5])
		}
		if e != nil {
			return 0, e
		}
		return []T{r.T, r.P, r.RhoL, r.RhoV, r.Rho, r.U, r.H, r.S}[int(a[6])], nil
	default:
		r, e := FlashTrho(&f, a[1], a[2], a[3], a[4])
		if e != nil {
			return 0, e
		}
		out := []T{0, 0, r.State.P, r.State.U, r.State.H, r.State.S}
		if r.Kind == DensityFlashTwoPhase {
			s := r.Flash
			out = []T{1, r.Quality, s.P, s.U, s.H, s.S}
		}
		return out[int(a[5])], nil
	}
}

func flashReplays[T Float](t *testing.T) {
	paths := []struct {
		file  string
		names []string
		rows  int
	}{
		{"../tests/fixtures/" + fileOf[T](), []string{"flash_pt"}, 212},
		{"../tests/data/flash_ph", []string{"flash_ph", "flash_ps"}, 418},
		{"../tests/data/flash_quality", []string{"flash_tq", "flash_pq"}, 988},
		{"../tests/data/flash_trho", []string{"flash_trho"}, 198},
	}
	for i, p := range paths {
		if i > 0 {
			if is32[T]() {
				p.file += "_f32"
			}
			p.file += ".tsv"
		}
		if i == 3 && is32[T]() {
			p.rows = 171
		}
		count := 0
		for _, n := range p.names {
			r := replayFile[T](t, p.file, n, func(a []T) (T, error) { return flashOutput(n, a) })
			t.Logf("%s %s: %+v", p.file, n, r)
			count += r.Rows
		}
		requireFluid(t, count == p.rows)
	}
}

// Given generated references, when all six flashes run, then O/X/P bounds and named errors hold.
func TestFlashPtFlashPhFlashPsFlashTqFlashPqDensityFlashReplay(t *testing.T) {
	flashReplays[float64](t)
	flashReplays[float32](t)
}

// Given invalid PT inputs, when flashed, then the first argument is named through errors.As.
func TestFlashPtInputChecks(t *testing.T) {
	f := fluidData[float64](1)
	for _, b := range []float64{0, -1, math.NaN(), math.Inf(1)} {
		_, e := FlashPt(&f, b, -1)
		requireFluid(t, errorMatches("InvalidInput:p", e))
		_, e = FlashPt(&f, 1, b)
		requireFluid(t, errorMatches("InvalidInput:t", e))
	}
	f.TRed = 0
	_, e := FlashPt(&f, 0, 0)
	requireFluid(t, errorMatches("InvalidInput:t_red", e))
}

// Given phase labels and invalid quality/density starts, when flashed, then labels and validation order match Rust.
func TestFlashPhaseDensityFlashValidationOrder(t *testing.T) {
	for i, label := range []string{"Liquid", "Vapor", "Supercritical"} {
		requireFluid(t, FlashPhase(i).String() == label)
	}
	f := fluidData[float64](1)
	for _, q := range []float64{math.Inf(-1), -0.1, 1.5, math.NaN(), math.Inf(1)} {
		_, e := FlashTq(&f, 0, q, 0, 0)
		requireFluid(t, errorMatches("InvalidInput:t", e))
		_, e = FlashPq(&f, 0, q, 0, 0, 0)
		requireFluid(t, errorMatches("InvalidInput:p", e))
		_, e = FlashTq(&f, f.TCrit, q, 0, 0)
		requireFluid(t, errorMatches("InvalidInput:quality", e))
		_, e = FlashPq(&f, f.PCrit, q, 0, 0, 0)
		requireFluid(t, errorMatches("InvalidInput:quality", e))
	}
	for _, b := range []float64{0, -1, math.NaN(), math.Inf(1), math.Inf(-1)} {
		for i, a := range [][4]float64{{b, b, b, b}, {f.TCrit, b, b, b}, {f.TCrit, 1, b, b}, {f.TCrit, 1, 2, b}} {
			_, e := FlashTrho(&f, a[0], a[1], a[2], a[3])
			requireFluid(t, errorMatches("InvalidInput:"+[]string{"t", "rho", "rho_l0", "rho_v0"}[i], e))
		}
	}
	_, e := FlashTrho(&f, f.TCrit, 1, 2, 2)
	requireFluid(t, errorMatches("InvalidInput:rho_v0", e))
	_, e = FlashTrho(&f, f.TCrit, math.MaxFloat64, 2, 1)
	requireFluid(t, errorMatches("NoValue", e))
	_, e = FlashTrho(&f, 0.7*f.TCrit, 1, f.RhoCrit, f.RhoCrit*(1-epsilon[float64]()))
	requireFluid(t, errorMatches("NoConvergence", e))
	f.TRed = 0
	_, e = FlashTrho(&f, 0, 0, 0, 0)
	requireFluid(t, errorMatches("InvalidInput:t_red", e))
	_, e = FlashTq(&f, 0, math.NaN(), 0, 0)
	requireFluid(t, errorMatches("InvalidInput:t_red", e))
	_, e = FlashPq(&f, 0, math.NaN(), 0, 0, 0)
	requireFluid(t, errorMatches("InvalidInput:t_red", e))
}
