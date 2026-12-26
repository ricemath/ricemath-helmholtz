package helmholtz

import (
	"math"
	"os"
	"strings"
	"testing"
)

var iceByName = map[string]IceForm{"Ih": IceIh, "III": IceIII, "V": IceV, "VI": IceVI, "VII": IceVII}

// Given the reference rows, when melting and sublimation are propagated, then the gradient and
// standard deviation agree and the value has the bits of the plain call.
func TestWaterMeltingUncertainReplay(t *testing.T) {
	data, err := os.ReadFile(repoPath(t, "tests/data/uncertain_reference.tsv"))
	if err != nil {
		t.Fatal(err)
	}
	rows := 0
	for _, line := range strings.Split(string(data), "\n") {
		if !strings.HasPrefix(line, "wat\tmelting_pressure_") && !strings.HasPrefix(line, "wat\tsublimation_pressure") {
			continue
		}
		f := strings.Split(line, "\t")
		tv, u, g, want := number(f[2]), number(f[3]), number(f[4]), number(f[5])
		var plain float64
		var r Uncertain
		var p Propagated
		if ice, ok := iceByName[strings.TrimPrefix(f[1], "melting_pressure_")]; ok && strings.HasPrefix(f[1], "melting") {
			plain, err = MeltingPressure(ice, tv)
			if err != nil {
				t.Fatalf("%s: plain: %v", line, err)
			}
			r, err = MeltingPressureU(ice, Measured{tv, u})
			if err == nil {
				p, err = MeltingPressurePropagate(ice, []float64{tv}, []float64{u}, nil)
			}
		} else {
			plain, err = SublimationPressure(tv)
			if err != nil {
				t.Fatalf("%s: plain: %v", line, err)
			}
			r, err = SublimationPressureU(Measured{tv, u})
			if err == nil {
				p, err = SublimationPressurePropagate([]float64{tv}, []float64{u}, nil)
			}
		}
		if err != nil {
			t.Fatalf("%s: %v", line, err)
		}
		if math.Abs(r.StdDev-want) > 1e-9*math.Abs(want) || math.Abs(p.Gradient[0]-g) > 1e-9*math.Abs(g) {
			t.Fatalf("%s: got sd %v grad %v", line, r.StdDev, p.Gradient)
		}
		if math.Float64bits(r.Value) != math.Float64bits(plain) || math.Float64bits(p.Output.Value) != math.Float64bits(plain) {
			t.Fatalf("%s: nominal bits differ", line)
		}
		rows++
	}
	if rows != 36 {
		t.Fatalf("rows = %d", rows)
	}
}

// Given t near an end of the range, then near_limit; given t outside, then an input error;
// given a 1 by 1 correlation, then it is accepted; given a bad one, an error.
func TestWaterMeltingEdges(t *testing.T) {
	r, err := MeltingPressureU(IceIh, Measured{251.2, 0.5})
	if err != nil || r.Warning == nil || r.Warning.Kind != WarningNearLimit || r.Warning.Input != "t" {
		t.Fatalf("near limit: %v %v", r, err)
	}
	r, err = SublimationPressureU(Measured{230, 0.5})
	if err != nil || r.Warning != nil {
		t.Fatalf("%v %v", r, err)
	}
	if _, err = MeltingPressureU(IceIII, Measured{300, 0.5}); err == nil {
		t.Fatal("want range error")
	}
	if _, err = SublimationPressureU(Measured{math.NaN(), 0.5}); err == nil {
		t.Fatal("want NaN error")
	}
	if _, err = SublimationPressurePropagate([]float64{230}, []float64{0.5}, [][]float64{{1}}); err != nil {
		t.Fatal(err)
	}
	if _, err = SublimationPressurePropagate([]float64{230}, []float64{0.5}, [][]float64{{2}}); err == nil {
		t.Fatal("want correlation error")
	}
	if _, err = SublimationPressurePropagate([]float64{230, 1}, []float64{0.5}, nil); err == nil {
		t.Fatal("want length error")
	}
}
