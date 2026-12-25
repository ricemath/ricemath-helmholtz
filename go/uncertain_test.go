package helmholtz

import (
	"errors"
	"math"
	"strings"
	"testing"
)

func TestPropagateIndependentAndExact(t *testing.T) {
	s, err := Propagate([]float64{3, 4, 7}, []float64{1, 1, 0}, nil)
	if err != nil || math.Abs(s-5) > 1e-12 {
		t.Fatalf("got %v %v", s, err)
	}
	id := [][]float64{{1, 0, 0}, {0, 1, 0}, {0, 0, 1}}
	s2, err := Propagate([]float64{3, 4, 7}, []float64{1, 1, 0}, id)
	if err != nil || s2 != s {
		t.Fatalf("identity differs: %v %v", s2, s)
	}
}

func TestPropagateCorrelated(t *testing.T) {
	for _, r := range []float64{0.5, -0.5, 1, -1} {
		g, u := []float64{2, 3}, []float64{0.5, 0.25}
		want := math.Sqrt(g[0]*g[0]*u[0]*u[0] + g[1]*g[1]*u[1]*u[1] + 2*g[0]*g[1]*u[0]*u[1]*r)
		got, err := Propagate(g, u, [][]float64{{1, r}, {r, 1}})
		if err != nil || math.Abs(got-want) > 1e-12 {
			t.Fatalf("r=%v got %v want %v err %v", r, got, want, err)
		}
	}
	var ce *CorrelationError
	_, err := Propagate([]float64{1, 1}, []float64{1, 1}, [][]float64{{1, 2}, {2, 1}})
	if !errors.As(err, &ce) {
		t.Fatalf("want CorrelationError, got %v", err)
	}
}

func TestInvalidStdDev(t *testing.T) {
	for _, u := range []float64{-1, math.Inf(1), math.NaN()} {
		_, err := NewMeasured(1, u)
		var se *StdDevError
		if !errors.As(err, &se) || !strings.Contains(err.Error(), "std_dev") {
			t.Fatalf("u=%v err=%v", u, err)
		}
		_, err = PropagateMeasured(1, []float64{1}, []Measured{{1, u}}, []string{"t"}, nil)
		if !errors.As(err, &se) || se.Input != "t" || !errors.Is(err, ErrInvalidInput) {
			t.Fatalf("u=%v err=%v", u, err)
		}
	}
}

func TestRangeBoundaries(t *testing.T) {
	w, err := CheckRange("t", Measured{51, 1}, 50, 100)
	if err != nil || w == nil || w.Kind != "near_limit" || w.Input != "t" {
		t.Fatalf("%v %v", w, err)
	}
	u := Uncertain{Value: 1, StdDev: 0.1, Warning: w}
	if !strings.Contains(u.String(), "near_limit") || !strings.Contains(u.String(), "t") {
		t.Fatal(u.String())
	}
	w, err = CheckRange("t", Measured{75, 1}, 50, 100)
	if w != nil || err != nil {
		t.Fatal("unexpected", w, err)
	}
	_, err = CheckRange("t", Measured{49, 1}, 50, 100)
	var ie *InvalidInputError
	if !errors.As(err, &ie) {
		t.Fatalf("%v", err)
	}
}

func TestSeamCornerAndJump(t *testing.T) {
	u := []float64{1, 1}
	base := Propagated{Output: Uncertain{Value: 5, StdDev: 1}, Gradient: []float64{1, 0}}
	sides := [][]float64{{1, 0}, {3, 4}}
	// largest side u = 5; step 0.05 <= 0.05 is a corner
	got, err := ApplySeams(base, u, nil, Seam{Input: "t", Decider: 10, Location: 10.5, StdDev: 1, Step: 0.05, Sides: sides})
	if err != nil || got.Output.Err != nil || got.Output.Warning == nil || got.Output.Warning.Kind != "near_limit" {
		t.Fatalf("%+v %v", got, err)
	}
	if math.Abs(got.Output.StdDev-5.05) > 1e-12 || math.Abs(got.Gradient[1]-4*5.05/5) > 1e-12 {
		t.Fatalf("%+v", got)
	}
	// zero uncertainty, zero step: corner with zero std dev
	z, err := ApplySeams(base, []float64{0, 0}, nil, Seam{Input: "t", Decider: 1, Location: 1, StdDev: 0, Sides: sides})
	if err != nil || z.Output.Err != nil || z.Output.StdDev != 1 && z.Output.StdDev != 0 {
		t.Fatalf("%+v", z)
	}
	// jump
	j, err := ApplySeams(base, u, nil, Seam{Input: "t", Decider: 10, Location: 10.5, StdDev: 1, Step: 0.06, Sides: sides})
	if err != nil || j.Output.Err == nil || !math.IsNaN(j.Output.StdDev) || !errors.Is(j.Output.Err, ErrNoValue) {
		t.Fatalf("%+v", j)
	}
	if AllUnavailable(j.Output, got.Output) != nil || AllUnavailable(j.Output) == nil {
		t.Fatal("AllUnavailable")
	}
	// far seam changes nothing
	f, err := ApplySeams(base, u, nil, Seam{Input: "t", Decider: 0, Location: 10, StdDev: 1, Step: 9, Sides: sides})
	if err != nil || f.Output != base.Output {
		t.Fatal("far seam changed result")
	}
}
