package helmholtz

import (
	"fmt"
	"math"
)

// WaterConductivityCriticalU holds the measured caller inputs for WaterConductivityEnhancedU.
type WaterConductivityCriticalU struct {
	Cp, Cv, Viscosity, DrhoDp, DrhoDpRef Measured
}

// dual holds a value and its partial derivatives with respect to n inputs (n <= 7).
type dual struct {
	v float64
	d [7]float64
	n int
}

func dualConst(n int, v float64) dual { return dual{v: v, n: n} }

func dualVar(n, i int, v float64) dual {
	var d [7]float64
	d[i] = 1
	return dual{v: v, d: d, n: n}
}

func (a dual) grad() []float64 {
	out := make([]float64, a.n)
	copy(out, a.d[:a.n])
	return out
}

func (a dual) chain(v, slope float64) dual {
	out := dual{v: v, n: a.n}
	for i := range a.n {
		out.d[i] = a.d[i] * slope
	}
	return out
}

func (a dual) add(b dual) dual {
	out := dual{v: a.v + b.v, n: a.n}
	for i := range a.n {
		out.d[i] = a.d[i] + b.d[i]
	}
	return out
}

func (a dual) sub(b dual) dual {
	out := dual{v: a.v - b.v, n: a.n}
	for i := range a.n {
		out.d[i] = a.d[i] - b.d[i]
	}
	return out
}

func (a dual) neg() dual { return a.chain(-a.v, -1) }

func (a dual) mul(b dual) dual {
	out := dual{v: a.v * b.v, n: a.n}
	for i := range a.n {
		out.d[i] = a.d[i]*b.v + a.v*b.d[i]
	}
	return out
}

func (a dual) div(b dual) dual {
	q := a.v / b.v
	out := dual{v: q, n: a.n}
	for i := range a.n {
		out.d[i] = (a.d[i] - q*b.d[i]) / b.v
	}
	return out
}

func (a dual) addF(c float64) dual { a.v += c; return a }
func (a dual) subF(c float64) dual { a.v -= c; return a }
func (a dual) mulF(c float64) dual { return a.chain(a.v*c, c) }
func (a dual) divF(c float64) dual { return a.chain(a.v/c, 1/c) }

func (a dual) exp() dual {
	e := math.Exp(a.v)
	return a.chain(e, e)
}

func (a dual) expm1() dual { return a.chain(math.Expm1(a.v), math.Exp(a.v)) }

func (a dual) sqrt() dual {
	s := math.Sqrt(a.v)
	return a.chain(s, 0.5/s)
}

func (a dual) atan() dual  { return a.chain(math.Atan(a.v), 1/(1+a.v*a.v)) }
func (a dual) log1p() dual { return a.chain(math.Log1p(a.v), 1/(1+a.v)) }

func (a dual) powf(e float64) dual {
	return a.chain(math.Pow(a.v, e), e*math.Pow(a.v, e-1))
}

func (a dual) powi(k int) dual {
	if k == 0 {
		return dualConst(a.n, 1)
	}
	out := a
	for i := 1; i < k; i++ {
		out = out.mul(a)
	}
	return out
}

func (a dual) abs() dual {
	if a.v < 0 {
		return a.neg()
	}
	return a
}

type uInput struct {
	name      string
	x, u      float64
	lo, hi    float64
	openLower bool
}

type uAlt struct {
	grad  []float64
	step  float64
	input string
}

func uCheckInputs(inp []uInput, corr [][]float64) error {
	u := make([]float64, len(inp))
	for i, p := range inp {
		if !(p.u >= 0 && p.u <= math.MaxFloat64) {
			return &StdDevError{Input: p.name}
		}
		u[i] = p.u
	}
	_, err := Propagate(make([]float64, len(inp)), u, corr)
	return err
}

func uSdOf(g, u []float64, corr [][]float64) float64 {
	g2 := make([]float64, len(g))
	for i, v := range g {
		if !notFinite(v) {
			g2[i] = v
		}
	}
	sd, err := Propagate(g2, u, corr)
	if err != nil {
		return 0
	}
	return sd
}

func uDriver(g, u []float64) int {
	best, size := 0, -1.0
	for i := range g {
		c := math.Abs(g[i] * u[i])
		if c > size {
			size = c
			best = i
		}
	}
	return best
}

