package helmholtz

import (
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
	rows := map[bool]int{true: 35, false: 36}[is32[T]()]
	requireFluid(t, r.Rows == rows && r.ErrorRows == 6 && r.XRows == rows-6)
	for _, name := range []string{"vaporization", "saturation_slopes"} {
		saturationPropertyReplay[T](t, name)
	}
}

func saturationPropertyReplay[T Float](t *testing.T, name string) {
	suffix := map[bool]string{true: "_f32.tsv", false: ".tsv"}[is32[T]()]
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
			requireFluid(t, math.Abs(got-number(r[11])) <= 1e-4*math.Max(math.Abs(got), math.Abs(number(r[11]))))
		}
	}
	t.Logf("%s: %+v", name, report)
	wantRows := map[string]int{"vaporization": 52, "saturation_slopes": 100}[name]
	requireFluid(t, report.Rows == wantRows && report.ErrorRows == 4)
}

// Given both precisions, when all saturation functions are replayed, then the reference bounds hold.
func TestSaturationReplay(t *testing.T) {
	saturationTReplay[float64](t)
	saturationTReplay[float32](t)
}
