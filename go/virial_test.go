package helmholtz

import (
	"io/fs"
	"math"
	"os"
	"regexp"
	"strings"
	"testing"
)

func virialReplays[T Float](t *testing.T) {
	for _, n := range []string{"virial_b", "virial_c", "boyle_temperature", "virial_b_dt", "joule_thomson_zero_density", "joule_thomson_inversion_zero_density"} {
		path := "../tests/fixtures/" + fileOf[T]()
		if n == "virial_b_dt" || strings.HasPrefix(n, "joule_") {
			path = "../tests/data/virial_dt"
			if is32[T]() {
				path += "_f32"
			}
			path += ".tsv"
		}
		r := replayFile[T](t, path, n, func(a []T) (T, error) {
			f := fluidData[T](float64(a[0]))
			switch n {
			case "virial_b":
				return VirialB(&f, a[1])
			case "virial_c":
				return VirialC(&f, a[1])
			case "boyle_temperature":
				return BoyleTemperature(&f, a[1], a[2])
			case "virial_b_dt":
				return VirialBDt(&f, a[1])
			case "joule_thomson_zero_density":
				return JouleThomsonZeroDensity(&f, a[1])
			default:
				return JouleThomsonInversionZeroDensity(&f, 100, 4000)
			}
		})
		t.Logf("%s %s: %+v", path, n, r)
		want := map[string]int{"virial_b": 14, "virial_c": 14, "boyle_temperature": 6, "virial_b_dt": 28, "joule_thomson_zero_density": 28, "joule_thomson_inversion_zero_density": 2}
		requireFluid(t, r.Rows == want[n])
	}
}

// Given generated references, when virial functions run in both types, then all retained rows pass.
func TestBoyleTemperatureVirialReplay(t *testing.T) {
	virialReplays[float64](t)
	virialReplays[float32](t)
}

// Given public Rust modules, when names are collected, then every function has a typed Go port.
func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	ports := map[string]any{
		"ancillary_pressure": AncillaryPressure[float64], "ancillary_liquid_density": AncillaryLiquidDensity[float64], "ancillary_vapor_density": AncillaryVaporDensity[float64],
		"surface_tension": SurfaceTension[float64], "surface_tension_dt": SurfaceTensionDt[float64], "ancillary_pressure_dt": AncillaryPressureDt[float64], "ancillary_liquid_density_dt": AncillaryLiquidDensityDt[float64], "ancillary_vapor_density_dt": AncillaryVaporDensityDt[float64],
		"density_pt": DensityPt[float64], "spinodal_densities": SpinodalDensities[float64], "alpha0": Alpha0[float64], "sinh_cosh_terms": SinhCoshTerms[float64],
		"power_terms": PowerTerms[float64], "gauss_terms": GaussTerms[float64], "nonanalytic_terms": NonanalyticTerms[float64], "alphar": Alphar[float64], "double_exp_terms": DoubleExpTerms[float64],
		"state": NewState[float64], "state_derived": NewStateDerived[float64], "saturation_t": SaturationT[float64], "vaporization": NewVaporization[float64], "saturation_slopes": NewSaturationSlopes[float64],
		"saturation_p": NewSaturationP[float64], "ancillary_temperature": AncillaryTemperature[float64], "saturation_p_from_ancillary": SaturationPFromAncillary[float64],
		"flash_pt": FlashPt[float64], "flash_ph": FlashPh[float64], "flash_ps": FlashPs[float64], "flash_tq": FlashTq[float64], "flash_pq": FlashPq[float64], "flash_trho": FlashTrho[float64],
		"virial_b": VirialB[float64], "virial_c": VirialC[float64], "boyle_temperature": BoyleTemperature[float64], "virial_b_dt": VirialBDt[float64], "joule_thomson_zero_density": JouleThomsonZeroDensity[float64], "joule_thomson_inversion_zero_density": JouleThomsonInversionZeroDensity[float64],
	}
	names := map[string]bool{}
	pattern := regexp.MustCompile(`(?m)^pub fn ([a-z0-9_]+)`)
	for _, m := range []string{"ancillary", "density", "flash", "ideal", "residual", "saturation", "saturation_p", "state", "virial"} {
		b := must(fs.ReadFile(os.DirFS("../src"), m+".rs"))
		code, _, _ := strings.Cut(string(b), "#[cfg(test)]")
		for _, match := range pattern.FindAllStringSubmatch(code, -1) {
			names[match[1]] = true
			if ports[match[1]] == nil {
				t.Errorf("missing Go port: %s", match[1])
			}
		}
	}
	for n := range ports {
		if !names[n] {
			t.Errorf("no public Rust function: %s", n)
		}
	}
	requireFluid(t, len(names) == 37)
}

