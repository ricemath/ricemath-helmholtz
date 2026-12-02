//go:build cgo

package helmholtzcgo

import (
	"errors"
	"math"
	"strconv"
	"strings"
	"sync"
	"testing"

	helmholtz "github.com/ricemath/ricemath-helmholtz-rust/go"
	"github.com/ricemath/ricemath-helmholtz-rust/go/internal/fixture"
)

func must[V any](v V, err error) V {
	if err != nil {
		panic(err)
	}
	return v
}
func number(s string) float64 { return must(strconv.ParseFloat(s, 64)) }
func index(v float64) uint32 {
	if v < 0 || v > 1e6 || math.Trunc(v) != v || math.Signbit(v) {
		panic("bad code")
	}
	return uint32(v)
}

func phase(code float64) helmholtz.Phase {
	p := index(code)
	if p > 2 {
		panic("bad phase")
	}
	return map[uint32]helmholtz.Phase{0: helmholtz.PhaseLiquid, 1: helmholtz.PhaseVapor, 2: helmholtz.PhaseStable}[p]
}

var cases = must(fixture.Read("../../tests/fixtures/cases.tsv"))

func field(kind string, code float64, name string) [][]float64 {
	for _, r := range cases.Rows {
		if r[0] != kind || index(number(r[1])) != index(code) || r[2] != name {
			continue
		}
		var out [][]float64
		if r[3] != "-" {
			for _, g := range strings.Split(r[3], ";") {
				out = append(out, must(fixture.Floats(g, ",")))
			}
		}
		return out
	}
	panic("missing case field")
}

func idealData[T helmholtz.Float](code float64) helmholtz.Ideal[T] {
	c := field("ideal", code, "const")[0]
	out := helmholtz.Ideal[T]{A1: T(c[0]), A2: T(c[1]), C: T(c[2])}
	for _, g := range field("ideal", code, "power") {
		out.Power = append(out.Power, helmholtz.IdealPower[T]{N: T(g[0]), T: T(g[1])})
	}
	for _, g := range field("ideal", code, "planck") {
		out.Planck = append(out.Planck, helmholtz.PlanckEinstein[T]{V: T(g[0]), Theta: T(g[1])})
	}
	return out
}

func mapTerms[V any](kind string, code float64, convert func([]float64) V) (out []V) {
	if (kind == "gauss" || kind == "nonanalytic") && index(code) == 0 {
		return
	}
	for _, g := range field(kind, code, "terms") {
		out = append(out, convert(g))
	}
	return
}

func powerSet[T helmholtz.Float](code float64) []helmholtz.PowerTerm[T] {
	return mapTerms("power", code, func(g []float64) helmholtz.PowerTerm[T] {
		return helmholtz.PowerTerm[T]{N: T(g[0]), D: index(g[1]), T: T(g[2]), L: index(g[3]), Gamma: T(g[4])}
	})
}

func gaussSet[T helmholtz.Float](code float64) []helmholtz.GaussTerm[T] {
	return mapTerms("gauss", code, func(g []float64) helmholtz.GaussTerm[T] {
		return helmholtz.GaussTerm[T]{N: T(g[0]), D: index(g[1]), T: T(g[2]), Eta: T(g[3]), Beta: T(g[4]), Gamma: T(g[5]), Epsilon: T(g[6])}
	})
}

func nonanalyticSet[T helmholtz.Float](code float64) []helmholtz.NonAnalyticTerm[T] {
	return mapTerms("nonanalytic", code, func(g []float64) helmholtz.NonAnalyticTerm[T] {
		return helmholtz.NonAnalyticTerm[T]{N: T(g[0]), A: T(g[1]), B: T(g[2]), Beta: T(g[3]), BigA: T(g[4]), BigB: T(g[5]), BigC: T(g[6]), BigD: T(g[7])}
	})
}

func ancillarySet[T helmholtz.Float](code float64) []helmholtz.AncillaryTerm[T] {
	return mapTerms("ancillary", code, func(g []float64) helmholtz.AncillaryTerm[T] {
		return helmholtz.AncillaryTerm[T]{N: T(g[0]), T: T(g[1])}
	})
}

