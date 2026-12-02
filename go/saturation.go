package helmholtz

import "math"

// Saturation holds equal-pressure, equal-Gibbs liquid and vapor phases.
// P=rho_v*R*t*(1+delta_v*alphar_d) is in Pa, RhoL and RhoV in mol/m^3;
// Iterations counts Newton steps (1 through 100). Storage performs no validation.
type Saturation[T Float] struct {
	P, RhoL, RhoV T
	Iterations    uint32
}

// Vaporization holds Sat and latent properties Dh=h_v-h_l in J/mol, Ds=s_v-s_l
// in J/(mol K), and DpDt=Dh/(t*(1/rho_v-1/rho_l)) in Pa/K.
// Storage performs no validation; NewVaporization reports errors.
type Vaporization[T Float] struct {
	Sat          Saturation[T]
	Dh, Ds, DpDt T
}

// SaturationSlopes holds derivatives along coexistence, using Vap.DpDt as D.
// DrhoLDt and DrhoVDt=(D-dp_dt)/dp_drho are in mol/(m^3 K), DhLDt and DhVDt
// are in J/(mol K); CSatL and CSatV=t*ds/dT are in J/(mol K).
// Storage performs no validation; NewSaturationSlopes reports errors.
type SaturationSlopes[T Float] struct {
	Vap                                          Vaporization[T]
	DrhoLDt, DrhoVDt, DhLDt, DhVDt, CSatL, CSatV T
}

type equilibriumPoint[T Float] struct{ j, k, jd, kd T }

func equilibriumAt[T Float](residual *Residual[T], delta, tau T) (equilibriumPoint[T], error) {
	r, err := Alphar(residual, delta, tau)
	if err != nil {
		return equilibriumPoint[T]{}, err
	}
	x1 := T(delta * r.AD)
	return equilibriumPoint[T]{
		j: T(delta * T(1+x1)), k: T(x1+r.A) + ln(delta),
		jd: T(1+T(2*x1)) + T(T(delta*delta)*r.ADd),
		kd: T(T(2*r.AD)+T(delta*r.ADd)) + T(1/delta),
	}, nil
}

func saturationResult[T Float](fluid *Fluid[T], t, tau, dl, dv T, iterations uint32) (Saturation[T], error) {
	if dl-dv <= T(fromF64[T](0x1p-20)*dl) {
		return Saturation[T]{}, &NoConvergenceError{Reason: "saturation iteration reached the trivial solution"}
	}
	rhoL, rhoV := T(dl*fluid.RhoRed), T(dv*fluid.RhoRed)
	r, err := Alphar(&fluid.Residual, dv, tau)
	if err != nil {
		return Saturation[T]{}, err
	}
	p := T(T(T(rhoV*fluid.R)*t) * T(1+T(dv*r.AD)))
	if !isFinite(p) || !isFinite(rhoL) || !isFinite(rhoV) {
		return Saturation[T]{}, &NoValueError{Reason: "saturation output is not finite"}
	}
	return Saturation[T]{p, rhoL, rhoV, iterations}, nil
}

// SaturationT solves equal J=delta*(1+delta*alphar_d) and K=delta*alphar_d+alphar+ln(delta)
// by Newton iteration. Temperature t is in K; rhoL0 and vaporStart are in mol/m^3.
// Errors: InvalidInputError for the fluid, t (finite, 0<t<TCrit), rho_l0 (finite, >0),
// rho_v0 (finite, 0<rho_v0<rho_l0), in that order; derivative errors pass through.
// NoConvergenceError reports invalid steps, trivial equal phases, or 100 exhausted steps;
// NoValueError reports nonfinite outputs. Caller starts must be close to coexistence.
func SaturationT[T Float](fluid *Fluid[T], t, rhoL0, vaporStart T) (Saturation[T], error) {
	if err := firstError(fluid.Check(), checkPositive("t", t),
		checkRule("t", t < fluid.TCrit, "must be less than t_crit"), checkPositive("rho_l0", rhoL0),
		checkPositive("rho_v0", vaporStart), checkRule("rho_v0", vaporStart < rhoL0, "must be less than rho_l0")); err != nil {
		return Saturation[T]{}, err
	}
	tau, dl, dv := fluid.TRed/t, rhoL0/fluid.RhoRed, vaporStart/fluid.RhoRed
	prev, eps := T(math.Inf(1)), epsilon[T]()
	for iterations := uint32(1); iterations <= 100; iterations++ {
		l, err := equilibriumAt(&fluid.Residual, dl, tau)
		if err != nil {
			return Saturation[T]{}, err
		}
		v, err := equilibriumAt(&fluid.Residual, dv, tau)
		if err != nil {
			return Saturation[T]{}, err
		}
		det, dk, dj := T(v.jd*l.kd)-T(l.jd*v.kd), v.k-l.k, v.j-l.j
		sl, sv := (T(dk*v.jd)-T(dj*v.kd))/det, (T(dk*l.jd)-T(dj*l.kd))/det
		dl, dv = dl+sl, dv+sv
		if !isFinite(dl) || !isFinite(dv) || dl <= dv || dv <= 0 {
			return Saturation[T]{}, &NoConvergenceError{Reason: "Newton densities must be finite and satisfy delta_l > delta_v > 0"}
		}
		e := abs(sl) / dl
		if ev := abs(sv) / dv; ev > e {
			e = ev
		}
		if e <= T(4*eps) || (e <= T(1024*eps) && e >= prev) {
			return saturationResult(fluid, t, tau, dl, dv, iterations)
		}
		prev = e
	}
	return Saturation[T]{}, &NoConvergenceError{Reason: "saturation iteration exceeded 100 steps"}
}