// Given nonfinite coefficients, when validated, then NoValue is returned and signed zero survives.
func TestVirialNonfiniteCoefficient(t *testing.T) {
	for _, v := range []float64{math.Inf(1), math.NaN()} {
		requireFluid(t, errorMatches("NoValue", resultError(virialFinite(v))))
		requireFluid(t, errorMatches("NoValue", resultError(virialFinite(float32(v)))))
	}
	z := must(virialFinite(math.Copysign(0, -1)))
	requireFluid(t, math.Signbit(z))
}

// Given dilute states, when expanded to rho^2, then Z agrees; Boyle and inversion roots zero their defining functions.
func TestBoyleTemperatureVirialProperties(t *testing.T) {
	for _, code := range []float64{1, 2} {
		f := fluidData[float64](code)
		for _, temp := range []float64{300, 1000, 3000} {
			step := 1e-5 * temp
			db := must(VirialBDt(&f, temp))
			diff := (must(VirialB(&f, temp+step)) - must(VirialB(&f, temp-step))) / (2 * step)
			requireFluid(t, math.Abs(diff-db) <= 1e-8*math.Max(math.Abs(db), 1e-12))
			if temp > 1000 {
				continue
			}
			rho := 1e-3 * f.RhoRed
			r := must(Alphar(&f.Residual, rho/f.RhoRed, f.TRed/temp))
			z := 1 + rho/f.RhoRed*r.AD
			series := 1 + must(VirialB(&f, temp))*rho + must(VirialC(&f, temp))*rho*rho
			requireFluid(t, math.Abs(z-series) <= 1e-8)
		}
	}
	f := fluidData[float64](1)
	bt := must(BoyleTemperature(&f, 300, 3000))
	requireFluid(t, math.Abs(must(VirialB(&f, bt))) <= 1e-12/f.RhoRed)
	inv := must(JouleThomsonInversionZeroDensity(&f, 100, 4000))
	requireFluid(t, math.Abs(must(JouleThomsonZeroDensity(&f, inv))) <= 1e-10)
	for _, fn := range []func(*Fluid[float64], float64, float64) (float64, error){BoyleTemperature[float64], JouleThomsonInversionZeroDensity[float64]} {
		for _, a := range [][2]float64{{3000, 300}, {400, 400}, {300, math.NaN()}, {300, math.Inf(1)}} {
			requireFluid(t, errorMatches("InvalidInput:t_hi", resultError(fn(&f, a[0], a[1]))))
		}
		requireFluid(t, errorMatches("InvalidInput:t_lo", resultError(fn(&f, math.NaN(), 300))))
		requireFluid(t, errorMatches("NoValue", resultError(fn(&f, 100, 200))))
	}
	for _, fn := range []func(*Fluid[float64], float64) (float64, error){VirialB[float64], VirialC[float64], VirialBDt[float64], JouleThomsonZeroDensity[float64]} {
		for _, v := range []float64{0, math.NaN()} {
			requireFluid(t, errorMatches("InvalidInput:t", resultError(fn(&f, v))))
		}
	}
}
