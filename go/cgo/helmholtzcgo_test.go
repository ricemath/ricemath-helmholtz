//go:build cgo

package helmholtzcgo

import (
	"errors"
	"math"
	"reflect"
	"strconv"
	"strings"
	"sync"
	"testing"

	h "github.com/ricemath/ricemath-helmholtz-rust/go"
	"github.com/ricemath/ricemath-helmholtz-rust/go/internal/fixture"
)

func must[V any](v V, err error) V {
	if err != nil {
		panic(err)
	}
	return v
}
func number(s string) float64 {
	if s == "-" {
		return 0
	}
	return must(strconv.ParseFloat(s, 64))
}

var (
	cases     = must(fixture.Read("../../tests/fixtures/cases.tsv"))
	functions = map[string][4]any{
		"alpha0":                   {Alpha0, Alpha0F32, h.Alpha0[float64], h.Alpha0[float32]},
		"alphar":                   {Alphar, AlpharF32, h.Alphar[float64], h.Alphar[float32]},
		"power_terms":              {PowerTerms, PowerTermsF32, h.PowerTerms[float64], h.PowerTerms[float32]},
		"gauss_terms":              {GaussTerms, GaussTermsF32, h.GaussTerms[float64], h.GaussTerms[float32]},
		"nonanalytic_terms":        {NonanalyticTerms, NonanalyticTermsF32, h.NonanalyticTerms[float64], h.NonanalyticTerms[float32]},
		"state":                    {NewState, NewStateF32, h.NewState[float64], h.NewState[float32]},
		"density_pt":               {DensityPt, DensityPtF32, h.DensityPt[float64], h.DensityPt[float32]},
		"saturation_t":             {SaturationT, SaturationTF32, h.SaturationT[float64], h.SaturationT[float32]},
		"saturation_p":             {NewSaturationP, NewSaturationPF32, h.NewSaturationP[float64], h.NewSaturationP[float32]},
		"ancillary_pressure":       {AncillaryPressure, AncillaryPressureF32, h.AncillaryPressure[float64], h.AncillaryPressure[float32]},
		"ancillary_liquid_density": {AncillaryLiquidDensity, AncillaryLiquidDensityF32, h.AncillaryLiquidDensity[float64], h.AncillaryLiquidDensity[float32]},
		"ancillary_vapor_density":  {AncillaryVaporDensity, AncillaryVaporDensityF32, h.AncillaryVaporDensity[float64], h.AncillaryVaporDensity[float32]},
		"virial_b":                 {VirialB, VirialBF32, h.VirialB[float64], h.VirialB[float32]},
		"virial_c":                 {VirialC, VirialCF32, h.VirialC[float64], h.VirialC[float32]},
		"boyle_temperature":        {BoyleTemperature, BoyleTemperatureF32, h.BoyleTemperature[float64], h.BoyleTemperature[float32]},
		"flash_pt":                 {FlashPt, FlashPtF32, h.FlashPt[float64], h.FlashPt[float32]},
	}
)

func field(kind string, code float64, name string) [][]float64 {
	for _, r := range cases.Rows {
		if r[0] == kind && number(r[1]) == code && r[2] == name {
			var out [][]float64
			if r[3] != "-" {
				for _, group := range strings.Split(r[3], ";") {
					out = append(out, must(fixture.Floats(group, ",")))
				}
			}
			return out
		}
	}
	panic("missing fixture field")
}

// fixtureValue fills public Go types by their declared field order, never from ABI memory.
func fixtureValue(typ reflect.Type, code float64) reflect.Value {
	v := reflect.New(typ).Elem()
	kind := strings.Split(typ.Name(), "[")[0]
	if typ.Kind() == reflect.Pointer {
		v.Set(fixtureValue(typ.Elem(), code).Addr())
		return v
	}
	if typ.Kind() == reflect.Slice {
		kind = strings.Split(typ.Elem().Name(), "[")[0]
		key := map[string]string{"IdealPower": "ideal", "PlanckEinstein": "ideal", "PowerTerm": "power", "GaussTerm": "gauss", "NonAnalyticTerm": "nonanalytic", "AncillaryTerm": "ancillary"}[kind]
		label := map[string]string{"IdealPower": "power", "PlanckEinstein": "planck"}[kind]
		if label == "" {
			label = "terms"
		}
		if code == 0 {
			return v
		}
		for _, nums := range field(key, code, label) {
			term := reflect.New(typ.Elem()).Elem()
			for i, n := range nums {
				term.Field(i).Set(reflect.ValueOf(n).Convert(term.Field(i).Type()))
			}
			v = reflect.Append(v, term)
		}
		return v
	}
	for i := 0; i < v.NumField(); i++ {
		f, name := v.Field(i), typ.Field(i).Name
		child := code
		if kind == "Fluid" || kind == "Residual" {
			key := map[string]string{"TRed": "t_red", "RhoRed": "rho_red", "R": "r", "MolarMass": "molar_mass", "TCrit": "t_crit", "PCrit": "p_crit", "RhoCrit": "rho_crit", "RhoMax": "rho_max"}[name]
			if key == "" {
				key = strings.ToLower(name)
			}
			if kind != "Fluid" || (name != "Residual") {
				child = field("fluid", code, key)[0][0]
			}
		}
		if f.Kind() == reflect.Struct || f.Kind() == reflect.Slice {
			f.Set(fixtureValue(f.Type(), child))
		} else {
			if kind == "Ideal" {
				child = field("ideal", code, "const")[0][i]
			}
			f.Set(reflect.ValueOf(child).Convert(f.Type()))
		}
	}
	return v
}

