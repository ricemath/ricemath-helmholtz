package helmholtz

import (
	"github.com/ricemath/ricemath-helmholtz-rust/go/internal/fixture"
	"math"
	"testing"
)

func idealResidualReplay[T Float](t *testing.T) {
	names := []string{"alpha0", "power_terms", "gauss_terms", "nonanalytic_terms", "alphar"}
	counts := [][3]int{{456, 6, 444}, {438, 6, 360}, {292, 4, 240}, {414, 6, 340}, {417, 3, 350}}
	if is32[T]() {
		counts[2] = [3]int{288, 4, 240}
		counts[3] = [3]int{324, 6, 258}
	}
	for i, name := range names {
		r := replay[T](t, name, func(a []T) (T, error) {
			code := float64(a[0])
			var d Derivs[T]
			var err error
			switch name {
			case "alpha0":
				data := idealData[T](code)
				d, err = Alpha0(&data, a[1], a[2])
			case "power_terms":
				d, err = PowerTerms(powerSet[T](code), a[1], a[2])
			case "gauss_terms":
				d, err = GaussTerms(gaussSet[T](code), a[1], a[2])
			case "nonanalytic_terms":
				d, err = NonanalyticTerms(nonanalyticSet[T](code), a[1], a[2])
			case "alphar":
				f := fluidData[T](code)
				d, err = Alphar(&f.Residual, a[1], a[2])
			}
			return d.ToArray()[index(float64(a[3]))], err
		})
		t.Logf("%s: %+v", name, r)
		requireFluid(t, [3]int{r.Rows, r.ErrorRows, r.XRows} == counts[i])
	}
}
func doubleTerms[T Float]() []DoubleExpTerm[T] {
	return []DoubleExpTerm[T]{{T(0.75), 1, T(-0.5), 1, T(0.5), 1, T(0.25)}, {T(-0.25), 2, T(1.25), 2, T(0.25), 3, T(0.5)}}
}

func doubleRow[T Float](r []string) (Derivs[T], error) {
	ts := doubleTerms[T]()
	if p := map[string]*T{"n": &ts[0].N, "gd": &ts[0].Gd, "gt": &ts[0].Gt}[r[2]]; p != nil {
		*p = 0
		if r[2] == "n" {
			*p = T(math.NaN())
		}
	}
	if p := map[string]*uint32{"d": &ts[0].D, "ld": &ts[0].Ld, "lt": &ts[0].Lt}[r[2]]; p != nil {
		*p = 0
		if r[2] == "ld" {
			*p = 65
		}
	}
	switch r[1] {
	case "1":
		ts = ts[:1]
	case "2":
		ts = ts[1:]
	case "3":
	default:
		panic("bad set")
	}
	return DoubleExpTerms(ts, T(number(r[3])), T(number(r[4])))
}

func supplementReplay[T Float](t *testing.T, name string, rows, errs int, call func([]string) (Derivs[T], error)) {
	suffix := ""
	if is32[T]() {
		suffix = "_f32"
	}
	table := must(fixture.Read("../tests/data/" + name + suffix + ".tsv"))
	report := replayReport{}
	for _, r := range table.Rows {
		d, err := call(r)
		report.Rows++
		if r[7] != "-" {
			report.ErrorRows++
			requireFluid(t, errorMatches(r[7], err))
			continue
		}
		requireFluid(t, err == nil)
		out := index(number(r[6]))
		got := d.ToArray()[out]
		if name == "sinh_cosh" {
			got = [3]T{d.A, d.AT, d.ATt}[out]
			requireFluid(t, d.AD == 0 && d.ADd == 0 && d.ADt == 0)
		}
		_, failures := replayValue[T]([]string{"", "", "", "", "", "", "", "", r[7], r[8], r[9], r[10], r[11]}, float64(got), name, &report)
		for _, failure := range failures {
			t.Error(failure)
		}
		requireFluid(t, math.Abs(number(r[11])-number(r[8])) <= 1e-9*number(r[9]))
	}
	t.Logf("%s: %+v", name, report)
	requireFluid(t, report.Rows == rows && report.ErrorRows == errs && report.XRows == rows-errs)
}

func TestAlpharDoubleExpTermsReplay(t *testing.T) {
	supplementReplay[float64](t, "double_exp", 78, 6, doubleRow[float64])
	supplementReplay[float32](t, "double_exp", 78, 6, doubleRow[float32])
}
