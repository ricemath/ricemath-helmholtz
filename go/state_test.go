package helmholtz

import (
	"errors"
	"testing"

	"github.com/ricemath/ricemath-helmholtz-rust/go/internal/fixture"
)

func stateReplay[T Float](t *testing.T) {
	for _, name := range []string{"state", "state_derived"} {
		path, rows, bad := "../tests/fixtures/"+fileOf[T](), 940, 17
		if name == "state_derived" {
			path, rows, bad = "../tests/data/state_derived"+map[bool]string{true: "_f32.tsv", false: ".tsv"}[is32[T]()], 429, 3
		}
		one := func(a []T) (T, error) {
			f := fluidData[T](float64(a[0]))
			if name == "state_derived" {
				s, err := NewStateDerived(&f, a[1], a[2])
				return s.ToArray()[index(float64(a[3]))], err
			}
			s, err := NewState(&f, a[1], a[2])
			return s.ToArray()[index(float64(a[3]))], err
		}
		strictStateErrors(t, path, name, one)
		r := replayFile(t, path, name, one)
		t.Logf("%s: %+v", name, r)
		requireFluid(t, r.Rows == rows && r.ErrorRows == bad && r.XRows == rows-bad)
	}
}

// Given both precisions, when replayed, then all state and response rows meet reference bounds.
func TestNewStateReplay(t *testing.T) {
	stateReplay[float64](t)
	stateReplay[float32](t)
}

// The shared replay helper groups solver failures; also verify their exact kinds.
func strictStateErrors[T Float](t *testing.T, path, name string, call func([]T) (T, error)) {
	t.Helper()
	for _, r := range must(fixture.Read(path)).Rows {
		if r[0] != name || r[8] == "-" {
			continue
		}
		var args []T
		for _, v := range r[1:8] {
			if v != "-" {
				args = append(args, T(number(v)))
			}
		}
		_, err := call(args)
		if kind := map[string]error{"NoValue": ErrNoValue, "NoConvergence": ErrNoConvergence}[r[8]]; kind != nil {
			requireFluid(t, errors.Is(err, kind))
		} else {
			requireFluid(t, errorMatches(r[8], err))
		}
	}
}
