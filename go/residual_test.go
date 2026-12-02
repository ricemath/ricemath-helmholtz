package helmholtz

import (
	"github.com/ricemath/ricemath-helmholtz-rust/go/internal/fixture"
	"math"
	"testing"
)

func idealResidualReplay[T Float](t *testing.T) {
	counts := [][3]int{{456, 6, 444}, {438, 6, 360}, {292, 4, 240}, {414, 6, 340}, {417, 3, 350}}
	if is32[T]() {
		counts[2], counts[3] = [3]int{288, 4, 240}, [3]int{324, 6, 258}
	}
	for i, c := range []struct {
		name string
		call func(T, T, T) (Derivs[T], error)
	}{
		{"alpha0", func(c, d, t T) (Derivs[T], error) { v := idealData[T](float64(c)); return Alpha0(&v, d, t) }},
		{"power_terms", func(c, d, t T) (Derivs[T], error) { return PowerTerms(powerSet[T](float64(c)), d, t) }},
		{"gauss_terms", func(c, d, t T) (Derivs[T], error) { return GaussTerms(gaussSet[T](float64(c)), d, t) }},
		{"nonanalytic_terms", func(c, d, t T) (Derivs[T], error) { return NonanalyticTerms(nonanalyticSet[T](float64(c)), d, t) }},
		{"alphar", func(c, d, t T) (Derivs[T], error) { v := fluidData[T](float64(c)); return Alphar(&v.Residual, d, t) }},
	} {
		r := replay[T](t, c.name, func(a []T) (T, error) {
			d, err := c.call(a[0], a[1], a[2])
			return d.ToArray()[index(float64(a[3]))], err
		})
		t.Logf("%s: %+v", c.name, r)
		requireFluid(t, [3]int{r.Rows, r.ErrorRows, r.XRows} == counts[i])
	}
}

func doubleTerms[T Float]() []DoubleExpTerm[T] {
	return []DoubleExpTerm[T]{{T(0.75), 1, T(-0.5), 1, T(0.5), 1, T(0.25)}, {T(-0.25), 2, T(1.25), 2, T(0.25), 3, T(0.5)}}
}

func doubleRow[T Float](r []string) (Derivs[T], error) {
	ts := doubleTerms[T]()
	for _, v := range []struct {
		code  string
		p     *T
		value T
	}{
		{"n", &ts[0].N, T(math.NaN())}, {"gd", &ts[0].Gd, 0}, {"gt", &ts[0].Gt, 0},
	} {
		if r[2] == v.code {
			*v.p = v.value
		}
	}
	for _, v := range []struct {
		code  string
		p     *uint32
		value uint32
	}{
		{"d", &ts[0].D, 0}, {"ld", &ts[0].Ld, 65}, {"lt", &ts[0].Lt, 0},
	} {
		if r[2] == v.code {
			*v.p = v.value
		}
	}
	ts = map[string][]DoubleExpTerm[T]{"1": ts[:1], "2": ts[1:], "3": ts}[r[1]]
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
