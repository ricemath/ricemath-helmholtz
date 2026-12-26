package helmholtz

import (
	"math"
	"testing"
)

// fdGrad is the central finite-difference gradient of f at x.
func fdGrad(f func(x []float64) float64, x []float64) []float64 {
	g := make([]float64, len(x))
	for i := range x {
		h := 1e-5 * math.Abs(x[i])
		a, b := append([]float64(nil), x...), append([]float64(nil), x...)
		a[i] += h
		b[i] -= h
		g[i] = (f(a) - f(b)) / (2 * h)
	}
	return g
}

func near(a, b, rel float64) bool {
	return math.Abs(a-b) <= rel*math.Max(math.Abs(a), math.Abs(b))+1e-300
}

type trCase struct {
	name  string
	x     []float64
	plain func(x []float64) (float64, error)
	prop  func(x, u []float64, c [][]float64) (Propagated, error)
}

func trCases() []trCase {
	return []trCase{
		{
			"viscosity",
			[]float64{400, 900},
			func(x []float64) (float64, error) { return WaterViscosity(x[0], x[1]) }, WaterViscosityPropagate,
		},
		{
			"conductivity",
			[]float64{400, 900},
			func(x []float64) (float64, error) { return WaterConductivity(x[0], x[1]) }, WaterConductivityPropagate,
		},
		{
			"viscosity_enhanced",
			[]float64{640, 300, 3e-8, 1e-9},
			func(x []float64) (float64, error) { return WaterViscosityEnhanced(x[0], x[1], x[2], x[3]) }, WaterViscosityEnhancedPropagate,
		},
		{
			"conductivity_enhanced",
			[]float64{640, 300, 6000, 3000, 4e-5, 3e-8, 1e-9},
			func(x []float64) (float64, error) {
				return WaterConductivityEnhanced(x[0], x[1], x[2], x[3], x[4], x[5], x[6])
			}, WaterConductivityEnhancedPropagate,
		},
	}
}

// Given each water transport function, when propagated, then the value has the plain bits, the
// gradient matches finite differences of the plain call, and the variance uses the full gradient
// with a correlation matrix (one correlated case).
func TestWaterTransportGradientAndCorrelation(t *testing.T) {
	for _, c := range trCases() {
		n := len(c.x)
		u := make([]float64, n)
		for i := range u {
			u[i] = 0.001 * math.Abs(c.x[i])
		}
		p, err := c.prop(c.x, u, nil)
		if err != nil {
			t.Fatalf("%s: %v", c.name, err)
		}
		plain, perr := c.plain(c.x)
		if perr != nil {
			t.Fatalf("%s: plain: %v", c.name, perr)
		}
		if math.Float64bits(p.Output.Value) != math.Float64bits(plain) {
			t.Fatalf("%s: value bits differ", c.name)
		}
		fd := fdGrad(func(x []float64) float64 {
			v, perr := c.plain(x)
			if perr != nil {
				t.Fatalf("%s: plain: %v", c.name, perr)
			}
			return v
		}, c.x)
		if len(p.Gradient) != n {
			t.Fatalf("%s: gradient length %d", c.name, len(p.Gradient))
		}
		for i := range fd {
			if !near(p.Gradient[i], fd[i], 1e-5) && math.Abs(p.Gradient[i]-fd[i]) > 1e-9*math.Abs(plain)/math.Abs(c.x[i]) {
				t.Errorf("%s: gradient[%d] = %v, finite difference %v", c.name, i, p.Gradient[i], fd[i])
			}
		}
		// correlated: all pairs r = 0.5
		corr := make([][]float64, n)
		for i := range corr {
			corr[i] = make([]float64, n)
			for j := range corr[i] {
				corr[i][j] = 0.5
			}
			corr[i][i] = 1
		}
		pc, err := c.prop(c.x, u, corr)
		if err != nil {
			t.Fatalf("%s corr: %v", c.name, err)
		}
		want, werr := Propagate(p.Gradient, u, corr)
		if werr != nil {
			t.Fatalf("%s: propagate: %v", c.name, werr)
		}
		if !near(pc.Output.StdDev, want, 1e-12) || near(pc.Output.StdDev, p.Output.StdDev, 1e-9) {
			t.Errorf("%s: correlated sd %v want %v (independent %v)", c.name, pc.Output.StdDev, want, p.Output.StdDev)
		}
		if _, err := c.prop(c.x, u, [][]float64{{1}}); err == nil {
			t.Errorf("%s: wrong-size correlation accepted", c.name)
		}
	}
}

