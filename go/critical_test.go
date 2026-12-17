package helmholtz

import (
	"math"
	"testing"

	"ricemath.com/helmholtz/internal/fixture"
)

func criticalTable(t *testing.T) [][]string {
	return must(fixture.Read(repoPath(t, "tests/data/critical_point.tsv"))).Rows
}

func relClose(got, want, tol float64) bool { return math.Abs(got/want-1) < tol }

func criticalPointReplay[T Float](t *testing.T, tol float64) {
	count := 0
	for _, r := range criticalTable(t) {
		if r[0] != "critical_point" {
			continue
		}
		f := fluidData[T](number(r[1]))
		c, err := NewCriticalPoint(&f, T(1.02)*f.TRed, T(1.04)*f.RhoRed)
		requireFluid(t, err == nil && c.P > 0 && c.Iterations >= 1 && c.Iterations <= 100)
		got := [2]T{c.T, c.Rho}[index(number(r[3]))]
		requireFluid(t, relClose(float64(got), number(r[4]), tol))
		count++
	}
	requireFluid(t, count >= 4)
}

// Given the critical-point fixture rows, when NewCriticalPoint runs, then T and Rho agree with Rust's bounds.
func TestNewCriticalPointReplay(t *testing.T) {
	criticalPointReplay[float64](t, 1e-9)
	criticalPointReplay[float32](t, 2e-2)
}

// Given a bad start, when NewCriticalPoint runs, then the first bad argument is named.
func TestNewCriticalPointRejectsBadStarts(t *testing.T) {
	f := fluidData[float64](1)
	for _, bad := range []float64{0, -1, math.NaN(), math.Inf(1)} {
		_, err := NewCriticalPoint(&f, bad, f.RhoRed)
		requireFluid(t, errorMatches("InvalidInput:t0", err))
		_, err = NewCriticalPoint(&f, f.TRed, bad)
		requireFluid(t, errorMatches("InvalidInput:rho0", err))
	}
	_, err := NewCriticalPoint(&f, f.TRed, 2*f.RhoMax)
	requireFluid(t, errorMatches("InvalidInput:rho0", err))
}

func spinodalStartReplay[T Float](t *testing.T, tol float64) {
	count := 0
	for _, r := range criticalTable(t) {
		if r[0] != "saturation_t_from_spinodal" {
			continue
		}
		f := fluidData[T](number(r[1]))
		s, err := SaturationTFromSpinodal(&f, T(number(r[2])))
		requireFluid(t, err == nil)
		got := [3]T{s.P, s.RhoL, s.RhoV}[index(number(r[3]))]
		requireFluid(t, relClose(float64(got), number(r[4]), tol))
		count++
	}
	requireFluid(t, count >= 18)
}

// Given the fixture rows, when SaturationTFromSpinodal runs, then P, RhoL and RhoV agree with Rust's bounds.
func TestSaturationTFromSpinodalReplay(t *testing.T) {
	spinodalStartReplay[float64](t, 1e-9)
	spinodalStartReplay[float32](t, 2e-2)
}

// Given ancillary fits, when SaturationTFromAncillary runs, then it equals SaturationT at the fit starts
// and agrees with the fixture.
func TestSaturationTFromAncillaryReplay(t *testing.T) {
	count := 0
	liquid, vapor := ancillarySet[float64](2), ancillarySet[float64](3)
	for _, r := range criticalTable(t) {
		if r[0] != "saturation_t_from_ancillary" {
			continue
		}
		f := fluidData[float64](number(r[1]))
		temp := number(r[2])
		got, err := SaturationTFromAncillary(&f, liquid, vapor, temp)
		rl := must(AncillaryLiquidDensity(liquid, f.TCrit, f.RhoCrit, temp))
		rv := must(AncillaryVaporDensity(vapor, f.TCrit, f.RhoCrit, temp))
		want, werr := SaturationT(&f, temp, rl, rv)
		requireFluid(t, got == want && (err == nil) == (werr == nil))
		if err == nil {
			requireFluid(t, relClose([3]float64{got.P, got.RhoL, got.RhoV}[index(number(r[3]))], number(r[4]), 1e-9))
			count++
		}
	}
	requireFluid(t, count > 0)
}

// Given bad temperatures, when the automatic starts run, then they fail (t named for the spinodal start).
func TestAutomaticStartsRejectBadTemperatures(t *testing.T) {
	f := fluidData[float64](1)
	for _, bad := range []float64{0, math.NaN(), f.TCrit} {
		_, err := SaturationTFromSpinodal(&f, bad)
		requireFluid(t, errorMatches("InvalidInput:t", err))
		_, err = SaturationTFromAncillary(&f, ancillarySet[float64](2), ancillarySet[float64](3), bad)
		requireFluid(t, err != nil)
	}
}
