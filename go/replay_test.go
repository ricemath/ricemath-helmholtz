package helmholtz

import (
	"errors"
	"fmt"
	"math"
	"strconv"
	"strings"

	"github.com/ricemath/ricemath-helmholtz-rust/go/internal/fixture"
)

func must[V any](v V, err error) V {
	if err != nil {
		panic(err)
	}
	return v
}
func number(s string) float64 { return must(strconv.ParseFloat(s, 64)) }
func index(v float64) int {
	if v < 0 || v > 1e6 || math.Trunc(v) != v || math.Signbit(v) {
		panic("bad code")
	}
	return int(v)
}

func exponent(v float64) uint32 {
	n := index(v)
	if n < 0 || n > math.MaxUint32 {
		panic("bad exponent")
	}
	return uint32(n)
}

func phase(code float64) Phase {
	p := index(code)
	if p > 2 {
		panic("bad phase")
	}
	return Phase(p)
}

func fileOf[T Float]() string {
	return map[bool]string{true: "values_f32.tsv", false: "values.tsv"}[is32[T]()]
}

func readTable(path string) *fixture.Table { return must(fixture.Read(path)) }
func field(kind string, code float64, name string) [][]float64 {
	for _, r := range readTable("../tests/fixtures/cases.tsv").Rows {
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

func idealData[T Float](code float64) Ideal[T] {
	c := field("ideal", code, "const")[0]
	out := Ideal[T]{A1: T(c[0]), A2: T(c[1]), C: T(c[2])}
	for _, g := range field("ideal", code, "power") {
		out.Power = append(out.Power, IdealPower[T]{T(g[0]), T(g[1])})
	}
	for _, g := range field("ideal", code, "planck") {
		out.Planck = append(out.Planck, PlanckEinstein[T]{T(g[0]), T(g[1])})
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

func powerSet[T Float](code float64) []PowerTerm[T] {
	return mapTerms("power", code, func(g []float64) PowerTerm[T] {
		return PowerTerm[T]{T(g[0]), exponent(g[1]), T(g[2]), exponent(g[3]), T(g[4])}
	})
}

func gaussSet[T Float](code float64) []GaussTerm[T] {
	return mapTerms("gauss", code, func(g []float64) GaussTerm[T] {
		return GaussTerm[T]{T(g[0]), exponent(g[1]), T(g[2]), T(g[3]), T(g[4]), T(g[5]), T(g[6])}
	})
}

func nonanalyticSet[T Float](code float64) []NonAnalyticTerm[T] {
	return mapTerms("nonanalytic", code, func(g []float64) NonAnalyticTerm[T] {
		return NonAnalyticTerm[T]{T(g[0]), T(g[1]), T(g[2]), T(g[3]), T(g[4]), T(g[5]), T(g[6]), T(g[7])}
	})
}

func ancillarySet[T Float](code float64) []AncillaryTerm[T] {
	return mapTerms("ancillary", code, func(g []float64) AncillaryTerm[T] { return AncillaryTerm[T]{T(g[0]), T(g[1])} })
}

func fluidData[T Float](code float64) Fluid[T] {
	one := func(n string) float64 { return field("fluid", code, n)[0][0] }
	return Fluid[T]{TRed: T(one("t_red")), RhoRed: T(one("rho_red")), R: T(one("r")), MolarMass: T(one("molar_mass")), TCrit: T(one("t_crit")), PCrit: T(one("p_crit")), RhoCrit: T(one("rho_crit")), RhoMax: T(one("rho_max")), Ideal: idealData[T](one("ideal")), Residual: Residual[T]{powerSet[T](one("power")), gaussSet[T](one("gauss")), nonanalyticSet[T](one("nonanalytic"))}}
}

type replayReport struct {
	Rows, ErrorRows, XRows int
	Worst                  float64
}

func errorMatches(want string, err error) bool {
	if name, ok := strings.CutPrefix(want, "InvalidInput:"); ok {
		var e *InvalidInputError
		return errors.As(err, &e) && e.Name == name
	}
	return errors.Is(err, ErrNoValue) || errors.Is(err, ErrNoConvergence)
}

// replay checks O: k*eps*scale; X adds |x-o|; P allows 2*max(adjacent bounds).
// Errors match kind and argument name; zero scale requires exact equality. All failures are reported together.
func replay[T Float](t interface{ Errorf(string, ...any) }, name string, f func([]T) (T, error)) replayReport {
	return replayFile(t, "../tests/fixtures/"+fileOf[T](), name, f)
}

func replayFile[T Float](t interface{ Errorf(string, ...any) }, path, name string, f func([]T) (T, error)) replayReport {
	table := readTable(path)
	report := replayReport{}
	var failures []string
	last := map[string][2]float64{}
	if strings.Join(table.Columns, "\t") != "function\ta1\ta2\ta3\ta4\ta5\ta6\ta7\terror\to\tscale\tk\tx\tmono\tgroup" {
		panic("bad replay columns")
	}
	for _, r := range table.Rows {
		if r[0] != name {
			continue
		}
		report.Rows++
		var args []T
		for _, s := range r[1:8] {
			if s != "-" {
				args = append(args, T(number(s)))
			}
		}
		value, err := f(args)
		at := fmt.Sprintf("%s %s %v", path, name, args)
		if r[8] != "-" {
			report.ErrorRows++
			if !errorMatches(r[8], err) {
				failures = append(failures, fmt.Sprintf("%s: want %s got %v", at, r[8], err))
			}
			continue
		}
		if err != nil {
			failures = append(failures, fmt.Sprintf("%s: unexpected %v", at, err))
			continue
		}
		bound, valueFailures := replayValue[T](r, float64(value), at, &report)
		failures = append(failures, valueFailures...)
		if r[13] != "-" {
			if prev, ok := last[r[14]]; ok {
				step := y - prev[0]
				if r[13] != "up" {
					step = -step
				}
				if !(-step <= 2*math.Max(bound, prev[1])) {
					failures = append(failures, at+": route P")
				}
			}
			last[r[14]] = [2]float64{y, bound}
		}
	}
	if report.Rows == 0 {
		failures = append(failures, "no rows of "+name)
	}
	if len(failures) > 0 {
		t.Errorf("failed rows: %s", strings.Join(failures, "\n"))
	}
	return report
}

func replayValue[T Float](r []string, y float64, at string, report *replayReport) (bound float64, failures []string) {
	o, scale, k := number(r[9]), number(r[10]), number(r[11])
	unit := float64(epsilon[T]()) * scale
	bound = k * unit
	if unit > 0 {
		report.Worst = math.Max(report.Worst, math.Abs(y-o)/unit)
	}
	if !(math.Abs(y-o) <= bound) {
		failures = append(failures, fmt.Sprintf("%s: route O got %g want %g bound %g", at, y, o, bound))
	}
	if r[12] != "-" {
		report.XRows++
		x := number(r[12])
		if !(math.Abs(y-x) <= bound+math.Abs(x-o)) {
			failures = append(failures, at+": route X")
		}
	}
	return
}
