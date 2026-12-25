package helmholtz

import (
	"fmt"
	"math"
)

// dual is a number with its gradient over at most 7 inputs (forward-mode differentiation).
type dual struct {
	v float64
	d [7]float64
}

func dk(v float64) dual { return dual{v: v} }

func dvar(i int, v float64) dual {
	x := dual{v: v}
	x.d[i] = 1
	return x
}

func (a dual) chain(v, f float64) dual {
	o := dual{v: v}
	for i := range a.d {
		o.d[i] = f * a.d[i]
	}
	return o
}

func (a dual) add(b dual) dual {
	o := dual{v: a.v + b.v}
	for i := range o.d {
		o.d[i] = a.d[i] + b.d[i]
	}
	return o
}

func (a dual) sub(b dual) dual { return a.add(b.neg()) }
func (a dual) neg() dual      { return a.chain(-a.v, -1) }
func (a dual) addc(c float64) dual {
	a.v += c
	return a
}
func (a dual) scale(c float64) dual { return a.chain(a.v*c, c) }

func (a dual) mul(b dual) dual {
	o := dual{v: a.v * b.v}
	for i := range o.d {
		o.d[i] = a.d[i]*b.v + b.d[i]*a.v
	}
	return o
}

func (a dual) div(b dual) dual {
	q := a.v / b.v
	o := dual{v: q}
	for i := range o.d {
		o.d[i] = (a.d[i] - q*b.d[i]) / b.v
	}
	return o
}

func (a dual) exp() dual   { e := math.Exp(a.v); return a.chain(e, e) }
func (a dual) expm1() dual { return a.chain(math.Expm1(a.v), math.Exp(a.v)) }
func (a dual) sqrt() dual  { s := math.Sqrt(a.v); return a.chain(s, 0.5/s) }
func (a dual) atan() dual  { return a.chain(math.Atan(a.v), 1/(1+a.v*a.v)) }
func (a dual) log1p() dual { return a.chain(math.Log1p(a.v), 1/(1+a.v)) }
func (a dual) powf(e float64) dual {
	return a.chain(math.Pow(a.v, e), e*math.Pow(a.v, e-1))
}
func (a dual) powi(k int) dual {
	if k == 0 {
		return dk(1)
	}
	o := a
	for i := 1; i < k; i++ {
		o = o.mul(a)
	}
	return o
}
func (a dual) abs() dual {
	if a.v < 0 {
		return a.neg()
	}
	return a
}

// transport property inputs

type trInput struct {
	name   string
	open   bool // the lower limit 0 is excluded
	value  float64
	stdDev float64
}

var viscH = [21][3]float64{
	{0, 0, 0.520094}, {1, 0, 0.0850895}, {2, 0, -1.08374}, {3, 0, -0.289555},
	{0, 1, 0.222531}, {1, 1, 0.999115}, {2, 1, 1.88797}, {3, 1, 1.26613}, {5, 1, 0.120573},
	{0, 2, -0.281378}, {1, 2, -0.906851}, {2, 2, -0.772479}, {3, 2, -0.489837}, {4, 2, -0.257040},
	{0, 3, 0.161913}, {1, 3, 0.257399}, {0, 4, -0.0325372}, {3, 4, 0.0698452},
	{4, 5, 0.00872102}, {3, 6, -0.00435673}, {5, 6, -0.000593264},
}

var condL = [5][6]float64{
	{1.60397357, -0.646013523, 0.111443906, 0.102997357, -0.0504123634, 0.00609859258},
	{2.33771842, -2.78843778, 1.53616167, -0.463045512, 0.0832827019, -0.00719201245},
	{2.19650529, -4.54580785, 3.55777244, -1.40944978, 0.275418278, -0.0205938816},
	{-1.21051378, 1.60812989, -0.621178141, 0.0716373224, 0.0, 0.0},
	{-2.7203370, 4.57586331, -3.18369245, 1.1168348, -0.19268305, 0.012913842},
}

const (
	xiSeam = 0.3817016416
	ySeam  = 1.2e-7
)

func checkPositive(name string, v float64) error {
	if notFinite(v) || !(v > 0) {
		return &InvalidInputError{Name: name, Reason: "must be finite and > 0"}
	}
	return nil
}

func checkNonNegative(name string, v float64) error {
	if notFinite(v) || !(v >= 0) {
		return &InvalidInputError{Name: name, Reason: "must be finite and >= 0"}
	}
	return nil
}

