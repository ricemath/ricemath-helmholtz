package helmholtz

import (
	"errors"
	"math"
	"os"
	"strings"
	"testing"
)

// Given tests/data/uncertain_reference.tsv, when MeltingPressureU, MeltingPressurePropagate,
// SublimationPressureU and SublimationPressurePropagate run on every wat row, then the value
// has the bits of the plain call and the gradient and standard deviation match the reference.
func TestWaterMeltingAndSublimationUncertainReference(t *testing.T) {
	data, err := os.ReadFile(repoPath(t, "tests/data/uncertain_reference.tsv"))
	if err != nil {
		t.Fatal(err)
	}
	forms := map[string]IceForm{"Ih": IceIh, "III": IceIII, "V": IceV, "VI": IceVI, "VII": IceVII}
	rows := 0
	for line := range strings.SplitSeq(string(data), "\n") {
		if !strings.HasPrefix(line, "wat\t") {
			continue
		}
		f := strings.Split(line, "\t")
		tt, u, wantG, wantSD := num(t, f[2]), num(t, f[3]), num(t, f[4]), num(t, f[5])
		var plain float64
		var ru Uncertain
		var rp Propagated
		if iceName, ok := strings.CutPrefix(f[1], "melting_pressure_"); ok {
			ice := forms[iceName]
			plain, err = MeltingPressure(ice, tt)
			if err != nil {
				t.Fatal(err)
			}
			ru, err = MeltingPressureU(ice, Measured{Value: tt, StdDev: u})
			if err != nil {
				t.Fatal(err)
			}
			rp, err = MeltingPressurePropagate(ice, []float64{tt}, []float64{u}, nil)
		} else {
			plain, err = SublimationPressure(tt)
			if err != nil {
				t.Fatal(err)
			}
			ru, err = SublimationPressureU(Measured{Value: tt, StdDev: u})
			if err != nil {
				t.Fatal(err)
			}
			rp, err = SublimationPressurePropagate([]float64{tt}, []float64{u}, nil)
		}
		if err != nil {
			t.Fatal(err)
		}
		if math.Float64bits(ru.Value) != math.Float64bits(plain) || math.Float64bits(rp.Output.Value) != math.Float64bits(plain) {
			t.Errorf("%s: value bits differ from plain", line)
		}
		if !waterRelClose(ru.StdDev, wantSD, 1e-9) || !waterRelClose(rp.Output.StdDev, wantSD, 1e-9) {
			t.Errorf("%s: std_dev got %v / %v, want %v", line, ru.StdDev, rp.Output.StdDev, wantSD)
		}
		if !waterRelClose(rp.Gradient[0], wantG, 1e-9) {
			t.Errorf("%s: gradient got %v, want %v", line, rp.Gradient[0], wantG)
		}
		rows++
	}
	if rows != 36 {
		t.Fatalf("checked %d wat rows, want 36", rows)
	}
}

func checkWaterGrad(t *testing.T, name string, plain float64, ru Uncertain, rp Propagated, x []float64, eval func([]float64) float64) {
	t.Helper()
	if math.Float64bits(ru.Value) != math.Float64bits(plain) || math.Float64bits(rp.Output.Value) != math.Float64bits(plain) {
		t.Errorf("%s: value bits differ from plain", name)
	}
	if !(ru.StdDev > 0 && isFinite(ru.StdDev)) || math.Abs(ru.StdDev-rp.Output.StdDev) > 1e-12*ru.StdDev {
		t.Errorf("%s: bad std_dev %v vs %v", name, ru.StdDev, rp.Output.StdDev)
	}
	for i := range x {
		h := math.Max(1e-6*math.Abs(x[i]), 1e-9)
		xp, xm := append([]float64(nil), x...), append([]float64(nil), x...)
		xp[i] += h
		xm[i] -= h
		fd := (eval(xp) - eval(xm)) / (2 * h)
		if math.Abs(rp.Gradient[i]-fd) > 1e-5*math.Abs(fd)+1e-12 {
			t.Errorf("%s grad[%d]: got %v, fd %v", name, i, rp.Gradient[i], fd)
		}
	}
}