// NewVaporization computes Dh=h_v-h_l, Ds=s_v-s_l and DpDt=Dh/(t*(1/rho_v-1/rho_l)).
// Units are J/mol, J/(mol K), Pa/K; t is in K and starts are in mol/m^3.
// Errors: those of SaturationT then NewState for liquid and vapor; NoValueError for nonfinite outputs.
func NewVaporization[T Float](fluid *Fluid[T], t, rhoL0, rhoV0 T) (Vaporization[T], error) {
	sat, err := SaturationT(fluid, t, rhoL0, rhoV0)
	if err != nil {
		return Vaporization[T]{}, err
	}
	l, err := NewState(fluid, t, sat.RhoL)
	if err != nil {
		return Vaporization[T]{}, err
	}
	v, err := NewState(fluid, t, sat.RhoV)
	if err != nil {
		return Vaporization[T]{}, err
	}
	dh, ds := v.H-l.H, v.S-l.S
	dpdt := dh / T(t*T(T(1/sat.RhoV)-T(1/sat.RhoL)))
	if !isFinite(dh) || !isFinite(ds) || !isFinite(dpdt) {
		return Vaporization[T]{}, &NoValueError{Reason: "vaporization output is not finite"}
	}
	return Vaporization[T]{sat, dh, ds, dpdt}, nil
}

func saturationBranchSlopes[T Float](fluid *Fluid[T], t, rho, d T) ([3]T, error) {
	s, err := NewState(fluid, t, rho)
	if err != nil {
		return [3]T{}, err
	}
	drho := (d - s.DpDt) / s.DpDrho
	dh := T(s.Cv+T(s.DpDt/rho)) + T(T(T(s.DpDrho/rho)-T(T(t*s.DpDt)/T(rho*rho)))*drho)
	csat := s.Cv - T(T(T(t*s.DpDt)/T(rho*rho))*drho)
	return [3]T{drho, dh, csat}, nil
}

// NewSaturationSlopes computes drho/dT=(D-dp_dt)/dp_drho,
// dh/dT=cv+dp_dt/rho+(dp_drho/rho-t*dp_dt/rho^2)*drho/dT and
// c_sat=cv-t*dp_dt/rho^2*drho/dT at coexistence. Units are those of SaturationSlopes;
// t is in K, liquid0 and vapor0 in mol/m^3. Errors: those of NewVaporization and
// NewState, in liquid then vapor order; NoValueError for a nonfinite slope.
func NewSaturationSlopes[T Float](fluid *Fluid[T], t, liquid0, vapor0 T) (SaturationSlopes[T], error) {
	vap, err := NewVaporization(fluid, t, liquid0, vapor0)
	if err != nil {
		return SaturationSlopes[T]{}, err
	}
	l, err := saturationBranchSlopes(fluid, t, vap.Sat.RhoL, vap.DpDt)
	if err != nil {
		return SaturationSlopes[T]{}, err
	}
	v, err := saturationBranchSlopes(fluid, t, vap.Sat.RhoV, vap.DpDt)
	if err != nil {
		return SaturationSlopes[T]{}, err
	}
	for _, x := range [6]T{l[0], l[1], l[2], v[0], v[1], v[2]} {
		if !isFinite(x) {
			return SaturationSlopes[T]{}, &NoValueError{Reason: "saturation slope is not finite"}
		}
	}
	return SaturationSlopes[T]{vap, l[0], v[0], l[1], v[1], l[2], v[2]}, nil
}
