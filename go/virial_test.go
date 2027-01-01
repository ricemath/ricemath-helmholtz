package helmholtz

import (
	"io/fs"
	"math"
	"regexp"
	"strings"
	"testing"
)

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
	// Rust functions for numbers with an uncertainty that Go does not have yet. The Go row for
	// uncertain numbers empties this list.
	pendingGo := map[string]bool{}
	for _, name := range []string{
		"ancillary_pressure_u",
		"ancillary_pressure_u_f32",
		"ancillary_pressure_propagate",
		"ancillary_pressure_dt_u",
		"ancillary_pressure_dt_u_f32",
		"ancillary_pressure_dt_propagate",
		"ancillary_liquid_density_u",
		"ancillary_liquid_density_u_f32",
		"ancillary_liquid_density_propagate",
		"ancillary_liquid_density_dt_u",
		"ancillary_liquid_density_dt_u_f32",
		"ancillary_liquid_density_dt_propagate",
		"ancillary_vapor_density_u",
		"ancillary_vapor_density_u_f32",
		"ancillary_vapor_density_propagate",
		"ancillary_vapor_density_dt_u",
		"ancillary_vapor_density_dt_u_f32",
		"ancillary_vapor_density_dt_propagate",
		"surface_tension_u",
		"surface_tension_u_f32",
		"surface_tension_propagate",
		"surface_tension_dt_u",
		"surface_tension_dt_u_f32",
		"surface_tension_dt_propagate",
	} {
		pendingGo[name] = true
	}
	page := string(must(fs.ReadFile(repoDir(t, "go"), "README.md")))
	_, table, found := strings.Cut(page, "## Forms with uncertainty that are not in this language yet\n")
	requireFluid(t, found)
	table, _, _ = strings.Cut(table, "\n## ")
	for _, match := range regexp.MustCompile("(?m)^\\| `([a-z0-9_]+)` ").FindAllStringSubmatch(table, -1) {
		name := match[1]
		base := strings.TrimSuffix(strings.TrimSuffix(name, "_u"), "_propagate")
		requireFluid(t, base != name && ports[base] != nil && ports[name] == nil && !pendingGo[name])
		pendingGo[name] = true
	}
	pattern := regexp.MustCompile(`(?m)^pub fn ([a-z0-9_]+)`)
	seenPending := map[string]bool{}
	for _, m := range []string{"ancillary", "density", "flash", "ideal", "residual", "saturation", "saturation_p", "state", "virial"} {
		b := must(fs.ReadFile(repoDir(t, "src"), m+".rs"))
		code, _, _ := strings.Cut(string(b), "#[cfg(test)]")
		for _, match := range pattern.FindAllStringSubmatch(code, -1) {
			if pendingGo[match[1]] {
				requireFluid(t, ports[match[1]] == nil)
				seenPending[match[1]] = true
				continue
			}
			requireFluid(t, ports[match[1]] != nil)
			delete(ports, match[1])
		}
	}
	requireFluid(t, len(ports) == 0)
	requireFluid(t, len(seenPending) == len(pendingGo))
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