// Given the water viscosity functions, when their U and Propagate forms run, then their
// value bits match the plain call, every partial derivative matches a central difference,
// and exact inputs give standard deviation 0.
func TestWaterViscosityUncertain(t *testing.T) {
	vx := []float64{400, 900}
	vu := []float64{0.5, 2}
	vp, err := WaterViscosity(vx[0], vx[1])
	if err != nil {
		t.Fatal(err)
	}
	vru, err := WaterViscosityU(Measured{vx[0], vu[0]}, Measured{vx[1], vu[1]})
	if err != nil {
		t.Fatal(err)
	}
	vrp, err := WaterViscosityPropagate(vx, vu, nil)
	if err != nil {
		t.Fatal(err)
	}
	checkWaterGrad(t, "WaterViscosity", vp, vru, vrp, vx, func(a []float64) float64 {
		v, _ := WaterViscosity(a[0], a[1])
		return v
	})
	if ex, err := WaterViscosityU(Exact(vx[0]), Exact(vx[1])); err != nil || ex.StdDev != 0 {
		t.Errorf("WaterViscosity exact: %v %v", ex, err)
	}

	vex := []float64{647.35, 322, 1e-3, 1e-5}
	veu := []float64{0.05, 1, 1e-5, 1e-7}
	vep, err := WaterViscosityEnhanced(vex[0], vex[1], vex[2], vex[3])
	if err != nil {
		t.Fatal(err)
	}
	veru, err := WaterViscosityEnhancedU(Measured{vex[0], veu[0]}, Measured{vex[1], veu[1]}, Measured{vex[2], veu[2]}, Measured{vex[3], veu[3]})
	if err != nil {
		t.Fatal(err)
	}
	verp, err := WaterViscosityEnhancedPropagate(vex, veu, nil)
	if err != nil {
		t.Fatal(err)
	}
	checkWaterGrad(t, "WaterViscosityEnhanced", vep, veru, verp, vex, func(a []float64) float64 {
		v, _ := WaterViscosityEnhanced(a[0], a[1], a[2], a[3])
		return v
	})
}

// Given the water conductivity functions, when their U and Propagate forms run, then their
// value bits match the plain call and every partial derivative matches a central difference.
func TestWaterConductivityUncertain(t *testing.T) {
	cx := []float64{400, 900}
	cu := []float64{0.5, 2}
	cp, err := WaterConductivity(cx[0], cx[1])
	if err != nil {
		t.Fatal(err)
	}
	cru, err := WaterConductivityU(Measured{cx[0], cu[0]}, Measured{cx[1], cu[1]})
	if err != nil {
		t.Fatal(err)
	}
	crp, err := WaterConductivityPropagate(cx, cu, nil)
	if err != nil {
		t.Fatal(err)
	}
	checkWaterGrad(t, "WaterConductivity", cp, cru, crp, cx, func(a []float64) float64 {
		v, _ := WaterConductivity(a[0], a[1])
		return v
	})

	cex := []float64{400, 900, 4200, 3800, 2.5e-4, 1e-6, 1e-7}
	ceu := []float64{0.5, 2, 10, 10, 1e-6, 1e-8, 1e-9}
	cep, err := WaterConductivityEnhanced(cex[0], cex[1], WaterConductivityCritical[float64]{
		Cp: cex[2], Cv: cex[3], Viscosity: cex[4], DrhoDp: cex[5], DrhoDpRef: cex[6],
	})
	if err != nil {
		t.Fatal(err)
	}
	ceru, err := WaterConductivityEnhancedU(Measured{cex[0], ceu[0]}, Measured{cex[1], ceu[1]}, WaterConductivityCriticalU{
		Cp: Measured{cex[2], ceu[2]}, Cv: Measured{cex[3], ceu[3]}, Viscosity: Measured{cex[4], ceu[4]},
		DrhoDp: Measured{cex[5], ceu[5]}, DrhoDpRef: Measured{cex[6], ceu[6]},
	})
	if err != nil {
		t.Fatal(err)
	}
	cerp, err := WaterConductivityEnhancedPropagate(cex, ceu, nil)
	if err != nil {
		t.Fatal(err)
	}
	checkWaterGrad(t, "WaterConductivityEnhanced", cep, ceru, cerp, cex, func(a []float64) float64 {
		v, _ := WaterConductivityEnhanced(a[0], a[1], WaterConductivityCritical[float64]{
			Cp: a[2], Cv: a[3], Viscosity: a[4], DrhoDp: a[5], DrhoDpRef: a[6],
		})
		return v
	})
}

// Given invalid inputs, when the Go water uncertain functions run, then they return invalid-input errors.
func TestWaterUncertainInvalid(t *testing.T) {
	if _, err := WaterViscosityU(Measured{298.15, -1}, Exact(998)); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("bad std_dev: %v", err)
	}
	if _, err := WaterViscosityPropagate([]float64{298.15}, []float64{0.5}, nil); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("wrong len: %v", err)
	}
	if _, err := WaterConductivityU(Exact(0), Exact(998)); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("t=0: %v", err)
	}
	if _, err := MeltingPressureU(IceForm(9), Exact(260)); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("bad ice: %v", err)
	}
	if _, err := SublimationPressureU(Measured{300, 0.5}); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("t out of range: %v", err)
	}
}