func fluidData[T helmholtz.Float](code float64) helmholtz.Fluid[T] {
	one := func(n string) float64 { return field("fluid", code, n)[0][0] }
	return helmholtz.Fluid[T]{TRed: T(one("t_red")), RhoRed: T(one("rho_red")), R: T(one("r")), MolarMass: T(one("molar_mass")), TCrit: T(one("t_crit")), PCrit: T(one("p_crit")), RhoCrit: T(one("rho_crit")), RhoMax: T(one("rho_max")), Ideal: idealData[T](one("ideal")), Residual: helmholtz.Residual[T]{Power: powerSet[T](one("power")), Gauss: gaussSet[T](one("gauss")), Nonanalytic: nonanalyticSet[T](one("nonanalytic"))}}
}

// Given generated rows, when both implementations run, then their values and error kinds agree.
func TestAgreement(t *testing.T) {
	agreement[float64](t, "values.tsv", 0x1p-52, functions64())
	agreement[float32](t, "values_f32.tsv", 0x1p-23, functions32())
}

type functions[T helmholtz.Float] struct {
	alpha                   func(*helmholtz.Ideal[T], T, T) (helmholtz.Derivs[T], error)
	residual                func(*helmholtz.Residual[T], T, T) (helmholtz.Derivs[T], error)
	power                   func([]helmholtz.PowerTerm[T], T, T) (helmholtz.Derivs[T], error)
	gauss                   func([]helmholtz.GaussTerm[T], T, T) (helmholtz.Derivs[T], error)
	nonanalytic             func([]helmholtz.NonAnalyticTerm[T], T, T) (helmholtz.Derivs[T], error)
	state                   func(*helmholtz.Fluid[T], T, T) (helmholtz.State[T], error)
	density                 func(*helmholtz.Fluid[T], T, T, helmholtz.Phase) (T, error)
	satT                    func(*helmholtz.Fluid[T], T, T, T) (helmholtz.Saturation[T], error)
	satP                    func(*helmholtz.Fluid[T], T, T, T, T) (helmholtz.SaturationP[T], error)
	pressure, liquid, vapor func([]helmholtz.AncillaryTerm[T], T, T, T) (T, error)
	b, c                    func(*helmholtz.Fluid[T], T) (T, error)
	boyle                   func(*helmholtz.Fluid[T], T, T) (T, error)
	flash                   func(*helmholtz.Fluid[T], T, T) (helmholtz.PtFlash[T], error)
}

func functions64() functions[float64] {
	return functions[float64]{Alpha0, Alphar, PowerTerms, GaussTerms, NonanalyticTerms, NewState, DensityPt, SaturationT, NewSaturationP, AncillaryPressure, AncillaryLiquidDensity, AncillaryVaporDensity, VirialB, VirialC, BoyleTemperature, FlashPt}
}

func functions32() functions[float32] {
	return functions[float32]{Alpha0F32, AlpharF32, PowerTermsF32, GaussTermsF32, NonanalyticTermsF32, NewStateF32, DensityPtF32, SaturationTF32, NewSaturationPF32, AncillaryPressureF32, AncillaryLiquidDensityF32, AncillaryVaporDensityF32, VirialBF32, VirialCF32, BoyleTemperatureF32, FlashPtF32}
}

func pureFunctions[T helmholtz.Float]() functions[T] {
	return functions[T]{helmholtz.Alpha0[T], helmholtz.Alphar[T], helmholtz.PowerTerms[T], helmholtz.GaussTerms[T], helmholtz.NonanalyticTerms[T], helmholtz.NewState[T], helmholtz.DensityPt[T], helmholtz.SaturationT[T], helmholtz.NewSaturationP[T], helmholtz.AncillaryPressure[T], helmholtz.AncillaryLiquidDensity[T], helmholtz.AncillaryVaporDensity[T], helmholtz.VirialB[T], helmholtz.VirialC[T], helmholtz.BoyleTemperature[T], helmholtz.FlashPt[T]}
}