func uMergeSeam(a *uAlt, grad []float64, sd float64, u []float64, corr [][]float64) ([]float64, float64, string, error) {
	for _, x := range a.grad {
		if notFinite(x) {
			return nil, 0, "", &UnavailableError{Reason: "a slope on the other side of a formula change is not finite"}
		}
	}
	sdAlt := uSdOf(a.grad, u, corr)
	big, gb := sd, append([]float64(nil), grad...)
	if sdAlt > sd {
		big = sdAlt
		gb = append([]float64(nil), a.grad...)
	}
	if a.step > cornerFraction*big {
		return nil, 0, "", &UnavailableError{Reason: "the output jumps at a formula change within 2 standard deviations"}
	}
	total := big + a.step
	if big > 0 {
		scale := total / big
		for i := range gb {
			gb[i] *= scale
		}
	}
	return gb, total, a.input, nil
}

func uFinish(value float64, g []float64, inp []uInput, corr [][]float64, strict bool, alt *uAlt, warnInput string) (Uncertain, []float64, error) {
	u := make([]float64, len(inp))
	grad := append([]float64(nil), g...)
	for i, p := range inp {
		u[i] = p.u
		if notFinite(grad[i]) {
			if strict || p.u > 0 {
				return Uncertain{}, nil, &UnavailableError{Reason: "the slope with respect to " + p.name + " is infinite or has no single value"}
			}
			grad[i] = 0
		}
	}
	sd := uSdOf(grad, u, corr)
	var warning *Warning
	if alt != nil {
		var err error
		var wName string
		grad, sd, wName, err = uMergeSeam(alt, grad, sd, u, corr)
		if err != nil {
			return Uncertain{}, nil, err
		}
		warning = &Warning{Kind: WarningNearLimit, Input: wName}
	}
	if warning == nil && warnInput != "" {
		warning = &Warning{Kind: WarningNearLimit, Input: warnInput}
	}
	if warning == nil {
		for _, p := range inp {
			if p.u <= 0 {
				continue
			}
			low := p.x - 2*p.u
			outLo := low < p.lo
			if p.openLower {
				outLo = low <= p.lo
			}
			if outLo || p.x+2*p.u > p.hi {
				warning = &Warning{Kind: WarningNearLimit, Input: p.name}
				break
			}
		}
	}
	if notFinite(sd) {
		return Uncertain{}, nil, &UnavailableError{Reason: "the standard deviation is not finite"}
	}
	return Uncertain{Value: value, StdDev: sd, Warning: warning}, grad, nil
}

func uCheckLen(name string, n int, x, stdDev []float64) error {
	if len(x) != n || len(stdDev) != n {
		return &InvalidInputError{Name: name, Reason: fmt.Sprintf("needs %d values and %d standard deviations, got %d and %d", n, n, len(x), len(stdDev))}
	}
	return nil
}

func muDual(t, rho dual) dual {
	n := t.n
	tr := t.divF(647.096)
	r := rho.divF(322.0)
	inv := dualConst(n, 1).div(tr)
	g3 := dualConst(n, 0.6366564).sub(inv.mulF(0.241605))
	g2 := dualConst(n, 2.20462).add(inv.mul(g3))
	gas := dualConst(n, 1.67752).add(inv.mul(g2))
	sum := dualConst(n, 0)
	for _, h := range waterViscH {
		term := inv.subF(1).powi(int(h[0])).mul(r.subF(1).powi(int(h[1]))).mulF(h[2])
		sum = sum.add(term)
	}
	return tr.sqrt().div(gas).mul(r.mul(sum).exp()).mulF(1e-4)
}

func chiXiDual(t, rho, dp, rf dual) (dual, dual) {
	chi := rho.divF(322.0).mulF(22.064e6 / 322.0).mul(dp.sub(rf.mulF(970.644).div(t)))
	if chi.v <= 0 {
		return chi, dualConst(t.n, 0)
	}
	return chi, chi.divF(0.06).powf(0.630 / 1.239).mulF(0.13)
}

const xiSeam = 0.3817016416

func ySeriesDual(xi dual) dual {
	a := xi.divF(1.9)
	b := xi.divF(1.1)
	poly := dualConst(xi.n, 1).sub(a).add(a.mul(a)).sub(b.mul(b).mulF(765.0 / 504.0))
	return a.mul(b.powi(5)).divF(5).mul(poly)
}

