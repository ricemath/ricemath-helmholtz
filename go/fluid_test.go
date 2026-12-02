package helmholtz

import (
	"errors"
	"math"
	"testing"

	"github.com/ricemath/ricemath-helmholtz-rust/go/internal/fixture"
)

func validFluid[T Float]() Fluid[T] {
	return Fluid[T]{TRed: 400, RhoRed: 5000, R: fromF64[T](8.314), MolarMass: fromF64[T](0.05), TCrit: 400, PCrit: 4e6, RhoCrit: 5000, RhoMax: 30000,
		Ideal:    Ideal[T]{C: fromF64[T](2.5), Power: []IdealPower[T]{{1, -1}}, Planck: []PlanckEinstein[T]{{1, 2}}},
		Residual: Residual[T]{Power: []PowerTerm[T]{{N: fromF64[T](0.5), D: 1, T: 1}}, Gauss: []GaussTerm[T]{{N: fromF64[T](0.1), D: 2, T: 1, Eta: 1, Beta: 1, Gamma: 1, Epsilon: 1}}, Nonanalytic: []NonAnalyticTerm[T]{{fromF64[T](-0.01), fromF64[T](3.5), fromF64[T](0.9), fromF64[T](0.3), fromF64[T](0.3), fromF64[T](0.2), 30, 600}}}}
}
func TestFluidValid(t *testing.T) {
	// Given valid caller data, when checked in either precision, then validation succeeds.
	for _, err := range []error{validFluid[float64]().Check(), validFluid[float32]().Check()} {
		if err != nil {
			t.Fatal(err)
		}
	}
}
func TestFluidChecksNameTheField(t *testing.T) {
	// Given bad fields, when checked, then the first invalid field and its reason match Rust.
	cases := []struct {
		name, reason string
		change       func(*Fluid[float64])
	}{
		{"rho_max", "must be greater than rho_crit", func(f *Fluid[float64]) { f.RhoMax = 4000 }},
		{"r", "must be finite and greater than 0", func(f *Fluid[float64]) { f.R = math.NaN(); f.RhoMax = 0 }},
		{"theta", "must be finite and greater than 0", func(f *Fluid[float64]) { f.Ideal.Planck[0].Theta = 0 }},
		{"d", "must be in 1..=64", func(f *Fluid[float64]) { f.Residual.Power[0].D = 0 }},
		{"gamma", "must be finite and greater than 0", func(f *Fluid[float64]) { f.Residual.Power[0].L = 2 }},
		{"eta", "must be finite and at least 0", func(f *Fluid[float64]) { f.Residual.Gauss[0].Eta = -1 }},
		{"beta", "must be greater than 0 and at most 1/2", func(f *Fluid[float64]) { f.Residual.Nonanalytic[0].Beta = 0.6 }},
		{"a", "must be finite and at least 1", func(f *Fluid[float64]) { f.Residual.Nonanalytic[0].A = 0.5 }},
		{"l", "must be at most 64", func(f *Fluid[float64]) { f.Residual.Power[0].L = 65 }},
		{"a1", "must be finite", func(f *Fluid[float64]) { f.Ideal.A1 = math.Inf(1) }},
	}
	for _, tc := range cases {
		f := validFluid[float64]()
		tc.change(&f)
		var e *InvalidInputError
		if !errors.As(f.Check(), &e) || e.Name != tc.name || e.Reason != tc.reason {
			t.Fatalf("%s: %v", tc.name, f.Check())
		}
	}
	f := validFluid[float64]()
	f.Residual.Power[0].Gamma = math.NaN()
	f.Residual.Power[0].D = 64
	if err := f.Check(); err != nil {
		t.Fatal(err)
	}
}
func TestDerivsPlusAndArray(t *testing.T) {
	// Given derivatives, when added and converted, then all six fields retain their order.
	d := Derivs[float64]{1, 2, 3, 4, 5, 6}
	if d.Plus(DerivsZero[float64]()).Plus(d).ToArray() != [6]float64{2, 4, 6, 8, 10, 12} {
		t.Fatal(d)
	}
	if _, err := d.finite(); err != nil {
		t.Fatal(err)
	}
	d.ATt = math.NaN()
	if _, err := d.finite(); !errors.Is(err, ErrNoValue) {
		t.Fatal(err)
	}
}
func TestPhaseAndAncillaryTerm(t *testing.T) {
	for p, want := range []string{"liquid", "vapor", "stable"} {
		if Phase(p).String() != want {
			t.Fatal(p)
		}
	}
	if Phase(-1).String() != "unknown" {
		t.Fatal("invalid phase")
	}
	if (AncillaryTerm[float32]{1, 2}).T != 2 {
		t.Fatal("ancillary exponent")
	}
}
func TestFloatHelpers(t *testing.T) {
	type single float32
	if !is32[single]() || is32[float64]() || epsilon[float32]() != 0x1p-23 || epsilon[float64]() != 0x1p-52 {
		t.Fatal("precision")
	}
	if abs(math.Copysign(0, -1)) != 0 || math.Signbit(abs(math.Copysign(0, -1))) || sqrt(4.0) != 2 || exp(float32(0)) != 1 || powi(3.0, 3) != 27 || powf(0.0, 0.0) != 1 || mul_add(2.0, 3.0, 1.0) != 7 {
		t.Fatal("math wrappers")
	}
	for _, v := range []float64{math.NaN(), math.Inf(1), math.Inf(-1)} {
		if isFinite(v) || checkFinite("v", v) == nil || checkPositive("v", v) == nil || checkNonNegative("v", v) == nil {
			t.Fatal(v)
		}
	}
	if checkPositive("v", 0.0) == nil || checkNonNegative("v", -1.0) == nil || checkRule("v", true, "r") != nil {
		t.Fatal("input checks")
	}
}