func evaluateDerivs[T helmholtz.Float](name string, a []T, f functions[T]) (T, error) {
	code := float64(a[0])
	var d helmholtz.Derivs[T]
	var e error
	switch name {
	case "alpha0":
		v := idealData[T](code)
		d, e = f.alpha(&v, a[1], a[2])
	case "alphar":
		v := fluidData[T](code)
		d, e = f.residual(&v.Residual, a[1], a[2])
	case "power_terms":
		d, e = f.power(powerSet[T](code), a[1], a[2])
	case "gauss_terms":
		d, e = f.gauss(gaussSet[T](code), a[1], a[2])
	case "nonanalytic_terms":
		d, e = f.nonanalytic(nonanalyticSet[T](code), a[1], a[2])
	}
	return d.ToArray()[int(a[3])], e
}

func evaluate[T helmholtz.Float](name string, a []T, f functions[T]) (T, error) {
	code := float64(a[0])
	switch name {
	case "alpha0", "alphar", "power_terms", "gauss_terms", "nonanalytic_terms":
		return evaluateDerivs(name, a, f)
	case "ancillary_pressure", "ancillary_liquid_density", "ancillary_vapor_density":
		call := map[string]func([]helmholtz.AncillaryTerm[T], T, T, T) (T, error){"ancillary_pressure": f.pressure, "ancillary_liquid_density": f.liquid, "ancillary_vapor_density": f.vapor}[name]
		return call(ancillarySet[T](code), a[1], a[2], a[3])
	}
	fluid := fluidData[T](code)
	switch name {
	case "state":
		v, e := f.state(&fluid, a[1], a[2])
		return v.ToArray()[int(a[3])], e
	case "density_pt":
		return f.density(&fluid, a[1], a[2], phase(float64(a[3])))
	case "saturation_t":
		v, e := f.satT(&fluid, a[1], a[2], a[3])
		return [3]T{v.P, v.RhoL, v.RhoV}[int(a[4])], e
	case "saturation_p":
		v, e := f.satP(&fluid, a[1], a[2], a[3], a[4])
		return [3]T{v.T, v.RhoL, v.RhoV}[int(a[5])], e
	case "virial_b":
		return f.b(&fluid, a[1])
	case "virial_c":
		return f.c(&fluid, a[1])
	case "boyle_temperature":
		return f.boyle(&fluid, a[1], a[2])
	default:
		v, e := f.flash(&fluid, a[1], a[2])
		state := v.State.ToArray()
		return append([]T{v.Rho, T(v.Phase)}, state[:]...)[int(a[3])], e
	}
}

func errorKind(err error) string {
	var invalid *helmholtz.InvalidInputError
	switch {
	case err == nil:
		return "-"
	case errors.As(err, &invalid):
		return "InvalidInput:" + invalid.Name
	case errors.Is(err, helmholtz.ErrNoValue):
		return "NoValue"
	case errors.Is(err, helmholtz.ErrNoConvergence):
		return "NoConvergence"
	default:
		return err.Error()
	}
}

func agreement[T helmholtz.Float](t *testing.T, file string, eps float64, cgo functions[T]) {
	t.Helper()
	counts := map[string][2]int{}
	for _, r := range must(fixture.Read("../../tests/fixtures/" + file)).Rows {
		a := make([]T, 7)
		for i, s := range r[1:8] {
			if s != "-" {
				a[i] = T(number(s))
			}
		}
		y, e := evaluate(r[0], a, cgo)
		g, ge := evaluate(r[0], a, pureFunctions[T]())
		if errorKind(e) != r[8] || errorKind(ge) != r[8] {
			t.Fatalf("%s %s %v: cgo=%v Go=%v want=%s", file, r[0], a, e, ge, r[8])
		}
		count := counts[r[0]]
		count[0]++
		if e == nil {
			o, bound := number(r[9]), number(r[11])*eps*number(r[10])
			if !(math.Abs(float64(y)-o) <= bound && math.Abs(float64(g)-o) <= bound && math.Abs(float64(y)-float64(g)) <= 2*bound) {
				t.Fatalf("%s %s %v: cgo=%g Go=%g oracle=%g bound=%g", file, r[0], a, y, g, o, bound)
			}
			if math.Float64bits(float64(y)) == math.Float64bits(float64(g)) {
				count[1]++
			}
		}
		counts[r[0]] = count
	}
	if len(counts) != 16 {
		t.Fatalf("covered %d functions, want 16", len(counts))
	}
	for name, count := range counts {
		t.Logf("%s %s: %d rows, %d equal bits", file, name, count[0], count[1])
	}
}