func yClosedDual(xi dual) dual {
	one := dualConst(xi.n, 1)
	a := xi.divF(1.9)
	b := xi.divF(1.1)
	psi := b.atan()
	root := b.mul(b).addF(1).sqrt()
	s := b.div(root)
	cos := one.div(root)
	w := a.subF(1).div(a.addF(1)).abs().sqrt().mul(b).div(root.addF(1))
	var l dual
	if a.v > 1 {
		l = w.log1p().sub(w.neg().log1p())
	} else {
		l = w.atan().mulF(2)
	}
	t1 := s.mulF(3).sub(s.mul(s).mul(s).mulF(4)).divF(12)
	t2 := s.mul(cos).mulF(2).div(a.mulF(4))
	a2 := a.mul(a)
	t3 := one.sub(a2.mulF(1.25)).mul(s).div(a2)
	t4 := one.sub(a2.mulF(1.5)).mul(psi).sub(a2.subF(1).abs().powf(1.5).mul(l)).div(a2.mul(a))
	return t1.sub(t2).add(t3).sub(t4)
}

func lambdaDual(t, rho dual) dual {
	n := t.n
	tr := t.divF(647.096)
	r := rho.divF(322.0)
	inv := dualConst(n, 1).div(tr)
	gas := dualConst(n, 0.0004096266)
	for _, c := range []float64{-0.003454586, 0.006770357, 0.01323095, 0.002443221} {
		gas = gas.mul(inv).addF(c)
	}
	sum := dualConst(n, 0)
	for i := len(waterCondL) - 1; i >= 0; i-- {
		poly := dualConst(n, 0)
		for j := len(waterCondL[i]) - 1; j >= 0; j-- {
			poly = poly.mul(r.subF(1)).addF(waterCondL[i][j])
		}
		sum = sum.mul(inv.subF(1)).add(poly)
	}
	return tr.sqrt().mulF(0.001).div(gas).mul(r.mul(sum).exp())
}

func condEnhDual(t, rho, cp, cv, visc, y dual) dual {
	one := dualConst(t.n, 1)
	r := rho.divF(322.0)
	ratio := cv.div(cp)
	inner := one.div(one.div(y).add(y.mul(y).div(r.mul(r).mulF(3)))).neg()
	z := dualConst(t.n, 2).div(y.mulF(math.Pi)).mul(one.sub(ratio).mul(y.atan()).add(ratio.mul(y)).add(inner.expm1()))
	return r.mulF(0.001 * 177.8514).mul(cp.divF(461.51805)).mul(t.divF(647.096)).div(visc.divF(1e-6)).mul(z)
}

func meltingDual(ice IceForm, t dual) dual {
	one := dualConst(t.n, 1)
	switch ice {
	case IceIh:
		theta := t.divF(273.16)
		pi := one
		for _, ab := range [3][2]float64{{1.19539337e6, 3}, {8.08183159e4, 25.75}, {3.33826860e3, 103.75}} {
			pi = pi.add(one.sub(theta.powf(ab[1])).mulF(ab[0]))
		}
		return pi.mulF(611.657)
	case IceIII:
		return one.sub(one.sub(t.divF(251.165).powf(60)).mulF(0.299948)).mulF(208.566e6)
	case IceV:
		return one.sub(one.sub(t.divF(256.164).powf(8)).mulF(1.18721)).mulF(350.1e6)
	case IceVI:
		return one.sub(one.sub(t.divF(273.31).powf(4.6)).mulF(1.07476)).mulF(632.4e6)
	case IceVII:
	}
	theta := t.divF(355.0)
	lnPi := one.sub(one.div(theta)).mulF(1.73683).
		sub(one.sub(theta.powf(5)).mulF(5.44606e-2)).
		add(one.sub(theta.powf(22)).mulF(8.06106e-8))
	return lnPi.exp().mulF(2216e6)
}

func sublimationDual(t dual) dual {
	theta := t.divF(273.16)
	sum := dualConst(t.n, 0)
	for _, ab := range [3][2]float64{{-21.2144006, 3.33333333e-3}, {27.3203819, 1.20666667}, {-6.10598130, 1.70333333}} {
		sum = sum.add(theta.powf(ab[1]).mulF(ab[0]))
	}
	return sum.div(theta).exp().mulF(611.657)
}

func waterViscosityCore(x, u []float64, corr [][]float64, strict bool) (Uncertain, []float64, error) {
	inp := []uInput{
		{name: "t", x: x[0], u: u[0], lo: 0, hi: math.Inf(1), openLower: true},
		{name: "rho", x: x[1], u: u[1], lo: 0, hi: math.Inf(1)},
	}
	if err := uCheckInputs(inp, corr); err != nil {
		return Uncertain{}, nil, err
	}
	value, err := WaterViscosity(x[0], x[1])
	if err != nil {
		return Uncertain{}, nil, err
	}
	mu := muDual(dualVar(2, 0, x[0]), dualVar(2, 1, x[1]))
	return uFinish(value, mu.grad(), inp, corr, strict, nil, "")
}

