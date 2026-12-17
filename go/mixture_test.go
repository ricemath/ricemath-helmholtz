package helmholtz

import (
	"errors"
	"math"
	"strings"
	"testing"

	"ricemath.com/helmholtz/internal/fixture"
)

// Given the Rust reference tables and made-up data, when the mixture functions run,
// then values and derivatives agree with Rust under the 64-epsilon bound.

type mixCase struct {
	name string
	x    []float64
}

var mixCases = []mixCase{{"binary", []float64{0.25, 0.75}}, {"ternary", []float64{0.25, 0.375, 0.375}}, {"pure", []float64{1, 0}}}

func vec[T Float](v []float64) []T {
	out := make([]T, len(v))
	for i, a := range v {
		out[i] = T(a)
	}
	return out
}

func mixPure[T Float](n int) []PureCritical[T] {
	all := []PureCritical[T]{{200, 8000}, {300, 5000}, {400, 3000}}
	return all[:n]
}

func mixGerg[T Float](n int) []GergPair[T] {
	all := []GergPair[T]{{1.25, 0.875, 0.75, 1.125}, {0.875, 1.25, 1.5, 0.75}, {1.0625, 0.9375, 0.9375, 1.0625}}
	return all[:pairCount(n)]
}

func mixLj[T Float](n int) []LjPair[T] {
	all := []LjPair[T]{{-12.5, T(math.Ldexp(1, -16))}, {8, T(-math.Ldexp(1, -17))}, {4, T(math.Ldexp(1, -18))}}
	return all[:pairCount(n)]
}

func within[T Float](got T, want float64) bool {
	bound := 64 * float64(epsilon[T]()) * math.Max(math.Abs(want), 1)
	return math.Abs(float64(got)-want) <= bound
}

// mixRows compares every row of one function and case of mixture.tsv; it returns the row count.
func mixRows[T Float](t *testing.T, function, caseName string, got func(out string, i int) T) int {
	t.Helper()
	rows := 0
	for _, r := range must(fixture.Read(repoPath(t, "tests/data/mixture.tsv"))).Rows {
		if r[0] != function || r[1] != caseName {
			continue
		}
		if v := got(r[2], int(index(number(r[3])))); !within(v, number(r[4])) {
			t.Errorf("%v: got %v", r, v)
		}
		rows++
	}
	return rows
}

func testReducing[T Float](t *testing.T) {
	for _, c := range mixCases {
		n := len(c.x)
		x := vec[T](c.x)
		for _, isGerg := range []bool{true, false} {
			dt, drho := make([]T, n), make([]T, n)
			var r Reducing[T]
			var err error
			function := "reducing_lj"
			if isGerg {
				function = "reducing_gerg"
				r, err = ReducingGerg(x, mixPure[T](n), mixGerg[T](n), dt, drho)
			} else {
				r, err = ReducingLj(x, mixPure[T](n), mixLj[T](n), dt, drho)
			}
			if err != nil {
				t.Fatal(err)
			}
			rows := mixRows(t, function, c.name, func(out string, i int) T {
				switch out {
				case "t_r":
					return r.TR
				case "rho_r":
					return r.RhoR
				case "dt_r":
					return dt[i]
				}
				return drho[i]
			})
			if rows != 2+2*n {
				t.Errorf("%s %s: %d rows", function, c.name, rows)
			}
			if c.name == "pure" && r.TR != 200 {
				t.Errorf("pure t_r = %v", r.TR)
			}
		}
	}
}

func TestReducingF64(t *testing.T) { testReducing[float64](t) }
func TestReducingF32(t *testing.T) { testReducing[float32](t) }

func mixData[T Float]() (parts []Component[T]) {
	data := [3][7]float64{{0.5, -0.25, 2.5, 0.75, -0.5, 1.5, 2}, {-1, 0.5, 3, -0.25, 1.5, 0.5, 1}, {0.25, 1, 3.5, 0.125, 2, 2, 0.5}}
	res := [3][2]float64{{0.5, -1.25}, {-0.75, -0.5}, {0.25, -1.75}}
	for i, a := range data {
		parts = append(parts, Component[T]{
			Critical: mixPure[T](3)[i],
			Ideal:    Ideal[T]{A1: T(a[0]), A2: T(a[1]), C: T(a[2]), Power: []IdealPower[T]{{T(a[3]), T(a[4])}}, Planck: []PlanckEinstein[T]{{T(a[5]), T(a[6])}}},
			Residual: Residual[T]{Power: []PowerTerm[T]{{T(res[i][0]), 1, 0.5, 0, 0}, {T(res[i][1]), 2, 1.5, 1, 1}}},
		})
	}
	return parts
}

