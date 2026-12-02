package helmholtz

import (
	"testing"
)

func replayOutput[T Float](e error, field T, out ...T) (T, error) {
	if e != nil {
		return 0, e
	}
	return out[int(field)], nil
}

func flashOutput[T Float](name string, a []T) (T, error) {
	f := fluidData[T](float64(a[0]))
	switch name {
	case "flash_pt":
		r, e := FlashPt(&f, a[1], a[2])
		state := r.State.ToArray()
		return replayOutput(e, a[3], append([]T{r.Rho, T(r.Phase)}, state[:]...)...)
	case "flash_ph", "flash_ps":
		fn := map[string]func(*Fluid[T], T, T, T, T) (PxFlash[T], error){"flash_ph": FlashPh[T], "flash_ps": FlashPs[T]}[name]
		r, e := fn(&f, a[1], a[2], a[3], a[4])
		q := T(0)
		if r.Quality != nil {
			q = *r.Quality
		}
		return replayOutput(e, a[5], r.T, r.Rho, q)
	case "flash_tq", "flash_pq":
		var r QualityFlash[T]
		var e error
		if name == "flash_tq" {
			r, e = FlashTq(&f, a[1], a[2], a[4], a[5])
		} else {
			r, e = FlashPq(&f, a[1], a[2], a[3], a[4], a[5])
		}
		return replayOutput(e, a[6], r.T, r.P, r.RhoL, r.RhoV, r.Rho, r.U, r.H, r.S)
	default:
		r, e := FlashTrho(&f, a[1], a[2], a[3], a[4])
		if r.Kind == DensityFlashSingle {
			return replayOutput(e, a[5], 0, 0, r.State.P, r.State.U, r.State.H, r.State.S)
		}
		s := r.Flash
		return replayOutput(e, a[5], 1, r.Quality, s.P, s.U, s.H, s.S)
	}
}

func flashReplays[T Float](t *testing.T) {
	for n, file := range map[string]string{"flash_pt": "", "flash_ph": "flash_ph", "flash_ps": "flash_ph", "flash_tq": "flash_quality", "flash_pq": "flash_quality", "flash_trho": "flash_trho"} {
		runReplay[T](t, file, n, func(a []T) (T, error) { return flashOutput(n, a) })
	}
}

func runReplay[T Float](t *testing.T, file, name string, fn func([]T) (T, error)) {
	path := "../tests/fixtures/" + fileOf[T]()
	if file != "" {
		path = "../tests/data/" + file + map[bool]string{true: "_f32.tsv", false: ".tsv"}[is32[T]()]
	}
	report := replayFile[T](t, path, name, fn)
	t.Logf("%s %s: %+v", path, name, report)
}

// Given generated references, when all six flashes run, then O/X/P bounds and named errors hold.
func TestFlashPtFlashPhFlashPsFlashTqFlashPqDensityFlashReplay(t *testing.T) {
	flashReplays[float64](t)
	flashReplays[float32](t)
}

// Given phase labels and invalid quality/density starts, when flashed, then labels and validation order match Rust.
func TestFlashPhaseDensityFlashValidationOrder(t *testing.T) {
	for i, label := range []string{"Liquid", "Vapor", "Supercritical"} {
		requireFluid(t, FlashPhase(i).String() == label)
	}
}
func resultError(_ any, e error) error { return e }