// Given eight concurrent callers, when valid and invalid calls overlap, then each owns its result and detail.
func TestConcurrentErrors(t *testing.T) {
	var wg sync.WaitGroup
	for id := 0; id < 8; id++ {
		wg.Add(1)
		go func() {
			defer wg.Done()
			for i := 0; i < 32; i++ {
				ideal := idealData[float64](1)
				delta, tau := float64(id+1), float64(i+1)
				if id%3 == 0 {
					delta = -delta
				}
				if id%3 == 1 {
					tau = -tau
				}
				got, e := Alpha0(&ideal, delta, tau)
				want, we := helmholtz.Alpha0(&ideal, delta, tau)
				if errorKind(e) != errorKind(we) || (e == nil && math.Abs(got.A-want.A) > 1e-12) {
					t.Errorf("caller %d: %v %v / %v %v", id, got, e, want, we)
				}
				if e != nil {
					var detail *helmholtz.InvalidInputError
					if !errors.As(e, &detail) || detail.Reason == "" {
						t.Errorf("missing invalid input detail: %v", e)
					}
				}
			}
		}()
	}
	wg.Wait()
}

func benchmark(b *testing.B, name string, cgo bool) {
	table := must(fixture.Read("../../tests/fixtures/values.tsv"))
	for _, r := range table.Rows {
		if r[0] != name || r[8] != "-" {
			continue
		}
		a := make([]float64, 7)
		for i, s := range r[1:8] {
			if s != "-" {
				a[i] = number(s)
			}
		}
		var f helmholtz.Fluid[float64]
		var terms []helmholtz.AncillaryTerm[float64]
		if name == "ancillary_pressure" {
			terms = ancillarySet[float64](a[0])
		} else {
			f = fluidData[float64](a[0])
		}
		flash, pressure := helmholtz.FlashPt[float64], helmholtz.AncillaryPressure[float64]
		if cgo {
			flash, pressure = FlashPt, AncillaryPressure
		}
		b.ResetTimer()
		for b.Loop() {
			var err error
			if name == "flash_pt" {
				_, err = flash(&f, a[1], a[2])
			} else {
				_, err = pressure(terms, a[1], a[2], a[3])
			}
			if err != nil {
				b.Fatal(err)
			}
		}
		return
	}
	b.Fatal("missing benchmark row")
}
func BenchmarkFlashPtGo(b *testing.B)            { benchmark(b, "flash_pt", false) }
func BenchmarkFlashPtCgo(b *testing.B)           { benchmark(b, "flash_pt", true) }
func BenchmarkAncillaryPressureGo(b *testing.B)  { benchmark(b, "ancillary_pressure", false) }
func BenchmarkAncillaryPressureCgo(b *testing.B) { benchmark(b, "ancillary_pressure", true) }

// Given empty, excessive, or invalid nested terms, when marshaled, then C validation remains safe and names the field.
func TestBoundaryInputs(t *testing.T) {
	empty, e := PowerTerms(nil, 0, 1)
	if e != nil || empty != (helmholtz.Derivs[float64]{}) {
		t.Fatalf("empty terms: %v %v", empty, e)
	}
	_, e = PowerTerms(make([]helmholtz.PowerTerm[float64], 65), 1, 1)
	var invalid *helmholtz.InvalidInputError
	if !errors.As(e, &invalid) || !strings.Contains(invalid.Reason, "64") {
		t.Fatalf("term limit: %v", e)
	}
	f := fluidData[float64](1)
	f.Ideal.Planck[0].Theta = 0
	_, e = NewState(&f, 300, 1)
	_, pure := helmholtz.NewState(&f, 300, 1)
	if errorKind(e) != errorKind(pure) || !errors.As(e, &invalid) || invalid.Name != "theta" {
		t.Fatalf("nested coefficient: %v / %v", e, pure)
	}
}
