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
	for n, fn := range map[string]func(*Fluid[T], T) (T, error){"virial_b": VirialB[T], "virial_c": VirialC[T], "virial_b_dt": VirialBDt[T], "joule_thomson_zero_density": JouleThomsonZeroDensity[T]} {
		file := ""
		if n == "virial_b_dt" || n == "joule_thomson_zero_density" {
			file = "virial_dt"
		}
		runReplay[T](t, file, n, func(a []T) (T, error) { f := fluidData[T](float64(a[0])); return fn(&f, a[1]) })
	}
	runReplay[T](t, "", "boyle_temperature", func(a []T) (T, error) { f := fluidData[T](float64(a[0])); return BoyleTemperature(&f, a[1], a[2]) })
	runReplay[T](t, "virial_dt", "joule_thomson_inversion_zero_density", func(a []T) (T, error) {
		f := fluidData[T](float64(a[0]))
		return JouleThomsonInversionZeroDensity(&f, 100, 4000)
	})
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
}

// Given nonfinite coefficients, when validated, then NoValue is returned and signed zero survives.
func TestVirialNonfiniteCoefficient(t *testing.T) {
	for _, v := range []float64{math.Inf(1), math.NaN()} {
		requireFluid(t, errorMatches("NoValue", resultError(finiteResult(v, nil))))
		requireFluid(t, errorMatches("NoValue", resultError(finiteResult(float32(v), nil))))
	}
	z := must(finiteResult(math.Copysign(0, -1), nil))
	requireFluid(t, math.Signbit(z))
}