func waterViscosityEnhancedCore(x, u []float64, corr [][]float64, strict bool) (Uncertain, []float64, error) {
	names := []string{"t", "rho", "drho_dp", "drho_dp_ref"}
	inp := []uInput{
		{name: "t", x: x[0], u: u[0], lo: 0, hi: math.Inf(1), openLower: true},
		{name: "rho", x: x[1], u: u[1], lo: 0, hi: math.Inf(1)},
		{name: "drho_dp", x: x[2], u: u[2], lo: 0, hi: math.Inf(1)},
		{name: "drho_dp_ref", x: x[3], u: u[3], lo: 0, hi: math.Inf(1)},
	}
	if err := uCheckInputs(inp, corr); err != nil {
		return Uncertain{}, nil, err
	}
	value, err := WaterViscosityEnhanced(x[0], x[1], x[2], x[3])
	if err != nil {
		return Uncertain{}, nil, err
	}
	t, rho, dp, rf := dualVar(4, 0, x[0]), dualVar(4, 1, x[1]), dualVar(4, 2, x[2]), dualVar(4, 3, x[3])
	mu0 := muDual(t, rho)
	chi, xi := chiXiDual(t, rho, dp, rf)
	withY := func(y dual) dual { return mu0.mul(y.mulF(0.068).exp()) }
	near, other := withY(ySeriesDual(xi)), withY(yClosedDual(xi))
	if xi.v > xiSeam {
		near, other = other, near
	}
	var alt *uAlt
	if sdXi := uSdOf(xi.grad(), u, corr); sdXi > 0 && math.Abs(xi.v-xiSeam) <= 2*sdXi {
		seam := dualConst(4, xiSeam)
		step := mu0.v * math.Abs(math.Exp(0.068*ySeriesDual(seam).v)-math.Exp(0.068*yClosedDual(seam).v))
		alt = &uAlt{grad: other.grad(), step: step, input: names[uDriver(xi.grad(), u)]}
	}
	warn := ""
	if sdChi := uSdOf(chi.grad(), u, corr); sdChi > 0 && math.Abs(chi.v) <= 2*sdChi {
		warn = names[uDriver(chi.grad(), u)]
	}
	return uFinish(value, near.grad(), inp, corr, strict, alt, warn)
}

func waterConductivityCore(x, u []float64, corr [][]float64, strict bool) (Uncertain, []float64, error) {
	inp := []uInput{
		{name: "t", x: x[0], u: u[0], lo: 0, hi: math.Inf(1), openLower: true},
		{name: "rho", x: x[1], u: u[1], lo: 0, hi: math.Inf(1)},
	}
	if err := uCheckInputs(inp, corr); err != nil {
		return Uncertain{}, nil, err
	}
	value, err := WaterConductivity(x[0], x[1])
	if err != nil {
		return Uncertain{}, nil, err
	}
	l := lambdaDual(dualVar(2, 0, x[0]), dualVar(2, 1, x[1]))
	return uFinish(value, l.grad(), inp, corr, strict, nil, "")
}

const ySeam = 1.2e-7