func mixPairs[T Float](n int) []DeparturePair[T] {
	power := []PowerTerm[T]{{0.5, 1, 0.5, 0, 0}, {-0.25, 2, 1.5, 1, 1}, {-0.125, 3, 0.75, 0, 0}}
	gerg := []GergTerm[T]{{0.375, 2, 1.25, 1, 0.5, 0.75, 0.5}, {0.625, 1, 2, 0.5, 0.25, 0.25, 0.75}, {-0.5, 3, 1, 1.25, 0.5, 0.5, 0.25}}
	all := []DeparturePair[T]{{0.75, power[:2], gerg[:1]}, {1.25, power[:2], gerg[:1]}, {1, power[2:], gerg[1:]}}
	return all[:pairCount(n)]
}

func compareDeparture[T Float](t *testing.T, function, caseName string, d Derivs[T], dx []T) {
	t.Helper()
	repoPath(t, "tests/data/departure.tsv")
	for _, line := range strings.Split(string(repoFile(t, "tests/data/departure.tsv")), "\n") {
		r := strings.Split(line, "\t")
		if len(r) < 3 || strings.HasPrefix(line, "#") || r[0] != function || r[1] != caseName {
			continue
		}
		arr := d.ToArray()
		got := append(arr[:], dx...)
		if len(r)-2 != len(got) {
			t.Fatalf("%s %s: %d values", function, caseName, len(r)-2)
		}
		for i, v := range got {
			if !within(v, number(r[2+i])) {
				t.Errorf("%s %s[%d]: got %v want %s", function, caseName, i, v, r[2+i])
			}
		}
		return
	}
	t.Fatalf("no row %s %s", function, caseName)
}

func equalSlices[T Float](a, b []T) bool {
	if len(a) != len(b) {
		return false
	}
	for i := range a {
		if a[i] != b[i] {
			return false
		}
	}
	return true
}

func testAlpha[T Float](t *testing.T) {
	for _, c := range mixCases {
		n := len(c.x)
		x := vec[T](c.x)
		parts := mixData[T]()[:n]
		r := Reducing[T]{320, 5120}
		da0, dar := make([]T, n), make([]T, n)
		m, err := MixtureAlphaOf(x, parts, r, 0.5, 1.25, da0, dar)
		if err != nil {
			t.Fatal(err)
		}
		rows := mixRows(t, "mixture_alpha", c.name, func(out string, i int) T {
			switch out {
			case "ideal":
				return m.Ideal.ToArray()[i]
			case "residual":
				return m.Residual.ToArray()[i]
			case "da0":
				return da0[i]
			}
			return dar[i]
		})
		present := 0
		for _, v := range c.x {
			if v > 0 {
				present++
			}
		}
		if rows != 12+n+present {
			t.Errorf("%s: %d rows", c.name, rows)
		}
		if c.name == "pure" && !math.IsInf(float64(da0[1]), -1) {
			t.Errorf("da0[1] = %v", da0[1])
		}
		pairs := mixPairs[T](n)
		da, dr := make([]T, n), make([]T, n)
		md, err := MixtureAlphaDeparture(x, parts, r, pairs, 0.5, 1.25, da, dr)
		if err != nil {
			t.Fatal(err)
		}
		compareDeparture(t, "mixture_alpha_departure", c.name, md.Residual, dr)
		if md.Ideal != m.Ideal || !equalSlices(da, da0) {
			t.Errorf("%s: ideal part changed by departure", c.name)
		}
		for i := range pairs {
			pairs[i].F = 0
		}
		md, err = MixtureAlphaDeparture(x, parts, r, pairs, 0.5, 1.25, da, dr)
		if err != nil || md != m || !equalSlices(dr, dar) {
			t.Errorf("%s: F=0 differs from MixtureAlphaOf (%v)", c.name, err)
		}
	}
}

