package helmholtz

import (
	"math"
	"testing"
)

// An overflow in the combined standard deviation gives the true value or an error, never 0.
func TestPropagateOverflowIsNeverZero(t *testing.T) {
	// The term for input 0 has deviation 0 and is skipped; the rest is 1.
	s, err := Propagate([]float64{1e200, 1}, []float64{0, 1}, nil)
	if err != nil || s != 1 {
		t.Fatalf("zero deviation: got %v, %v; want 1", s, err)
	}
	r := [][]float64{{1, -0.5}, {-0.5, 1}}
	s, err = Propagate([]float64{1e200, 1e200}, []float64{1, 1}, r)
	if err != nil || s == 0 || math.Abs(s-1e200)/1e200 > 1e-12 {
		t.Fatalf("negative correlation: got %v, %v; want 1e200", s, err)
	}
	s, err = Propagate([]float64{3, 4}, []float64{1, 1}, nil)
	if err != nil || math.Abs(s-5) > 1e-12 {
		t.Fatalf("ordinary: got %v, %v; want 5", s, err)
	}
	if _, err = Propagate([]float64{1e300, 1e300}, []float64{1e300, 1e300}, r); err == nil {
		t.Fatalf("unrepresentable overflow: want an error, not a value")
	}
}