// exerciseSinhCosh is a test-only composition of the float helpers, using the Rust formula.
func exerciseSinhCosh[T Float](s, c []PlanckEinstein[T], tau T) (Derivs[T], error) {
	d := DerivsZero[T]()
	for _, terms := range [][]PlanckEinstein[T]{s, c} {
		for _, term := range terms {
			if err := firstError(checkFinite("v", term.V), checkPositive("theta", term.Theta)); err != nil {
				return d, err
			}
		}
	}
	if err := checkPositive("tau", tau); err != nil {
		return d, err
	}
	ln2 := fromF64[T](math.Ln2)
	for kind, terms := range [][]PlanckEinstein[T]{s, c} {
		for _, term := range terms {
			x := term.Theta * tau
			twice := 2 * x
			q := exp(-twice)
			m := exp_m1(-twice)
			p := 1 + q
			if kind == 0 {
				l := ln_1p(-q)
				if twice <= ln2 {
					l = ln(-m)
				}
				d.A = T(term.V*(x+l-ln2)) + d.A
				d.AT = T(term.V*term.Theta*(p/-m)) + d.AT
				d.ATt = d.ATt - T(term.V*term.Theta*term.Theta*(4*q/(m*m)))
			} else {
				d.A = d.A - T(term.V*(x+ln_1p(q)-ln2))
				d.AT = d.AT - T(term.V*term.Theta*(-m/p))
				d.ATt = d.ATt - T(term.V*term.Theta*term.Theta*(4*q/(p*p)))
			}
		}
	}
	return d.finite()
}
func sinhTerms[T Float](code string) ([]PlanckEinstein[T], []PlanckEinstein[T]) {
	pairs := [][2]float64{{1.5, 0.01}, {-0.25, 2}, {0.75, 0.5}, {0.125, 40}}
	if code == "2" {
		pairs = [][2]float64{{0.5, 40}, {2, 0.25}, {-0.5, 0.01}, {1.25, 2}}
	}
	terms := make([]PlanckEinstein[T], 0, 4)
	for _, p := range pairs {
		terms = append(terms, PlanckEinstein[T]{fromF64[T](p[0]), fromF64[T](p[1])})
	}
	switch code {
	case "3":
		terms[0].V = fromF64[T](math.NaN())
	case "4":
		terms[0].Theta = 0
	case "5":
		terms[2].V = fromF64[T](math.Inf(1))
	case "6":
		terms[2].Theta = -1
	case "7":
		terms[0].Theta = 40
	}
	return terms[:2], terms[2:]
}
func replaySinh[T Float](t *testing.T, path string) {
	t.Helper()
	table, err := fixture.Read(path)
	if err != nil {
		t.Fatal(err)
	}
	values, failures := 0, 0
	for _, row := range table.Rows {
		n := func(i int) float64 {
			v, ok, e := fixture.Float(row[i])
			if e != nil || !ok {
				t.Fatalf("number %s: %v", row[i], e)
			}
			return v
		}
		s, c := sinhTerms[T](row[1])
		d, e := exerciseSinhCosh(s, c, fromF64[T](n(3)))
		if row[7] != "-" {
			failures++
			var invalid *InvalidInputError
			got := "NoValue"
			if errors.As(e, &invalid) {
				got = "InvalidInput:" + invalid.Name
			}
			if e == nil || got != row[7] {
				t.Fatalf("%v: %v", row, e)
			}
			continue
		}
		if e != nil {
			t.Fatal(e)
		}
		got := []T{d.A, d.AT, d.ATt}[int(n(6))]
		bound := n(10) * float64(epsilon[T]()) * n(9)
		if math.Abs(float64(got)-n(8)) > bound || math.Abs(n(11)-n(8)) > 1e-9*n(9) || math.Abs(float64(got)-n(11)) > bound+math.Abs(n(11)-n(8)) {
			t.Fatalf("%v: %v", row, got)
		}
		if d.AD != 0 || d.ADd != 0 || d.ADt != 0 {
			t.Fatal(d)
		}
		values++
	}
	if values != 30 || failures != 6 {
		t.Fatalf("%d values, %d errors", values, failures)
	}
	t.Logf("%s: O/X replay: %d values, %d errors", path, values, failures)
}
func TestIdealReplayF64(t *testing.T) { replaySinh[float64](t, "../tests/data/sinh_cosh.tsv") }
func TestIdealReplayF32(t *testing.T) { replaySinh[float32](t, "../tests/data/sinh_cosh_f32.tsv") }
func sinhProperties[T Float](t *testing.T) {
	t.Helper()
	d, err := exerciseSinhCosh[T](nil, nil, 1)
	if err != nil || d.ToArray() != [6]T{} {
		t.Fatal(d, err)
	}
	term := []PlanckEinstein[T]{{2, 1}}
	for _, v := range []float64{1e-6, 0.1, 0.3} {
		x := fromF64[T](v)
		d, err = exerciseSinhCosh(term, term, x)
		m := exp_m1(-2 * x)
		want := 2 * ln(-m/(2+m))
		if err != nil || d.A >= 0 || abs(d.A-want) > 32*epsilon[T]()*abs(want) {
			t.Fatal(d, err)
		}
	}
	for _, terms := range [][2][]PlanckEinstein[T]{{term, nil}, {nil, term}} {
		d, err = exerciseSinhCosh(terms[0], terms[1], 800)
		if err != nil || !isFinite(d.A) || !isFinite(d.AT) || abs(d.ATt) > epsilon[T]() {
			t.Fatal(d, err)
		}
	}
	for _, v := range []float64{0, -1, math.NaN(), math.Inf(1)} {
		_, err = exerciseSinhCosh[T](nil, nil, fromF64[T](v))
		var invalid *InvalidInputError
		if !errors.As(err, &invalid) || invalid.Name != "tau" {
			t.Fatal(err)
		}
	}
}
func TestIdealIdentitiesLimitsAndInputs(t *testing.T) {
	sinhProperties[float64](t)
	sinhProperties[float32](t)
}
