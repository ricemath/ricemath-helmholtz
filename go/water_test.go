package helmholtz

import (
	"errors"
	"math"
	"os"
	"strconv"
	"strings"
	"testing"
)

func tsvRows(t *testing.T, rel, function string) [][]string {
	t.Helper()
	data, err := os.ReadFile(repoPath(t, rel))
	if err != nil {
		t.Fatal(err)
	}
	var rows [][]string
	for line := range strings.SplitSeq(string(data), "\n") {
		f := strings.Split(line, "\t")
		if len(f) > 1 && f[0] == function {
			rows = append(rows, f)
		}
	}
	if len(rows) == 0 {
		t.Fatalf("%s: no rows in %s", function, rel)
	}
	return rows
}

func num(t *testing.T, s string) float64 {
	t.Helper()
	v, err := strconv.ParseFloat(s, 64)
	if err != nil {
		t.Fatal(err)
	}
	return v
}

func waterRelClose(got, want, tol float64) bool {
	return math.Abs(got-want) <= tol*math.Abs(want)
}

// Given the rows of tests/data/water_viscosity.tsv, when WaterViscosity and WaterViscosityEnhanced
// run, then they match the reference at the tolerance of the Rust test.
func TestWaterViscosityMatchesReference(t *testing.T) {
	for _, name := range []string{"water_viscosity", "water_viscosity_enhanced"} {
		for _, f := range tsvRows(t, "tests/data/water_viscosity.tsv", name) {
			tt, rho, d, dr := num(t, f[1]), num(t, f[2]), num(t, f[3]), num(t, f[4])
			want, tol64, tol32 := num(t, f[5]), num(t, f[7]), num(t, f[8])
			var got, got32 float64
			var err, err32 error
			if name == "water_viscosity" {
				got, err = WaterViscosity(tt, rho)
				var g float32
				g, err32 = WaterViscosity(float32(tt), float32(rho))
				got32 = float64(g)
			} else {
				got, err = WaterViscosityEnhanced(tt, rho, d, dr)
				var g float32
				g, err32 = WaterViscosityEnhanced(float32(tt), float32(rho), float32(d), float32(dr))
				got32 = float64(g)
			}
			if err != nil || err32 != nil {
				t.Fatalf("%s %v: %v %v", name, f[1:5], err, err32)
			}
			if !waterRelClose(got, want, tol64) || !waterRelClose(got32, want, tol32*10) {
				t.Errorf("%s %v: got %v / %v, want %v", name, f[1:5], got, got32, want)
			}
		}
	}
}

// Given an invalid input, when a water viscosity function runs, then it returns an invalid-input error.
func TestWaterViscosityInvalid(t *testing.T) {
	for _, bad := range []float64{math.NaN(), math.Inf(1), -1} {
		if _, err := WaterViscosity(298.15, bad); !errors.Is(err, ErrInvalidInput) {
			t.Errorf("rho %v: %v", bad, err)
		}
		if _, err := WaterViscosityEnhanced(647.35, 322, bad, 0); !errors.Is(err, ErrInvalidInput) {
			t.Errorf("drho_dp %v: %v", bad, err)
		}
	}
	if _, err := WaterViscosity(0.0, 0); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("t 0: %v", err)
	}
}

// Given the rows of tests/data/water_conductivity.tsv, when WaterConductivity and
// WaterConductivityEnhanced run, then they match the reference at the tolerance of the Rust test.
func TestWaterConductivityMatchesReference(t *testing.T) {
	for _, name := range []string{"water_conductivity", "water_conductivity_enhanced"} {
		for _, f := range tsvRows(t, "tests/data/water_conductivity.tsv", name) {
			tt, rho := num(t, f[1]), num(t, f[2])
			c := WaterConductivityCritical[float64]{
				Cp: num(t, f[3]), Cv: num(t, f[4]), Viscosity: num(t, f[5]),
				DrhoDp: num(t, f[6]), DrhoDpRef: num(t, f[7]),
			}
			c32 := WaterConductivityCritical[float32]{
				Cp: float32(c.Cp), Cv: float32(c.Cv), Viscosity: float32(c.Viscosity),
				DrhoDp: float32(c.DrhoDp), DrhoDpRef: float32(c.DrhoDpRef),
			}
			want, tol64, tol32 := num(t, f[8]), num(t, f[10]), num(t, f[11])
			var got, got32 float64
			var err, err32 error
			var g float32
			if name == "water_conductivity" {
				got, err = WaterConductivity(tt, rho)
				g, err32 = WaterConductivity(float32(tt), float32(rho))
			} else {
				got, err = WaterConductivityEnhanced(tt, rho, c)
				g, err32 = WaterConductivityEnhanced(float32(tt), float32(rho), c32)
			}
			got32 = float64(g)
			if err != nil || err32 != nil {
				t.Fatalf("%s %v: %v %v", name, f[1:8], err, err32)
			}
			if !waterRelClose(got, want, tol64) || !waterRelClose(got32, want, tol32*10) {
				t.Errorf("%s %v: got %v / %v, want %v", name, f[1:8], got, got32, want)
			}
		}
	}
}

// Given an invalid input, when a water conductivity function runs, then it returns an invalid-input error.
func TestWaterConductivityInvalid(t *testing.T) {
	good := WaterConductivityCritical[float64]{Cp: 4200, Cv: 4000, Viscosity: 1e-3}
	if _, err := WaterConductivity(298.15, -1.0); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("rho: %v", err)
	}
	bad := good
	bad.Cv = 5000
	if _, err := WaterConductivityEnhanced(298.15, 998, bad); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("cv above cp: %v", err)
	}
	bad = good
	bad.Viscosity = math.NaN()
	if _, err := WaterConductivityEnhanced(298.15, 998, bad); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("viscosity: %v", err)
	}
}

// Given the rows of tests/data/water_melting.tsv, when MeltingPressure and SublimationPressure run,
// then values match the reference and the error rows give an invalid-input error on t.
func TestMeltingAndSublimationMatchReference(t *testing.T) {
	forms := map[string]IceForm{"Ih": IceIh, "III": IceIII, "V": IceV, "VI": IceVI, "VII": IceVII}
	for _, name := range []string{"melting_pressure", "sublimation_pressure"} {
		for _, f := range tsvRows(t, "tests/data/water_melting.tsv", name) {
			tt := num(t, f[2])
			var got float64
			var err error
			if name == "melting_pressure" {
				got, err = MeltingPressure(forms[f[1]], tt)
			} else {
				got, err = SublimationPressure(tt)
			}
			if f[3] != "-" {
				if !errors.Is(err, ErrInvalidInput) {
					t.Errorf("%s %v: err %v, want invalid input", name, f[1:3], err)
				}
				continue
			}
			want, tol := num(t, f[4]), num(t, f[5])
			if err != nil || !waterRelClose(got, want, tol*8) {
				t.Errorf("%s %v: got %v (%v), want %v", name, f[1:3], got, err, want)
			}
			var g32 float32
			if name == "melting_pressure" {
				g32, err = MeltingPressure(forms[f[1]], float32(tt))
			} else {
				g32, err = SublimationPressure(float32(tt))
			}
			if err != nil || !waterRelClose(float64(g32), want, num(t, f[6])*10) {
				t.Errorf("%s f32 %v: got %v (%v), want %v", name, f[1:3], g32, err, want)
			}
		}
	}
	if _, err := MeltingPressure(IceForm(9), 260.0); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("bad ice: %v", err)
	}
}