func transportResult(v float64) (float64, error) {
	if notFinite(v) || !(v > 0) {
		return 0, &NoValueError{Reason: "nonpositive or nonfinite transport property"}
	}
	return v, nil
}

// muDual is the base viscosity (IAPWS R12-08) with its gradient.
func muDual(t, rho dual) dual {
	tr := t.scale(1 / 647.096)
	r := rho.scale(1 / 322.0)
	inv := dk(1).div(tr)
	g3 := inv.scale(-0.241605).addc(0.6366564)
	g2 := inv.mul(g3).addc(2.20462)
	gas := inv.mul(g2).addc(1.67752)
	sum := dk(0)
	for _, h := range viscH {
		sum = sum.add(inv.addc(-1).powi(int(h[0])).mul(r.addc(-1).powi(int(h[1]))).scale(h[2]))
	}
	return tr.sqrt().div(gas).mul(r.mul(sum).exp()).scale(1e-4)
}

// WaterViscosity gives the shear viscosity (Pa s) of ordinary water without critical enhancement
// (IAPWS R12-08). t in K, finite and > 0; rho in kg/m^3, finite and >= 0.
func WaterViscosity(t, rho float64) (float64, error) {
	if err := checkPositive("t", t); err != nil {
		return 0, err
	}
	if err := checkNonNegative("rho", rho); err != nil {
		return 0, err
	}
	return transportResult(muDual(dk(t), dk(rho)).v)
}

func correlationLength(t, rho, dp, ref float64) (float64, error) {
	chi := rho / 322.0 * (22.064e6 / 322.0) * (dp - ref*970.644/t)
	if notFinite(chi) {
		return 0, &NoValueError{Reason: "nonfinite susceptibility difference"}
	}
	xi := 0.0
	if chi > 0 {
		xi = 0.13 * math.Pow(chi/0.06, 0.630/1.239)
	}
	if notFinite(xi) {
		return 0, &NoValueError{Reason: "nonfinite correlation length"}
	}
	return xi, nil
}

func viscosityY(xi float64) float64 {
	a, b := xi/1.9, xi/1.1
	if xi <= xiSeam {
		return a * math.Pow(b, 5) / 5 * (1 - a + a*a - 765.0/504.0*b*b)
	}
	return yClosed(dk(xi)).v
}

// WaterViscosityEnhanced gives the viscosity with the critical enhancement. drhoDp is
// (d rho / d p) at T in kg m^-3 Pa^-1; drhoDpRef is the same at 970.644 K and the same density.
func WaterViscosityEnhanced(t, rho, drhoDp, drhoDpRef float64) (float64, error) {
	if err := checkPositive("t", t); err != nil {
		return 0, err
	}
	if err := checkNonNegative("rho", rho); err != nil {
		return 0, err
	}
	if err := checkNonNegative("drho_dp", drhoDp); err != nil {
		return 0, err
	}
	if err := checkNonNegative("drho_dp_ref", drhoDpRef); err != nil {
		return 0, err
	}
	xi, err := correlationLength(t, rho, drhoDp, drhoDpRef)
	if err != nil {
		return 0, err
	}
	mu, err := WaterViscosity(t, rho)
	if err != nil {
		return 0, err
	}
	return transportResult(mu * math.Exp(0.068*viscosityY(xi)))
}

func chiXi(t, rho, dp, rf dual) (chi, xi dual) {
	chi = rho.scale(1 / 322.0 * (22.064e6 / 322.0)).mul(dp.sub(rf.scale(970.644).div(t)))
	if chi.v <= 0 {
		return chi, dk(0)
	}
	return chi, chi.scale(1 / 0.06).powf(0.630 / 1.239).scale(0.13)
}

func ySeries(xi dual) dual {
	a, b := xi.scale(1/1.9), xi.scale(1/1.1)
	return a.mul(b.powi(5)).scale(0.2).mul(dk(1).sub(a).add(a.mul(a)).sub(b.mul(b).scale(765.0 / 504.0)))
}