func waterConductivityEnhancedCore(x, u []float64, corr [][]float64, strict bool) (Uncertain, []float64, error) {
	names := []string{"t", "rho", "cp", "cv", "viscosity", "drho_dp", "drho_dp_ref"}
	inp := []uInput{
		{name: "t", x: x[0], u: u[0], lo: 0, hi: math.Inf(1), openLower: true},
		{name: "rho", x: x[1], u: u[1], lo: 0, hi: math.Inf(1)},
		{name: "cp", x: x[2], u: u[2], lo: 0, hi: math.Inf(1), openLower: true},
		{name: "cv", x: x[3], u: u[3], lo: 0, hi: math.Inf(1), openLower: true},
		{name: "viscosity", x: x[4], u: u[4], lo: 0, hi: math.Inf(1), openLower: true},
		{name: "drho_dp", x: x[5], u: u[5], lo: 0, hi: math.Inf(1)},
		{name: "drho_dp_ref", x: x[6], u: u[6], lo: 0, hi: math.Inf(1)},
	}
	if err := uCheckInputs(inp, corr); err != nil {
		return Uncertain{}, nil, err
	}
	crit := WaterConductivityCritical[float64]{Cp: x[2], Cv: x[3], Viscosity: x[4], DrhoDp: x[5], DrhoDpRef: x[6]}
	value, err := WaterConductivityEnhanced(x[0], x[1], crit)
	if err != nil {
		return Uncertain{}, nil, err
	}
	t, rho, cp, cv, visc := dualVar(7, 0, x[0]), dualVar(7, 1, x[1]), dualVar(7, 2, x[2]), dualVar(7, 3, x[3]), dualVar(7, 4, x[4])
	chi, xi := chiXiDual(t, rho, dualVar(7, 5, x[5]), dualVar(7, 6, x[6]))
	y := xi.divF(0.40)
	base := lambdaDual(t, rho)
	warn := ""
	if sdChi := uSdOf(chi.grad(), u, corr); sdChi > 0 && math.Abs(chi.v) <= 2*sdChi {
		warn = names[uDriver(chi.grad(), u)]
	}
	if y.v <= 0 || rho.v == 0 {
		return uFinish(value, base.grad(), inp, corr, strict, nil, warn)
	}
	full := base.add(condEnhDual(t, rho, cp, cv, visc, y))
	onBase := y.v < ySeam
	near, other := full.grad(), base.grad()
	if onBase {
		near, other = base.grad(), full.grad()
	}
	var alt *uAlt
	if sdY := uSdOf(y.grad(), u, corr); sdY > 0 && math.Abs(y.v-ySeam) <= 2*sdY {
		step := math.Abs(condEnhDual(t, rho, cp, cv, visc, dualConst(7, ySeam)).v)
		alt = &uAlt{grad: other, step: step, input: names[uDriver(y.grad(), u)]}
	}
	return uFinish(value, near, inp, corr, strict, alt, warn)
}

func meltingPressureCore(ice IceForm, x, u []float64, corr [][]float64, strict bool) (Uncertain, []float64, error) {
	lim, err := MeltingRange[float64](ice)
	if err != nil {
		return Uncertain{}, nil, err
	}
	inp := []uInput{{name: "t", x: x[0], u: u[0], lo: lim.Lo, hi: lim.Hi}}
	if err = uCheckInputs(inp, corr); err != nil {
		return Uncertain{}, nil, err
	}
	value, err := MeltingPressure(ice, x[0])
	if err != nil {
		return Uncertain{}, nil, err
	}
	p := meltingDual(ice, dualVar(1, 0, x[0]))
	return uFinish(value, p.grad(), inp, corr, strict, nil, "")
}

func sublimationPressureCore(x, u []float64, corr [][]float64, strict bool) (Uncertain, []float64, error) {
	inp := []uInput{{name: "t", x: x[0], u: u[0], lo: 50, hi: 273.16}}
	if err := uCheckInputs(inp, corr); err != nil {
		return Uncertain{}, nil, err
	}
	value, err := SublimationPressure(x[0])
	if err != nil {
		return Uncertain{}, nil, err
	}
	p := sublimationDual(dualVar(1, 0, x[0]))
	return uFinish(value, p.grad(), inp, corr, strict, nil, "")
}

// WaterViscosityU gives WaterViscosity with its standard deviation for measured t and rho.
func WaterViscosityU(t, rho Measured) (Uncertain, error) {
	r, _, err := waterViscosityCore([]float64{t.Value, rho.Value}, []float64{t.StdDev, rho.StdDev}, nil, false)
	return r, err
}

// WaterViscosityPropagate gives WaterViscosity with its standard deviation and gradient for [t, rho].
func WaterViscosityPropagate(x, stdDev []float64, corr [][]float64) (Propagated, error) {
	if err := uCheckLen("x", 2, x, stdDev); err != nil {
		return Propagated{}, err
	}
	r, g, err := waterViscosityCore(x, stdDev, corr, true)
	if err != nil {
		return Propagated{}, err
	}
	return Propagated{Output: r, Gradient: g}, nil
}

// WaterViscosityEnhancedU gives WaterViscosityEnhanced with its standard deviation for measured inputs.
func WaterViscosityEnhancedU(t, rho, drhoDp, drhoDpRef Measured) (Uncertain, error) {
	r, _, err := waterViscosityEnhancedCore(
		[]float64{t.Value, rho.Value, drhoDp.Value, drhoDpRef.Value},
		[]float64{t.StdDev, rho.StdDev, drhoDp.StdDev, drhoDpRef.StdDev}, nil, false)
	return r, err
}