func invoke(fn any, a []float64) (float64, error) {
	f := reflect.ValueOf(fn)
	args := []reflect.Value{fixtureValue(f.Type().In(0), a[0])}
	for i := 1; i < f.Type().NumIn(); i++ {
		args = append(args, reflect.ValueOf(a[i]).Convert(f.Type().In(i)))
	}
	result := f.Call(args)
	var err error
	if !result[1].IsNil() {
		err = result[1].Interface().(error)
	}
	v := result[0]
	if v.Kind() == reflect.Struct {
		idx := int(a[f.Type().NumIn()])
		if v.Type().Name() == "PtFlash[float64]" || v.Type().Name() == "PtFlash[float32]" {
			if idx < 2 {
				v = v.FieldByName([]string{"Rho", "Phase"}[idx])
			} else {
				v = v.FieldByName("State").Field(idx - 2)
			}
		} else {
			v = v.Field(idx)
		}
	}
	return v.Convert(reflect.TypeFor[float64]()).Float(), err
}

func errorKind(err error) string {
	var invalid *h.InvalidInputError
	switch {
	case err == nil:
		return "-"
	case errors.As(err, &invalid):
		return "InvalidInput:" + invalid.Name
	case errors.Is(err, h.ErrNoValue):
		return "NoValue"
	case errors.Is(err, h.ErrNoConvergence):
		return "NoConvergence"
	default:
		return err.Error()
	}
}

// Given every generated row, when both engines run, then errors and oracle bounds agree.
func TestAgreement(t *testing.T) {
	for precision, file := range []string{"values.tsv", "values_f32.tsv"} {
		equal := 0
		eps := []float64{0x1p-52, 0x1p-23}[precision]
		counts := map[string]int{}
		for _, r := range must(fixture.Read("../../tests/fixtures/" + file)).Rows {
			a := make([]float64, 7)
			for i, s := range r[1:8] {
				a[i] = number(s)
			}
			f := functions[r[0]]
			y, e := invoke(f[precision], a)
			g, ge := invoke(f[precision+2], a)
			if errorKind(e) != r[8] || errorKind(ge) != r[8] {
				t.Fatalf("%s %s: %v / %v want %s", file, r[0], e, ge, r[8])
			}
			if e == nil {
				oracle, bound := number(r[9]), number(r[11])*eps*number(r[10])
				if !(math.Abs(y-oracle) <= bound && math.Abs(g-oracle) <= bound && math.Abs(y-g) <= 2*bound) {
					t.Fatalf("%s %s %v: %g / %g oracle %g bound %g", file, r[0], a, y, g, oracle, bound)
				}
				if math.Float64bits(y) == math.Float64bits(g) {
					equal++
				}
			}
			counts[r[0]]++
		}
		if len(counts) != len(functions) {
			t.Fatal("missing function coverage")
		}
		t.Logf("%s: %d equal-bit rows", file, equal)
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
				ideal := fixtureValue(reflect.TypeFor[h.Ideal[float64]](), 1).Interface().(h.Ideal[float64])
				delta, tau := float64(id+1), float64(i+1)
				if id%3 == 0 {
					delta = -delta
				}
				if id%3 == 1 {
					tau = -tau
				}
				got, e := Alpha0(&ideal, delta, tau)
				want, we := h.Alpha0(&ideal, delta, tau)
				if errorKind(e) != errorKind(we) || (e == nil && math.Abs(got.A-want.A) > 1e-12) {
					t.Errorf("caller %d: %v %v / %v %v", id, got, e, want, we)
				}
				if e != nil {
					var detail *h.InvalidInputError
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
		var f h.Fluid[float64]
		var terms []h.AncillaryTerm[float64]
		if name == "ancillary_pressure" {
			terms = fixtureValue(reflect.TypeFor[[]h.AncillaryTerm[float64]](), a[0]).Interface().([]h.AncillaryTerm[float64])
		} else {
			f = fixtureValue(reflect.TypeFor[h.Fluid[float64]](), a[0]).Interface().(h.Fluid[float64])
		}
		flash, pressure := h.FlashPt[float64], h.AncillaryPressure[float64]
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
	if e != nil || empty != (h.Derivs[float64]{}) {
		t.Fatalf("empty terms: %v %v", empty, e)
	}
	_, e = PowerTerms(make([]h.PowerTerm[float64], 65), 1, 1)
	var invalid *h.InvalidInputError
	if !errors.As(e, &invalid) || !strings.Contains(invalid.Reason, "64") {
		t.Fatalf("term limit: %v", e)
	}
	f := fixtureValue(reflect.TypeFor[h.Fluid[float64]](), 1).Interface().(h.Fluid[float64])
	f.Ideal.Planck[0].Theta = 0
	_, e = NewState(&f, 300, 1)
	_, pure := h.NewState(&f, 300, 1)
	if errorKind(e) != errorKind(pure) || !errors.As(e, &invalid) || invalid.Name != "theta" {
		t.Fatalf("nested coefficient: %v / %v", e, pure)
	}
}