func yClosed(xi dual) dual {
	one := dk(1)
	a, b := xi.scale(1/1.9), xi.scale(1/1.1)
	psi := b.atan()
	root := b.mul(b).addc(1).sqrt()
	s := b.div(root)
	cos := one.div(root)
	w := a.addc(-1).div(a.addc(1)).abs().sqrt().mul(b).div(root.addc(1))
	var l dual
	if a.v > 1 {
		l = w.log1p().sub(w.neg().log1p())
	} else {
		l = w.atan().scale(2)
	}
	aa := a.mul(a)
	t1 := s.scale(3).sub(s.mul(s).mul(s).scale(4)).scale(1.0 / 12.0)
	t2 := s.mul(cos).scale(2).div(a.scale(4))
	t3 := one.sub(aa.scale(1.25)).mul(s).div(aa)
	t4 := one.sub(aa.scale(1.5)).mul(psi).sub(aa.addc(-1).abs().powf(1.5).mul(l)).div(aa.mul(a))
	return t1.sub(t2).add(t3).sub(t4)
}

// trFinish builds the result from the plain value, the gradient, the inputs, the seam and a
// warning name for a clamp. The rules follow the Rust core.
func trFinish(value float64, g dual, in []trInput, corr [][]float64, strict bool, seam *Seam, warn string) (Propagated, error) {
	n := len(in)
	u := make([]float64, n)
	grad := make([]float64, n)
	for i, x := range in {
		u[i] = x.stdDev
		grad[i] = g.d[i]
		if notFinite(grad[i]) {
			if strict || u[i] > 0 {
				return Propagated{}, &UnavailableError{Reason: "the slope with respect to " + x.name + " is infinite or has no single value"}
			}
			grad[i] = 0
		}
	}
	sd, err := Propagate(grad, u, corr)
	if err != nil {
		return Propagated{}, err
	}
	if notFinite(sd) {
		return Propagated{}, &UnavailableError{Reason: "the standard deviation is not finite in the type"}
	}
	p := Propagated{Output: Uncertain{Value: value, StdDev: sd}, Gradient: grad}
	if seam != nil {
		for _, s := range seam.Sides {
			for _, x := range s {
				if notFinite(x) {
					return Propagated{}, &UnavailableError{Reason: "a slope on the other side of a formula change is not finite"}
				}
			}
		}
		if p, err = ApplySeams(p, u, corr, *seam); err != nil {
			return Propagated{}, err
		}
	}
	if p.Output.Warning == nil && p.Output.Err == nil && warn != "" {
		p.Output.Warning = &Warning{Kind: WarningNearLimit, Input: warn}
	}
	if p.Output.Warning == nil && p.Output.Err == nil {
		for _, x := range in {
			if x.stdDev > 0 {
				low := x.value - 2*x.stdDev
				outLo := low < 0
				if x.open {
					outLo = low <= 0
				}
				if outLo {
					p.Output.Warning = &Warning{Kind: WarningNearLimit, Input: x.name}
					break
				}
			}
		}
	}
	return p, nil
}

func trCheck(in []trInput, corr [][]float64) error {
	u := make([]float64, len(in))
	for i, x := range in {
		if err := (Measured{Value: x.value, StdDev: x.stdDev}).Validate(x.name); err != nil {
			return err
		}
		u[i] = x.stdDev
	}
	_, err := Propagate(make([]float64, len(in)), u, corr)
	return err
}

// driverOf names the input with the largest |g u|.
func driverOf(g dual, in []trInput) string {
	best, size := 0, -1.0
	for i, x := range in {
		if c := math.Abs(g.d[i] * x.stdDev); c > size {
			best, size = i, c
		}
	}
	return in[best].name
}

func sdOf(g dual, in []trInput, corr [][]float64) float64 {
	n := len(in)
	gr, u := make([]float64, n), make([]float64, n)
	for i, x := range in {
		gr[i], u[i] = g.d[i], x.stdDev
	}
	s, err := Propagate(gr, u, corr)
	if err != nil {
		return 0
	}
	return s
}

func viscosityRun(t, rho Measured, corr [][]float64, strict bool) (Propagated, error) {
	in := []trInput{{"t", true, t.Value, t.StdDev}, {"rho", false, rho.Value, rho.StdDev}}
	if err := trCheck(in, corr); err != nil {
		return Propagated{}, err
	}
	value, err := WaterViscosity(t.Value, rho.Value)
	if err != nil {
		return Propagated{}, err
	}
	return trFinish(value, muDual(dvar(0, t.Value), dvar(1, rho.Value)), in, corr, strict, nil, "")
}