// WaterViscosityEnhancedPropagate gives WaterViscosityEnhanced with its standard deviation and gradient
// for [t, rho, drho_dp, drho_dp_ref].
func WaterViscosityEnhancedPropagate(x, stdDev []float64, corr [][]float64) (Propagated, error) {
	if err := uCheckLen("x", 4, x, stdDev); err != nil {
		return Propagated{}, err
	}
	r, g, err := waterViscosityEnhancedCore(x, stdDev, corr, true)
	if err != nil {
		return Propagated{}, err
	}
	return Propagated{Output: r, Gradient: g}, nil
}

// WaterConductivityU gives WaterConductivity with its standard deviation for measured t and rho.
func WaterConductivityU(t, rho Measured) (Uncertain, error) {
	r, _, err := waterConductivityCore([]float64{t.Value, rho.Value}, []float64{t.StdDev, rho.StdDev}, nil, false)
	return r, err
}

// WaterConductivityPropagate gives WaterConductivity with its standard deviation and gradient for [t, rho].
func WaterConductivityPropagate(x, stdDev []float64, corr [][]float64) (Propagated, error) {
	if err := uCheckLen("x", 2, x, stdDev); err != nil {
		return Propagated{}, err
	}
	r, g, err := waterConductivityCore(x, stdDev, corr, true)
	if err != nil {
		return Propagated{}, err
	}
	return Propagated{Output: r, Gradient: g}, nil
}

// WaterConductivityEnhancedU gives WaterConductivityEnhanced with its standard deviation for measured inputs.
func WaterConductivityEnhancedU(t, rho Measured, critical WaterConductivityCriticalU) (Uncertain, error) {
	r, _, err := waterConductivityEnhancedCore(
		[]float64{t.Value, rho.Value, critical.Cp.Value, critical.Cv.Value, critical.Viscosity.Value, critical.DrhoDp.Value, critical.DrhoDpRef.Value},
		[]float64{t.StdDev, rho.StdDev, critical.Cp.StdDev, critical.Cv.StdDev, critical.Viscosity.StdDev, critical.DrhoDp.StdDev, critical.DrhoDpRef.StdDev},
		nil, false)
	return r, err
}

// WaterConductivityEnhancedPropagate gives WaterConductivityEnhanced with its standard deviation and gradient
// for [t, rho, cp, cv, viscosity, drho_dp, drho_dp_ref].
func WaterConductivityEnhancedPropagate(x, stdDev []float64, corr [][]float64) (Propagated, error) {
	if err := uCheckLen("x", 7, x, stdDev); err != nil {
		return Propagated{}, err
	}
	r, g, err := waterConductivityEnhancedCore(x, stdDev, corr, true)
	if err != nil {
		return Propagated{}, err
	}
	return Propagated{Output: r, Gradient: g}, nil
}

// MeltingPressureU gives MeltingPressure with its standard deviation for a measured t.
func MeltingPressureU(ice IceForm, t Measured) (Uncertain, error) {
	r, _, err := meltingPressureCore(ice, []float64{t.Value}, []float64{t.StdDev}, nil, false)
	return r, err
}

// MeltingPressurePropagate gives MeltingPressure with its standard deviation and gradient for [t].
func MeltingPressurePropagate(ice IceForm, x, stdDev []float64, corr [][]float64) (Propagated, error) {
	if err := uCheckLen("t", 1, x, stdDev); err != nil {
		return Propagated{}, err
	}
	r, g, err := meltingPressureCore(ice, x, stdDev, corr, true)
	if err != nil {
		return Propagated{}, err
	}
	return Propagated{Output: r, Gradient: g}, nil
}

// SublimationPressureU gives SublimationPressure with its standard deviation for a measured t.
func SublimationPressureU(t Measured) (Uncertain, error) {
	r, _, err := sublimationPressureCore([]float64{t.Value}, []float64{t.StdDev}, nil, false)
	return r, err
}

// SublimationPressurePropagate gives SublimationPressure with its standard deviation and gradient for [t].
func SublimationPressurePropagate(x, stdDev []float64, corr [][]float64) (Propagated, error) {
	if err := uCheckLen("t", 1, x, stdDev); err != nil {
		return Propagated{}, err
	}
	r, g, err := sublimationPressureCore(x, stdDev, corr, true)
	if err != nil {
		return Propagated{}, err
	}
	return Propagated{Output: r, Gradient: g}, nil
}