func TestWaterTransportUForms(t *testing.T) {
	m := func(v, u float64) Measured { return Measured{v, u} }
	a, err := WaterViscosityU(m(400, 0.5), m(900, 2))
	b := mustValue(t)(WaterViscosity(400, 900))
	if err != nil || a.StdDev <= 0 || a.Value != b {
		t.Fatalf("%v %v", a, err)
	}
	a, err = WaterConductivityU(m(400, 0.5), m(900, 2))
	b = mustValue(t)(WaterConductivity(400, 900))
	if err != nil || a.StdDev <= 0 || a.Value != b {
		t.Fatalf("%v %v", a, err)
	}
	a, err = WaterViscosityEnhancedU(m(640, 0.1), m(300, 1), m(3e-8, 1e-10), m(1e-9, 0))
	b = mustValue(t)(WaterViscosityEnhanced(640, 300, 3e-8, 1e-9))
	if err != nil || a.StdDev <= 0 || a.Value != b {
		t.Fatalf("%v %v", a, err)
	}
	a, err = WaterConductivityEnhancedU(m(640, 0.1), m(300, 1), m(6000, 1), m(3000, 1), m(4e-5, 1e-7), m(3e-8, 1e-10), m(1e-9, 0))
	b = mustValue(t)(WaterConductivityEnhanced(640, 300, 6000, 3000, 4e-5, 3e-8, 1e-9))
	if err != nil || a.StdDev <= 0 || a.Value != b {
		t.Fatalf("%v %v", a, err)
	}
	// exact inputs give a zero standard deviation
	a, err = WaterViscosityU(Exact(400), Exact(900))
	if err != nil {
		t.Fatal(err)
	}
	if a.StdDev != 0 || a.Warning != nil {
		t.Fatalf("%v", a)
	}
	// plain input errors and bad standard deviation
	if _, err = WaterViscosityU(m(-1, 0), m(900, 0)); err == nil {
		t.Fatal("want error")
	}
	if _, err = WaterConductivityU(m(400, -1), m(900, 0)); err == nil {
		t.Fatal("want std dev error")
	}
	if _, err = WaterConductivityEnhancedU(m(640, 0), m(300, 0), m(3000, 0), m(6000, 0), m(4e-5, 0), m(3e-8, 0), m(1e-9, 0)); err == nil {
		t.Fatal("want cv > cp error")
	}
}

// Given t within 2 standard deviations of 0 or rho within 2 of 0, then near_limit names it.
func TestWaterTransportNearLimit(t *testing.T) {
	r, err := WaterViscosityU(Measured{400, 0.5}, Measured{1, 2})
	if err != nil || r.Warning == nil || r.Warning.Kind != WarningNearLimit || r.Warning.Input != "rho" {
		t.Fatalf("%v %v", r, err)
	}
	r, err = WaterConductivityU(Measured{300, 150}, Measured{900, 0})
	if err != nil || r.Warning == nil || r.Warning.Input != "t" {
		t.Fatalf("%v %v", r, err)
	}
}

// dpForXi finds drho_dp for which the correlation length is xi (t, rho and ref fixed).
func dpForXi(t, rho, ref, xi float64) float64 {
	lo, hi := ref*970.644/t, 1.0
	for i := 0; i < 200; i++ {
		mid := (lo + hi) / 2
		x, xerr := correlationLength(t, rho, mid, ref)
		if xerr != nil {
			return math.NaN()
		}
		if x < xi {
			lo = mid
		} else {
			hi = mid
		}
	}
	return (lo + hi) / 2
}

// Given xi within 2 standard deviations of the seam of the enhancement formula (0.3817016416 nm),
// then the result warns near_limit for a corner, and a seam far away gives no warning.
func TestWaterViscositySeam(t *testing.T) {
	tv, rho := 647.2, 322.0
	dp := dpForXi(tv, rho, 0, xiSeam)
	r, err := WaterViscosityEnhancedU(Measured{tv, 0}, Measured{rho, 0}, Measured{dp, dp * 1e-3}, Exact(0))
	if err != nil {
		t.Fatal(err)
	}
	if r.Err == nil && (r.Warning == nil || r.Warning.Input != "drho_dp") {
		t.Fatalf("seam: %v", r)
	}
	if r.Err != nil && !math.IsNaN(r.Value) {
		t.Fatalf("jump must give NaN: %v", r)
	}
	far := dpForXi(tv, rho, 0, 0.2)
	r, err = WaterViscosityEnhancedU(Measured{tv, 0}, Measured{rho, 0}, Measured{far, far * 1e-4}, Exact(0))
	if err != nil || r.Warning != nil || r.Err != nil {
		t.Fatalf("far from seam: %v %v", r, err)
	}
	// clamp chi <= 0: dp below the reference term
	r, err = WaterViscosityEnhancedU(Measured{tv, 0}, Measured{rho, 0}, Measured{1e-12, 1e-12}, Measured{1e-9, 0})
	if err != nil || r.Warning == nil {
		t.Fatalf("clamp: %v %v", r, err)
	}
}

// Given y near 1.2e-7 or rho = 0, then the enhanced conductivity takes the seam rule of the Rust core.
func TestWaterConductivitySeam(t *testing.T) {
	m := func(v, u float64) Measured { return Measured{v, u} }
	tv, rho := 640.0, 300.0
	// y = xi/0.4 = ySeam
	dp := dpForXi(tv, rho, 0, ySeam*0.4)
	r, err := WaterConductivityEnhancedU(m(tv, 0), m(rho, 0), m(6000, 0), m(3000, 0), m(4e-5, 0), m(dp, dp*1e-3), Exact(0))
	if err != nil {
		t.Fatal(err)
	}
	if r.Err == nil && (r.Warning == nil || r.Warning.Input != "drho_dp") {
		t.Fatalf("seam: %v", r)
	}
	// rho = 0: base value, no enhancement
	r, err = WaterConductivityEnhancedU(m(tv, 0.1), Exact(0), m(6000, 0), m(3000, 0), m(4e-5, 0), m(3e-8, 0), Exact(0))
	base := mustValue(t)(WaterConductivity(tv, 0))
	if err != nil || r.Value != base {
		t.Fatalf("rho=0: %v %v", r, err)
	}
}

// mustValue returns a checker: it returns v, and fails the test when the function that made v returned an error.
func mustValue(t *testing.T) func(v float64, err error) float64 {
	return func(v float64, err error) float64 {
		t.Helper()
		if err != nil {
			t.Fatal(err)
		}
		return v
	}
}
