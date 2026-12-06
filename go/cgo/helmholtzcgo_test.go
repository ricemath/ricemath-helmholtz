//go:build cgo

package helmholtzcgo

import (
	"encoding/json"
	"errors"
	"fmt"
	"math"
	"reflect"
	"slices"
	"strings"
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
func number(s string) float64 { v, _, err := fixture.Float(s); return must(v, err) }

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
	r := cases.Rows[slices.IndexFunc(cases.Rows, func(r []string) bool { return r[0] == kind && number(r[1]) == code && r[2] == name })]
	var out [][]float64
	if r[3] != "-" {
		for _, g := range strings.Split(r[3], ";") {
			out = append(out, must(fixture.Floats(g, ",")))
		}
	}
	return out
}

func fixtureValue(typ reflect.Type, code float64) reflect.Value {
	v := reflect.New(typ)
	kind := strings.Split(strings.TrimPrefix(strings.TrimLeft(typ.String(), "*[]"), "helmholtz."), "[")[0]
	must(true, json.Unmarshal(must(json.Marshal(fixtureObject(kind, code))), v.Interface()))
	return v.Elem()
}

func fixtureCode(object map[string]any, name string) float64 {
	code, ok := object[name].(float64)
	if !ok {
		panic("fixture code is not a float64: " + name)
	}
	return code
}

// Given valid or malformed fixture codes, when decoded, then only float64 codes succeed.
func TestFixtureCode(t *testing.T) {
	object := map[string]any{"valid": float64(0), "wrong": "0"}
	if code := fixtureCode(object, "valid"); code != 0 {
		t.Fatalf("code = %g, want 0", code)
	}
	for _, name := range []string{"wrong", "missing"} {
		t.Run(name, func(t *testing.T) {
			defer func() {
				if recover() == nil {
					t.Fatal("malformed fixture code did not panic")
				}
			}()
			fixtureCode(object, name)
		})
	}
}

func fixtureObject(kind string, code float64) any {
	object := map[string]any{}
	if kind == "Ideal" {
		c := field("ideal", code, "const")[0]
		return map[string]any{"A1": c[0], "A2": c[1], "C": c[2], "Power": fixtureObject("IdealPower", code), "Planck": fixtureObject("PlanckEinstein", code)}
	}
	if kind == "Fluid" || kind == "Residual" {
		for _, r := range cases.Rows {
			if r[0] == "fluid" && number(r[1]) == code {
				object[strings.ReplaceAll(r[2], "_", "")] = number(r[3])
			}
		}
		residual := map[string]any{"Power": fixtureObject("PowerTerm", fixtureCode(object, "power")), "Gauss": fixtureObject("GaussTerm", fixtureCode(object, "gauss")), "Nonanalytic": fixtureObject("NonAnalyticTerm", fixtureCode(object, "nonanalytic"))}
		if kind == "Residual" {
			return residual
		}
		object["ideal"], object["residual"] = fixtureObject("Ideal", fixtureCode(object, "ideal")), residual
		return object
	}
	schema := map[string][]string{"IdealPower": {"ideal", "power", "N", "T"}, "PlanckEinstein": {"ideal", "planck", "V", "Theta"}, "PowerTerm": {"power", "terms", "N", "D", "T", "L", "Gamma"}, "GaussTerm": {"gauss", "terms", "N", "D", "T", "Eta", "Beta", "Gamma", "Epsilon"}, "NonAnalyticTerm": {"nonanalytic", "terms", "N", "A", "B", "Beta", "BigA", "BigB", "BigC", "BigD"}, "AncillaryTerm": {"ancillary", "terms", "N", "T"}}[kind]
	var terms []map[string]float64
	if code != 0 {
		for _, nums := range field(schema[0], code, schema[1]) {
			term := map[string]float64{}
			for i, n := range nums {
				term[schema[i+2]] = n
			}
			terms = append(terms, term)
		}
	}
	return terms
}

func arguments(fn any, a []float64) (function reflect.Value, values []reflect.Value) {
	f := reflect.ValueOf(fn)
	args := []reflect.Value{fixtureValue(f.Type().In(0), a[0])}
	for i := 1; i < f.Type().NumIn(); i++ {
		args = append(args, reflect.ValueOf(a[i]).Convert(f.Type().In(i)))
	}
	return f, args
}

// Given fixture return values, when decoded, then nil and errors survive and malformed values panic.
func TestFixtureError(t *testing.T) {
	want := errors.New("fixture error")
	if got := fixtureError(nil); got != nil {
		t.Fatalf("nil error = %v", got)
	}
	if got := fixtureError(want); !errors.Is(got, want) {
		t.Fatalf("error = %v, want original %v", got, want)
	}
	for _, value := range []any{"error", 0, false} {
		t.Run(fmt.Sprintf("%T", value), func(t *testing.T) {
			defer func() {
				if got := recover(); got != "fixture function result is not an error" {
					t.Fatalf("panic = %v", got)
				}
			}()
			if got := fixtureError(value); got != nil {
				t.Fatalf("malformed error = %v", got)
			}
		})
	}
}

func fixtureError(value any) error {
	if value == nil {
		return nil
	}
	err, ok := value.(error)
	if !ok {
		panic("fixture function result is not an error")
	}
	return err
}

func invoke(fn any, a []float64) (float64, error) {
	f, args := arguments(fn, a)
	result := f.Call(args)
	err := fixtureError(result[1].Interface())
	v := result[0]
	if v.Kind() == reflect.Struct {
		idx := int(a[f.Type().NumIn()])
		if state := v.FieldByName("State"); state.IsValid() && idx >= 2 {
			v, idx = state, idx-2
		}
		if v.Type().Field(0).Name == "Phase" && idx < 2 {
			idx = 1 - idx
		}
		v = v.Field(idx)
	}
	return v.Convert(reflect.TypeFor[float64]()).Float(), err
}

func errorKind(err error) string {
	var invalid *h.InvalidInputError
	if errors.As(err, &invalid) {
		return "InvalidInput:" + invalid.Name
	}
	return map[string]string{"<nil>": "-", "*helmholtz.NoValueError": "NoValue", "*helmholtz.NoConvergenceError": "NoConvergence"}[fmt.Sprintf("%T", err)]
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
			g, ge := invoke(f[2+precision%2], a)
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

// Given eight simultaneous callers, then each keeps its own result and input detail.
func TestConcurrentErrors(t *testing.T) {
	for id := 0; id < 8; id++ {
		t.Run(fmt.Sprint(id), func(t *testing.T) {
			t.Parallel()
			a := []float64{1, float64(id + 1), float64(id + 2), 0}
			if id%3 < 2 {
				a[id%3+1] = -a[id%3+1]
			}
			y, e := invoke(Alpha0, a)
			g, ge := invoke(h.Alpha0[float64], a)
			if errorKind(e) != errorKind(ge) || (e == nil && math.Abs(y-g) > 1e-12) {
				t.Errorf("caller %d: %g %v / %g %v", id, y, e, g, ge)
			}
		})
	}
}

func benchmark(b *testing.B, name string, cgo bool) {
	for _, r := range must(fixture.Read("../../tests/fixtures/values.tsv")).Rows {
		if r[0] != name || r[8] != "-" {
			continue
		}
		a := must(fixture.Floats(strings.Join(r[1:5], ","), ","))
		index := 2
		if cgo {
			index = 0
		}
		f, args := arguments(functions[name][index], a)
		b.ResetTimer()
		for b.Loop() {
			if result := f.Call(args); !result[1].IsNil() {
				b.Fatal(result[1].Interface())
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
