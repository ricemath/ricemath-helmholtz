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
	_, err := NonanalyticTerms(nonanalyticSet[float32](1), 1, 1)
	requireFluid(t, errorMatches("NoValue", err))
}

// Given all residual kinds, when combined, then Alphar preserves the Rust sum order bit for bit.
func TestAlpharIsTheSumOfTheKinds(t *testing.T) {
	res := fluidData[float64](2).Residual
	for _, point := range [][2]float64{{0.3, 0.9}, {1.2, 1.1}, {2.5, 2}} {
		delta, tau := point[0], point[1]
		p := must(PowerTerms(res.Power, delta, tau))
		g := must(GaussTerms(res.Gauss, delta, tau))
		n := must(NonanalyticTerms(res.Nonanalytic, delta, tau))
		want := p.Plus(g).Plus(n).ToArray()
		got := must(Alphar(&res, delta, tau)).ToArray()
		for i, v := range got {
			requireFluid(t, math.Float64bits(v) == math.Float64bits(want[i]))
		}
	}
}

// Given zero density or small input perturbations, when evaluated, then limits and partials agree.
func TestAlpharLimitsAndDifferences(t *testing.T) {
	res := fluidData[float64](2).Residual
	requireFluid(t, math.Float64bits(must(Alphar(&res, 0, 1.3)).A) == 0)
	const h = 1e-6
	for _, point := range [][2]float64{{0.4, 0.8}, {1.1, 1.05}, {2.2, 1.6}} {
		delta, tau := point[0], point[1]
		d := must(Alphar(&res, delta, tau))
		dp, dm := must(Alphar(&res, delta+h, tau)), must(Alphar(&res, delta-h, tau))
		tp, tm := must(Alphar(&res, delta, tau+h)), must(Alphar(&res, delta, tau-h))
		for _, pair := range [][2]float64{
			{(dp.A - dm.A) / (2 * h), d.AD},
			{(tp.A - tm.A) / (2 * h), d.AT},
			{(dp.AD - dm.AD) / (2 * h), d.ADd},
			{(tp.AD - tm.AD) / (2 * h), d.ADt},
			{(tp.AT - tm.AT) / (2 * h), d.ATt},
		} {
			requireFluid(t, abs(pair[0]-pair[1]) <= 1e-6*(1+abs(pair[1])))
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

// Given independent double-exponential terms, when summed or undamped, then linearity and power limits hold.
func TestDoubleExpTermsLimitingPowerSumAndEmpty(t *testing.T) {
	for _, point := range [][2]float64{{0, 1}, {0.3, 0.4}, {1, 1}, {2.2, 2.5}} {
		delta, tau := point[0], point[1]
		ts := doubleTerms[float64]()
		sum := must(DoubleExpTerms(ts, delta, tau)).ToArray()
		a := must(DoubleExpTerms(ts[:1], delta, tau)).ToArray()
		b := must(DoubleExpTerms(ts[1:], delta, tau)).ToArray()
		for i, v := range sum {
			requireFluid(t, abs(v-(a[i]+b[i])) <= 4*epsilon[float64]()*(abs(v)+abs(a[i])+abs(b[i])))
		}
		ts[0].Gt = 1e-300
		v := ts[0]
		p := []PowerTerm[float64]{{v.N, v.D, v.T, v.Ld, v.Gd}}
		x := must(DoubleExpTerms(ts[:1], delta, tau)).ToArray()
		y := must(PowerTerms(p, delta, tau)).ToArray()
		for i, v := range x {
			requireFluid(t, abs(v-y[i]) <= 8*epsilon[float64]()*(abs(v)+abs(y[i])))
		}
		requireFluid(t, must(DoubleExpTerms[float64](nil, delta, tau)) == DerivsZero[float64]())
	}
}

// Given coefficient boundaries, when several inputs are invalid, then coefficients are checked first.
func TestDoubleExpTermsCoefficientBoundaries(t *testing.T) {
	for _, c := range []struct {
		field  string
		mutate func(*DoubleExpTerm[float64])
	}{
		{"d", func(v *DoubleExpTerm[float64]) { v.D = 65 }},
		{"ld", func(v *DoubleExpTerm[float64]) { v.Ld = 0 }},
		{"gd", func(v *DoubleExpTerm[float64]) { v.Gd = -1 }},
		{"gt", func(v *DoubleExpTerm[float64]) { v.Gt = -1 }},
	} {
		t.Run(c.field, func(t *testing.T) {
			v := doubleTerms[float64]()[0]
			c.mutate(&v)
			_, err := DoubleExpTerms([]DoubleExpTerm[float64]{v}, -1, 0)
			requireFluid(t, errorMatches("InvalidInput:"+c.field, err))
		})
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

// Given invalid points, when double-exponential terms are evaluated, then the first point name is reported.
func TestDoubleExpTermsPointBoundaries(t *testing.T) {
	for _, c := range []struct {
		delta, tau float64
		field      string
	}{
		{-1, 1, "delta"},
		{math.NaN(), 1, "delta"},
		{1, 0, "tau"},
		{1, math.Inf(1), "tau"},
	} {
		_, err := DoubleExpTerms(doubleTerms[float64](), c.delta, c.tau)
		requireFluid(t, errorMatches("InvalidInput:"+c.field, err))
	}
}
