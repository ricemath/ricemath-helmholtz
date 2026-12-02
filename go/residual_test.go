package helmholtz

import (
	"errors"
	"math"
	"testing"

	"github.com/ricemath/ricemath-helmholtz-rust/go/internal/fixture"
)

func residualReplay[T Float](t *testing.T) {
	names := []string{"power_terms", "gauss_terms", "nonanalytic_terms", "alphar"}
	counts := [][3]int{{438, 6, 360}, {292, 4, 240}, {414, 6, 340}, {417, 3, 350}}
	if is32[T]() {
		counts[1] = [3]int{288, 4, 240}
		counts[2] = [3]int{324, 6, 258}
	}
	for i, name := range names {
		r := replay[T](t, name, func(a []T) (T, error) {
			code := float64(a[0])
			var d Derivs[T]
			var err error
			switch name {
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
func TestAlpharReplayF64(t *testing.T) { residualReplay[float64](t) }
func TestAlpharReplayF32(t *testing.T) { residualReplay[float32](t) }

// Given independent term kinds, when combined, then Alphar preserves the exact sum order.
func TestAlpharIsTheSumOfTheKinds(t *testing.T) {
	res := fluidData[float64](2).Residual
	for _, p := range [][2]float64{{0.3, 0.9}, {1.2, 1.1}, {2.5, 2}} {
		dl, tau := p[0], p[1]
		sum := must(PowerTerms(res.Power, dl, tau)).Plus(must(GaussTerms(res.Gauss, dl, tau))).Plus(must(NonanalyticTerms(res.Nonanalytic, dl, tau)))
		got := must(Alphar(&res, dl, tau)).ToArray()
		for i, v := range sum.ToArray() {
			requireFluid(t, math.Float64bits(got[i]) == math.Float64bits(v))
		}
	}
}

func TestAlpharLimitsAndDifferences(t *testing.T) {
	res := fluidData[float64](2).Residual
	requireFluid(t, math.Float64bits(must(Alphar(&res, 0, 1.3)).A) == 0)
	h := 1e-6
	for _, p := range [][2]float64{{0.4, 0.8}, {1.1, 1.05}, {2.2, 1.6}} {
		dl, tau := p[0], p[1]
		d := must(Alphar(&res, dl, tau))
		dp, dm := must(Alphar(&res, dl+h, tau)), must(Alphar(&res, dl-h, tau))
		tp, tm := must(Alphar(&res, dl, tau+h)), must(Alphar(&res, dl, tau-h))
		for _, v := range [][2]float64{{(dp.A - dm.A) / (2 * h), d.AD}, {(tp.A - tm.A) / (2 * h), d.AT}, {(dp.AD - dm.AD) / (2 * h), d.ADd}, {(tp.AD - tm.AD) / (2 * h), d.ADt}, {(tp.AT - tm.AT) / (2 * h), d.ATt}} {
			requireFluid(t, math.Abs(v[0]-v[1]) <= 1e-6*(1+math.Abs(v[1])))
		}
	}
}

func TestPowerTermsInputChecksAndNonanalyticTermsCriticalPoint(t *testing.T) {
	bad := []PowerTerm[float64]{{1, 1, 1, 1, -1}}
	_, err := PowerTerms(bad, 1, 1)
	requireFluid(t, errorMatches("InvalidInput:gamma", err))
	bad[0].Gamma = 1
	for _, p := range [][2]float64{{-0.5, 1}, {0.5, 0}} {
		_, err = PowerTerms(bad, p[0], p[1])
		name := "delta"
		if p[0] > 0 {
			name = "tau"
		}
		requireFluid(t, errorMatches("InvalidInput:"+name, err))
	}
	na := nonanalyticSet[float32](1)
	_, err = NonanalyticTerms(na, 1, 1)
	requireFluid(t, errors.Is(err, ErrNoValue))
	_, err = NonanalyticTerms(na, 1, 1.001)
	requireFluid(t, err == nil)
}

func doubleTerms[T Float]() []DoubleExpTerm[T] {
	return []DoubleExpTerm[T]{{T(0.75), 1, T(-0.5), 1, T(0.5), 1, T(0.25)}, {T(-0.25), 2, T(1.25), 2, T(0.25), 3, T(0.5)}}
}

func doubleRow[T Float](r []string) (Derivs[T], error) {
	ts := doubleTerms[T]()
	switch r[2] {
	case "n":
		ts[0].N = T(math.NaN())
	case "d":
		ts[0].D = 0
	case "ld":
		ts[0].Ld = 65
	case "gd":
		ts[0].Gd = 0
	case "lt":
		ts[0].Lt = 0
	case "gt":
		ts[0].Gt = 0
	case "-":
	default:
		panic("unknown mutation")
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

// Given generated supplemental references, when replayed, then every O and X bound and typed error passes.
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
			if r[7] == "NoValue" {
				requireFluid(t, errors.Is(err, ErrNoValue))
			} else {
				requireFluid(t, errorMatches(r[7], err))
			}
			continue
		}
		requireFluid(t, err == nil)
		out := index(number(r[6]))
		got := d.ToArray()[out]
		if name == "sinh_cosh" {
			got = [3]T{d.A, d.AT, d.ATt}[out]
			requireFluid(t, d.AD == 0 && d.ADd == 0 && d.ADt == 0)
		}
		o, scale, k := number(r[8]), number(r[9]), number(r[10])
		unit := float64(epsilon[T]()) * scale
		if unit > 0 {
			report.Worst = math.Max(report.Worst, math.Abs(float64(got)-o)/unit)
		}
		if !(math.Abs(float64(got)-o) <= k*unit) {
			t.Errorf("%s: got %g want %g bound %g", r, float64(got), o, k*unit)
		}
		requireFluid(t, math.Abs(number(r[11])-o) <= 1e-9*scale)
		report.XRows++
	}
	t.Logf("%s: %+v", name, report)
	requireFluid(t, report.Rows == rows && report.ErrorRows == errs && report.XRows == rows-errs)
}

func TestDoubleExpTermsReplayF64(t *testing.T) {
	supplementReplay[float64](t, "double_exp", 78, 6, doubleRow[float64])
}

func TestDoubleExpTermsReplayF32(t *testing.T) {
	supplementReplay[float32](t, "double_exp", 78, 6, doubleRow[float32])
}

func TestDoubleExpTermsLimitingPowerSumAndEmpty(t *testing.T) {
	for _, p := range [][2]float64{{0, 1}, {0.3, 0.4}, {1, 1}, {2.2, 2.5}} {
		dl, tau := p[0], p[1]
		ts := doubleTerms[float64]()
		sum := must(DoubleExpTerms(ts, dl, tau)).ToArray()
		a, b := must(DoubleExpTerms(ts[:1], dl, tau)).ToArray(), must(DoubleExpTerms(ts[1:], dl, tau)).ToArray()
		for i, v := range sum {
			requireFluid(t, math.Abs(v-(a[i]+b[i])) <= 4*epsilon[float64]()*(math.Abs(v)+math.Abs(a[i])+math.Abs(b[i])))
		}
		ts[0].Gt = 1e-300
		v := ts[0]
		power := must(PowerTerms([]PowerTerm[float64]{{v.N, v.D, v.T, v.Ld, v.Gd}}, dl, tau)).ToArray()
		for i, x := range must(DoubleExpTerms(ts[:1], dl, tau)).ToArray() {
			y := power[i]
			requireFluid(t, math.Abs(x-y) <= 8*epsilon[float64]()*(math.Abs(x)+math.Abs(y)))
		}
		requireFluid(t, must(DoubleExpTerms[float64](nil, dl, tau)) == DerivsZero[float64]())
	}
}

func TestDoubleExpTermsInputBoundariesAndNonfiniteResults(t *testing.T) {
	good := doubleTerms[float64]()[0]
	for _, bad := range []float64{math.NaN(), math.Inf(1), math.Inf(-1)} {
		for _, field := range []string{"n", "t", "gd", "gt"} {
			v := good
			switch field {
			case "n":
				v.N = bad
			case "t":
				v.T = bad
			case "gd":
				v.Gd = bad
			case "gt":
				v.Gt = bad
			}
			_, err := DoubleExpTerms([]DoubleExpTerm[float64]{v}, 1, 1)
			requireFluid(t, errorMatches("InvalidInput:"+field, err))
		}
	}
}

func TestDoubleExpTermsBoundaryInputs(t *testing.T) {
	good := doubleTerms[float64]()[0]
	for _, field := range []string{"d", "ld", "gd", "gt"} {
		v := good
		switch field {
		case "d":
			v.D = 65
		case "ld":
			v.Ld = 0
		case "gd":
			v.Gd = -1
		case "gt":
			v.Gt = -1
		}
		_, err := DoubleExpTerms([]DoubleExpTerm[float64]{v}, -1, 0)
		requireFluid(t, errorMatches("InvalidInput:"+field, err))
	}
	for _, p := range [][2]float64{{-1, 1}, {math.NaN(), 1}, {1, 0}, {1, math.Inf(1)}} {
		_, err := DoubleExpTerms([]DoubleExpTerm[float64]{good}, p[0], p[1])
		field := "delta"
		if p[0] == 1 {
			field = "tau"
		}
		requireFluid(t, errorMatches("InvalidInput:"+field, err))
	}
	v := good
	v.D = 64
	v.Ld = 64
	v.Lt = 65
	_, err := DoubleExpTerms([]DoubleExpTerm[float64]{v}, 0, 1)
	requireFluid(t, err == nil)
	v = good
	v.N = math.MaxFloat64
	_, err = DoubleExpTerms([]DoubleExpTerm[float64]{v, v, v, v}, 1, 1)
	requireFluid(t, errors.Is(err, ErrNoValue))
}
