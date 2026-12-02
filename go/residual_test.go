package helmholtz

import (
	"math"
	"testing"

	"github.com/ricemath/ricemath-helmholtz-rust/go/internal/fixture"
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
	if p := map[string]*T{"n": &ts[0].N, "gd": &ts[0].Gd, "gt": &ts[0].Gt}[r[2]]; p != nil {
		*p = map[string]T{"n": T(math.NaN()), "gd": 0, "gt": 0}[r[2]]
	}
	if p := map[string]*uint32{"d": &ts[0].D, "ld": &ts[0].Ld, "lt": &ts[0].Lt}[r[2]]; p != nil {
		*p = map[string]uint32{"d": 0, "ld": 65, "lt": 0}[r[2]]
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

func TestDoubleExpTermsInputBoundariesAndNonfiniteResults(t *testing.T) {
	for _, bad := range []float64{math.NaN(), math.Inf(1), math.Inf(-1), 0, -1} {
		for _, field := range []string{"n", "t", "gd", "gt"} {
			v := doubleTerms[float64]()[0]
			*map[string]*float64{"n": &v.N, "t": &v.T, "gd": &v.Gd, "gt": &v.Gt}[field] = bad
			_, err := DoubleExpTerms([]DoubleExpTerm[float64]{v}, 1, 1)
			requireFluid(t, (isFinite(bad) && (field == "n" || field == "t") && err == nil) || errorMatches("InvalidInput:"+field, err))
		}
	}
}

// Given invalid power inputs or a critical nonanalytic term, when evaluated, then Rust errors match.
func TestPowerTermsNonanalyticTermsInputChecksAndCriticalPoint(t *testing.T) {
	p := []PowerTerm[float64]{{1, 1, 1, 1, -1}}
	_, err := PowerTerms(p, 1, 1)
	requireFluid(t, errorMatches("InvalidInput:gamma", err))
	p[0].Gamma = 1
	_, err = PowerTerms(p, -0.5, 1)
	requireFluid(t, errorMatches("InvalidInput:delta", err))
	_, err = PowerTerms(p, 0.5, 0)
	requireFluid(t, errorMatches("InvalidInput:tau", err))
	na := nonanalyticSet[float32](1)
	_, err = NonanalyticTerms(na, 1, 1)
	requireFluid(t, errorMatches("NoValue", err))
	_, err = NonanalyticTerms(na, 1, 1.001)
	requireFluid(t, err == nil)
}

// Given bad coefficients or points, when evaluated, then validation order and boundaries match Rust.
func TestDoubleExpTermsBoundaries(t *testing.T) {
	for _, field := range []string{"d", "ld", "gd", "gt"} {
		v := doubleTerms[float64]()[0]
		v.D, v.Ld = map[bool]uint32{true: 65, false: v.D}[field == "d"], map[bool]uint32{true: 0, false: v.Ld}[field == "ld"]
		v.Gd, v.Gt = map[bool]float64{true: -1, false: v.Gd}[field == "gd"], map[bool]float64{true: -1, false: v.Gt}[field == "gt"]
		_, err := DoubleExpTerms([]DoubleExpTerm[float64]{v}, -1, 0)
		requireFluid(t, errorMatches("InvalidInput:"+field, err))
	}
	for _, c := range [][2]float64{{-1, 1}, {math.NaN(), 1}, {1, 0}, {1, math.Inf(1)}} {
		_, err := DoubleExpTerms(doubleTerms[float64](), c[0], c[1])
		requireFluid(t, errorMatches("InvalidInput:"+map[bool]string{true: "tau", false: "delta"}[c[0] == 1], err))
	}
	v := doubleTerms[float64]()[0]
	v.D, v.Ld, v.Lt = 64, 64, 65
	_, err := DoubleExpTerms([]DoubleExpTerm[float64]{v}, 0, 1)
	requireFluid(t, err == nil)
	v = doubleTerms[float64]()[0]
	v.N = math.MaxFloat64
	_, err = DoubleExpTerms([]DoubleExpTerm[float64]{v, v, v, v}, 1, 1)
	requireFluid(t, errorMatches("NoValue", err))
}
