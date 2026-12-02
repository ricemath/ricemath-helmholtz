package helmholtz

import (
	"math"
	"testing"

	"github.com/ricemath/ricemath-helmholtz-rust/go/internal/fixture"
)

func flashOutput[T Float](name string, a []T) (T, error) {
	f := fluidData[T](float64(a[0]))
	switch name {
	case "flash_pt":
		r, e := FlashPt(&f, a[1], a[2])
		if e != nil {
			return 0, e
		}
		if !is32[T]() {
			if abs(r.State.P-a[1]) > T(1e-9)*a[1] {
				panic("state pressure differs from requested pressure")
			}
		}
		stateArray := r.State.ToArray()
		return append([]T{r.Rho, T(r.Phase)}, stateArray[:]...)[int(a[3])], nil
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

// Given phase labels and invalid quality/density starts, when flashed, then labels and validation order match Rust.
func TestFlashPhaseDensityFlashValidationOrder(t *testing.T) {
	for i, label := range []string{"Liquid", "Vapor", "Supercritical"} {
		requireFluid(t, FlashPhase(i).String() == label)
	}
	f := fluidData[float64](1)
	for _, b := range []float64{0, -1, math.NaN(), math.Inf(1)} {
		requireFluid(t, errorMatches("InvalidInput:p", resultError(FlashPt(&f, b, -1))))
		requireFluid(t, errorMatches("InvalidInput:t", resultError(FlashPt(&f, 1, b))))
	}
	for _, q := range []float64{math.Inf(-1), -0.1, 1.5, math.NaN(), math.Inf(1)} {
		requireFluid(t, errorMatches("InvalidInput:t", resultError(FlashTq(&f, 0, q, 0, 0))))
		requireFluid(t, errorMatches("InvalidInput:p", resultError(FlashPq(&f, 0, q, 0, 0, 0))))
		requireFluid(t, errorMatches("InvalidInput:quality", resultError(FlashTq(&f, f.TCrit, q, 0, 0))))
		requireFluid(t, errorMatches("InvalidInput:quality", resultError(FlashPq(&f, f.PCrit, q, 0, 0, 0))))
	}
	for _, b := range []float64{0, -1, math.NaN(), math.Inf(1), math.Inf(-1)} {
		for i, a := range [][4]float64{{b, b, b, b}, {f.TCrit, b, b, b}, {f.TCrit, 1, b, b}, {f.TCrit, 1, 2, b}} {
			requireFluid(t, errorMatches("InvalidInput:"+[]string{"t", "rho", "rho_l0", "rho_v0"}[i], resultError(FlashTrho(&f, a[0], a[1], a[2], a[3]))))
		}
	}
	requireFluid(t, errorMatches("InvalidInput:rho_v0", resultError(FlashTrho(&f, f.TCrit, 1, 2, 2))))
	requireFluid(t, errorMatches("NoValue", resultError(FlashTrho(&f, f.TCrit, math.MaxFloat64, 2, 1))))
	requireFluid(t, errorMatches("NoConvergence", resultError(FlashTrho(&f, 0.7*f.TCrit, 1, f.RhoCrit, f.RhoCrit*(1-epsilon[float64]())))))
	f.TRed = 0
	requireFluid(t, errorMatches("InvalidInput:t_red", resultError(FlashTrho(&f, 0, 0, 0, 0))))
	requireFluid(t, errorMatches("InvalidInput:t_red", resultError(FlashTq(&f, 0, math.NaN(), 0, 0))))
	requireFluid(t, errorMatches("InvalidInput:t_red", resultError(FlashPq(&f, 0, math.NaN(), 0, 0, 0))))
}

func resultError(_ any, e error) error { return e }
func flashThermodynamics[T Float](t *testing.T) {
	near := func(a, b T) { t.Helper(); requireFluid(t, abs(a-b) <= T(16384*epsilon[T]())*T(1+abs(b))) }
	for _, code := range []float64{1, 2} {
		f := fluidData[T](code)
		for _, ratio := range []float64{0.7, 0.99} {
			temp, rl, rv := saturationStarts[T](code, ratio, f.TCrit)
			sat := must(SaturationT(&f, temp, rl, rv))
			l := must(NewState(&f, temp, sat.RhoL))
			v := must(NewState(&f, temp, sat.RhoV))
			previous := T(0)
			for _, x := range []float64{0, 0.1, 0.25, 0.5, 0.8, 0.9, 1} {
				q := T(x)
				r := must(FlashTq(&f, temp, q, rl, rv))
				pq := must(FlashPq(&f, r.P, q, r.T, r.RhoL, r.RhoV))
				near(pq.T, r.T)
				near(pq.Rho, r.Rho)
				near(r.U, l.U+T(q*T(v.U-l.U)))
				near(r.H, l.H+T(q*T(v.H-l.H)))
				near(r.S, l.S+T(q*T(v.S-l.S)))
				if ratio < 0.9 {
					for i, fn := range []func(*Fluid[T], T, T, T, T) (PxFlash[T], error){FlashPh[T], FlashPs[T]} {
						target := []T{r.H, r.S}[i]
						px := must(fn(&f, r.P, target, T(0.6)*f.TCrit, T(1.4)*f.TCrit))
						near(px.T, r.T)
						requireFluid(t, px.Quality != nil)
						near(*px.Quality, q)
					}
				}
				rho := T(1) / T(T(1-q)/sat.RhoL+q/sat.RhoV)
				if q > 0 && q < 1 {
					d := must(FlashTrho(&f, temp, rho, rl, rv))
					requireFluid(t, d.Kind == DensityFlashTwoPhase && d.Quality > previous && d.Quality < 1)
					previous = d.Quality
					near(d.Quality, q)
					near(d.Flash.Rho, rho)
				}
				if q == 0 || q == 1 {
					endpoint := []T{sat.RhoL, sat.RhoV}[int(q)]
					st := must(NewState(&f, temp, endpoint))
					near(r.Rho, endpoint)
					near(r.U, st.U)
					near(r.H, st.H)
					near(r.S, st.S)
				}
			}
			for _, rho := range []T{sat.RhoL, sat.RhoV, T(sat.RhoL * T(1.01)), T(sat.RhoV * T(0.99))} {
				d := must(FlashTrho(&f, temp, rho, rl, rv))
				requireFluid(t, d.Kind == DensityFlashSingle && d.State == must(NewState(&f, temp, rho)))
			}
		}
		for _, temp := range []T{f.TCrit, T(f.TCrit * T(1.1)), T(2 * f.TCrit)} {
			rho := T(0.1) * f.RhoCrit
			d := must(FlashTrho(&f, temp, rho, T(2*f.RhoCrit), rho))
			requireFluid(t, d.Kind == DensityFlashSingle && d.State == must(NewState(&f, temp, rho)))
		}
		r := must(FlashPt(&f, T(5*f.PCrit), T(2*f.TCrit)))
		requireFluid(t, r.Phase == FlashPhaseSupercritical)
		for i, fn := range []func(*Fluid[T], T, T, T, T) (PxFlash[T], error){FlashPh[T], FlashPs[T]} {
			target := []T{r.State.H, r.State.S}[i]
			px := must(fn(&f, T(5*f.PCrit), target, T(1.4)*f.TCrit, T(2.6)*f.TCrit))
			near(px.T, T(2*f.TCrit))
			requireFluid(t, px.Quality == nil)
		}
	}
}

// Given coexistence endpoints, interior qualities, and supercritical states, when flashed, then lever rules and round trips hold.
func TestFlashTqFlashPqFlashPhFlashPsDensityFlashThermodynamics(t *testing.T) {
	flashThermodynamics[float64](t)
	flashThermodynamics[float32](t)
}

func saturationStarts[T Float](code, ratio float64, tc T) (T, T, T) {
	var best []string
	distance := math.Inf(1)
	for _, r := range must(fixture.Read("../tests/fixtures/" + fileOf[T]())).Rows {
		if r[0] != "saturation_t" || number(r[1]) != code || r[8] != "-" {
			continue
		}
		d := math.Abs(number(r[2])/float64(tc) - ratio)
		if d < distance {
			best, distance = r, d
		}
	}
	return T(number(best[2])), T(number(best[3])), T(number(best[4]))
}