func TestAlphaWithDepartureF64(t *testing.T) { testAlpha[float64](t) }
func TestAlphaWithDepartureF32(t *testing.T) { testAlpha[float32](t) }

func testDeparture[T Float](t *testing.T) {
	for _, c := range mixCases {
		x := vec[T](c.x)
		dx := make([]T, len(x))
		d, err := Departure(x, mixPairs[T](len(x)), 1.25, 0.875, dx)
		if err != nil {
			t.Fatal(err)
		}
		compareDeparture(t, "departure", c.name, d, dx)
	}
	// a pure component, or all F = 0, gives exactly zero
	for _, x := range [][]float64{{1, 0, 0}, {0, 1, 0}, {0, 0, 1}} {
		dx := make([]T, 3)
		d, err := Departure(vec[T](x), mixPairs[T](3), 0.5, 1.25, dx)
		if err != nil || d != (Derivs[T]{}) {
			t.Errorf("pure %v: %+v %v", x, d, err)
		}
	}
	pairs := mixPairs[T](3)
	for i := range pairs {
		pairs[i].F = 0
	}
	dx := []T{1, 1, 1}
	d, err := Departure(vec[T]([]float64{0.25, 0.375, 0.375}), pairs, 0.5, 1.25, dx)
	if err != nil || d != (Derivs[T]{}) || dx[0] != 0 || dx[1] != 0 || dx[2] != 0 {
		t.Errorf("F=0: %+v %v %v", d, dx, err)
	}
}

func TestDepartureF64(t *testing.T) { testDeparture[float64](t) }
func TestDepartureF32(t *testing.T) { testDeparture[float32](t) }

func invalidName(err error) string {
	var e *InvalidInputError
	if errors.As(err, &e) {
		return e.Name
	}
	if errors.Is(err, ErrNoValue) {
		return "no-value"
	}
	return "none"
}

func TestMixtureBadInputs(t *testing.T) {
	pairs := mixPairs[float64](2)
	x, dx := []float64{0.5, 0.5}, make([]float64, 2)
	run := func(x []float64, p []DeparturePair[float64], delta float64, dx []float64) string {
		_, err := Departure(x, p, delta, 1, dx)
		return invalidName(err)
	}
	bad := pairs[0]
	bad.F = math.NaN()
	for want, got := range map[string]string{
		"x":     run([]float64{0.5, 0.25}, pairs, 1, dx),
		"pairs": run(x, nil, 1, dx),
		"dx":    run(x, pairs, 1, dx[:1]),
		"delta": run(x, pairs, -1, dx),
		"f":     run(x, []DeparturePair[float64]{bad}, 1, dx),
	} {
		if want != got {
			t.Errorf("want %s, got %s", want, got)
		}
	}
	pure, one := mixPure[float64](2), []GergPair[float64]{{1, 1, 1, 1}}
	_, err := ReducingGerg(x, pure, one, dx, dx[:1])
	if invalidName(err) != "drho_dx" {
		t.Errorf("drho_dx: %v", err)
	}
	_, err = ReducingGerg(x, pure, []GergPair[float64]{{0, 1, 1, 1}}, dx, dx)
	if invalidName(err) != "beta_t" {
		t.Errorf("beta_t: %v", err)
	}
	_, err = ReducingLj(x, pure, []LjPair[float64]{{math.Inf(1), 0}}, dx, dx)
	if invalidName(err) != "zeta_t" {
		t.Errorf("zeta_t: %v", err)
	}
	_, err = MixtureAlphaDeparture(nil, nil, Reducing[float64]{300, 5000}, nil, 1, 1, nil, nil)
	if invalidName(err) != "x" {
		t.Errorf("empty: %v", err)
	}
}

func TestMixtureRecordListsFunctions(t *testing.T) {
	text := string(repoFile(t, "docs/expansion/x56-mixtures-and-departure-funct.md"))
	for _, s := range []string{"`go/mixture.go`", "ReducingGerg", "Departure"} {
		if !strings.Contains(text, s) {
			t.Errorf("record lacks %q", s)
		}
	}
}