func viscosityEnhancedRun(m [4]Measured, corr [][]float64, strict bool) (Propagated, error) {
	in := []trInput{{"t", true, m[0].Value, m[0].StdDev}, {"rho", false, m[1].Value, m[1].StdDev},
		{"drho_dp", false, m[2].Value, m[2].StdDev}, {"drho_dp_ref", false, m[3].Value, m[3].StdDev}}
	if err := trCheck(in, corr); err != nil {
		return Propagated{}, err
	}
	value, err := WaterViscosityEnhanced(m[0].Value, m[1].Value, m[2].Value, m[3].Value)
	if err != nil {
		return Propagated{}, err
	}
	t, rho, dp, rf := dvar(0, m[0].Value), dvar(1, m[1].Value), dvar(2, m[2].Value), dvar(3, m[3].Value)
	mu0 := muDual(t, rho)
	chi, xi := chiXi(t, rho, dp, rf)
	with := func(y dual) dual { return mu0.mul(y.scale(0.068).exp()) }
	near, other := with(ySeries(xi)), with(yClosed(xi))
	if xi.v > xiSeam {
		near, other = other, near
	}
	var seam *Seam
	if sdXi := sdOf(xi, in, corr); sdXi > 0 && math.Abs(xi.v-xiSeam) <= 2*sdXi {
		k := dk(xiSeam)
		step := mu0.v * math.Abs(math.Exp(0.068*ySeries(k).v)-math.Exp(0.068*yClosed(k).v))
		seam = &Seam{Input: driverOf(xi, in), Decider: xi.v, Location: xiSeam, StdDev: sdXi, Step: step,
			Sides: [][]float64{near.d[:4], other.d[:4]}}
	}
	warn := ""
	if sdChi := sdOf(chi, in, corr); sdChi > 0 && math.Abs(chi.v) <= 2*sdChi {
		warn = driverOf(chi, in)
	}
	return trFinish(value, near, in, corr, strict, seam, warn)
}

func trPropagate(names []string, x, stdDev []float64) error {
	if len(x) != len(names) || len(stdDev) != len(names) {
		return &InvalidInputError{Name: names[0], Reason: fmt.Sprintf("needs %d values and %d standard deviations, got %d and %d", len(names), len(names), len(x), len(stdDev))}
	}
	return nil
}

func measuredOf(x, sd []float64) []Measured {
	m := make([]Measured, len(x))
	for i := range x {
		m[i] = Measured{x[i], sd[i]}
	}
	return m
}

// WaterViscosityU gives WaterViscosity with its standard deviation for measured t and rho. The value
// has the bits of the plain result. A near_limit warning names an input whose value plus or minus
// 2 standard deviations leaves t > 0 or rho >= 0.
func WaterViscosityU(t, rho Measured) (Uncertain, error) {
	p, err := viscosityRun(t, rho, nil, false)
	return p.Output, err
}

// WaterViscosityPropagate is the Propagate form: slices of value and standard deviation of (t, rho),
// an optional 2 by 2 correlation matrix, and a gradient with two entries.
func WaterViscosityPropagate(x, stdDev []float64, corr [][]float64) (Propagated, error) {
	if err := trPropagate([]string{"t", "rho"}, x, stdDev); err != nil {
		return Propagated{}, err
	}
	m := measuredOf(x, stdDev)
	return viscosityRun(m[0], m[1], corr, true)
}

// WaterViscosityEnhancedU gives WaterViscosityEnhanced with its standard deviation. The formula
// of the enhancement changes at xi = 0.3817016416 nm (a corner: near_limit and a step added to the
// standard deviation, or Err set on the output for a jump); chi <= 0 clamps xi to 0 (near_limit).
func WaterViscosityEnhancedU(t, rho, drhoDp, drhoDpRef Measured) (Uncertain, error) {
	p, err := viscosityEnhancedRun([4]Measured{t, rho, drhoDp, drhoDpRef}, nil, false)
	return p.Output, err
}

// WaterViscosityEnhancedPropagate is the Propagate form of WaterViscosityEnhanced: slices for
// (t, rho, drho_dp, drho_dp_ref), an optional 4 by 4 correlation matrix, a gradient with four entries.
func WaterViscosityEnhancedPropagate(x, stdDev []float64, corr [][]float64) (Propagated, error) {
	if err := trPropagate([]string{"t", "rho", "drho_dp", "drho_dp_ref"}, x, stdDev); err != nil {
		return Propagated{}, err
	}
	return viscosityEnhancedRun([4]Measured{{x[0], stdDev[0]}, {x[1], stdDev[1]}, {x[2], stdDev[2]}, {x[3], stdDev[3]}}, corr, true)
}
