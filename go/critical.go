package helmholtz

import "math"

// CriticalPoint is a critical point found by NewCriticalPoint: T in K, Rho in mol/m^3, P in Pa.
// Iterations is the Newton step count from 1 to 100.
type CriticalPoint[T Float] struct {
	T, Rho, P  T
	Iterations uint32
}

var errNoCritical = &NoConvergenceError{Reason: "critical point iteration failed"}

// criticalPair returns the stiffness and its density slope (4th order central difference, step h*d).
func criticalPair[T Float](fluid *Fluid[T], d, tau, h T) ([2]T, error) {
	s := func(x T) (T, error) { return stiffness(fluid, fluid.TRed/tau, T(x*fluid.RhoRed)) }
	step := T(h * d)
	var v [5]T
	for i, k := range [5]T{1, -1, 2, -2, 0} {
		x, err := s(d + T(k*step))
		if err != nil {
			return [2]T{}, err
		}
		v[i] = x
	}
	near, far := v[0]-v[1], v[2]-v[3]
	slope := T(T(8*near)-far) / T(12*step)
	return [2]T{v[4], slope}, nil
}

// NewCriticalPoint finds the critical point, where dp/drho = d2p/drho2 = 0, from a start
// (t0 in K, rho0 in mol/m^3) by Newton iteration on (delta, tau) for the stiffness and its density
// slope; the Jacobian is by finite differences, so accuracy is about eps^0.8 relative.
// Errors: InvalidInputError for the fluid, t0 (finite, >0), rho0 (finite, 0<rho0<=RhoMax);
// NoValueError for a nonfinite pressure; NoConvergenceError for a singular step or 100 steps.
// The result is one solution near the start; models with non-analytic terms can fail.
func NewCriticalPoint[T Float](fluid *Fluid[T], t0, rho0 T) (CriticalPoint[T], error) {
	if err := firstError(fluid.Check(), checkPositive("t0", t0), checkPositive("rho0", rho0),
		checkRule("rho0", rho0 <= fluid.RhoMax, "must not exceed rho_max")); err != nil {
		return CriticalPoint[T]{}, err
	}
	eps := epsilon[T]()
	h := exp(T(ln(eps) * fromF64[T](0.2)))
	d, tau, prev := rho0/fluid.RhoRed, fluid.TRed/t0, T(math.Inf(1))
	for iterations := uint32(1); iterations <= 100; iterations++ {
		stepD, stepT, size, err := criticalStep(fluid, d, tau, h)
		if err != nil {
			return CriticalPoint[T]{}, err
		}
		lam := T(1)
		if size > 0.25 {
			lam = 0.25 / size
		}
		d, tau = d+T(lam*stepD), tau+T(lam*stepT)
		if T(d*fluid.RhoRed) > fluid.RhoMax {
			return CriticalPoint[T]{}, errNoCritical
		}
		e := T(lam * size)
		if e <= T(4*eps) || (e <= T(h*h) && e >= prev) {
			t, rho := fluid.TRed/tau, T(d*fluid.RhoRed)
			a, err := Alphar(&fluid.Residual, d, tau)
			if err != nil {
				return CriticalPoint[T]{}, err
			}
			p := T(T(T(rho*fluid.R)*t) * T(1+T(d*a.AD)))
			if !isFinite(p) {
				return CriticalPoint[T]{}, &NoValueError{Reason: "critical pressure is not finite"}
			}
			return CriticalPoint[T]{t, rho, p, iterations}, nil
		}
		prev = e
	}
	return CriticalPoint[T]{}, errNoCritical
}

// SaturationTFromAncillary is SaturationT with start densities from two caller ancillary fits
// (they use fluid.TCrit and fluid.RhoCrit); t is in K.
// Errors: the liquid fit, the vapor fit and SaturationT, in that order.
func SaturationTFromAncillary[T Float](fluid *Fluid[T], liquid, vapor []AncillaryTerm[T], t T) (Saturation[T], error) {
	rhoL0, err := AncillaryLiquidDensity(liquid, fluid.TCrit, fluid.RhoCrit, t)
	if err != nil {
		return Saturation[T]{}, err
	}
	vaporStart, err := AncillaryVaporDensity(vapor, fluid.TCrit, fluid.RhoCrit, t)
	if err != nil {
		return Saturation[T]{}, err
	}
	return SaturationT(fluid, t, rhoL0, vaporStart)
}

// branchRoot bisects p(rho)=p on a branch where pressure increases from lo to hi and returns the
// density and delta*alphar_d+alphar+ln(delta).
func branchRoot[T Float](fluid *Fluid[T], t, p, lo, hi T) (rho, k T, err error) {
	tau := fluid.TRed / t
	for range 200 {
		mid := lo + T((hi-lo)*0.5)
		if hi-lo <= T(T(4*epsilon[T]())*mid) {
			break
		}
		d := mid / fluid.RhoRed
		r, alphaErr := Alphar(&fluid.Residual, d, tau)
		if alphaErr != nil {
			return 0, 0, alphaErr
		}
		ifT(T(T(mid*fluid.R)*t)*T(1+T(d*r.AD))) < p {
			lo = mid
		} else {
			hi = mid
		}
	}
	rho = lo + T((hi-lo)*0.5)
	d := rho / fluid.RhoRed
	r, err := Alphar(&fluid.Residual, d, tau)
	if err != nil {
		return 0, 0, err
	}
	return rho, T(T(d*r.AD)+r.A) + ln(d), nil
}

// SaturationTFromSpinodal solves saturation at t in K (0<t<TCrit) with no caller start: it finds
// the two spinodals, bisects the pressure between them 40 times until the stable branches have
// nearly equal Gibbs energy, then polishes with SaturationT.
// Errors: InvalidInputError for the fluid then t; those of SpinodalDensities and SaturationT;
// NoValueError for an empty pressure interval.
func SaturationTFromSpinodal[T Float](fluid *Fluid[T], t T) (Saturation[T], error) {
	if err := firstError(fluid.Check(), checkPositive("t", t), checkRule("t", t < fluid.TCrit, "must be less than t_crit")); err != nil {
		return Saturation[T]{}, err
	}
	sp, err := SpinodalDensities(fluid, t)
	if err != nil {
		return Saturation[T]{}, err
	}
	vs, ls := sp[0], sp[1]
	lo, hi, err := spinodalPressureBracket(fluid, t, vs, ls)
	if err != nil {
		return Saturation[T]{}, err
	}
	rl, rv := fluid.RhoMax, T(0)
	for range 40 {
		p := lo + T((hi-lo)*0.5)
		v, kv, err := branchRoot(fluid, t, p, 0, vs)
		if err != nil {
			return Saturation[T]{}, err
		}
		l, kl, err := branchRoot(fluid, t, p, ls, fluid.RhoMax)
		if err != nil {
			return Saturation[T]{}, err
		}
		rl, rv = l, v
		if kl > kv {
			lo = p
		} else {
			hi = p
		}
	}
	return SaturationT(fluid, t, rl, rv)
}

// spinodalPressureBracket returns the pressure interval (lower, upper) between the two spinodal
// densities vs (vapor) and ls (liquid) at t in K; the lower end is at least zero.
// Errors: those of Alphar; NoValueError for an empty interval.
func spinodalPressureBracket[T Float](fluid *Fluid[T], t, vs, ls T) (lower, upper T, err error) {
	pressure := func(rho T) (T, error) {
		d := rho / fluid.RhoRed
		r, alphaErr := Alphar(&fluid.Residual, d, fluid.TRed/t)
		if alphaErr != nil {
			return 0, alphaErr
		}
		return T(T(T(rho*fluid.R)*t) * T(1+T(d*r.AD))), nil
	}
	bottom, err := pressure(ls)
	if err != nil {
		return 0, 0, err
	}
	lo := T(0)
	if bottom > 0 {
		lo = bottom
	}
	hi, err := pressure(vs)
	if err != nil {
		return 0, 0, err
	}
	ordered := vs < ls && lo < hi
	if !ordered {
		return 0, 0, &NoValueError{Reason: "no pressure interval between the spinodals"}
	}
	return lo, hi, nil
}

// criticalStep returns the Newton step (in delta, in tau) and its larger relative size at (d, tau),
// with finite-difference step factor h.
// Errors: those of criticalPair; NoConvergenceError for a nonfinite step.
func criticalStep[T Float](fluid *Fluid[T], d, tau, h T) (stepD, stepT, size T, err error) {
	hd, ht := T(h*d), T(h*tau)
	pts := [5][2]T{{d, tau}, {d + hd, tau}, {d - hd, tau}, {d, tau + ht}, {d, tau - ht}}
	var r [5][2]T
	for i, p := range pts {
		r[i], err = criticalPair(fluid, p[0], p[1], h)
		if err != nil {
			return 0, 0, 0, err
		}
	}
	s, g := r[0][0], r[0][1]
	sD, gD := T(r[1][0]-r[2][0])/T(2*hd), T(r[1][1]-r[2][1])/T(2*hd)
	sT, gT := T(r[3][0]-r[4][0])/T(2*ht), T(r[3][1]-r[4][1])/T(2*ht)
	det := T(sD*gT) - T(sT*gD)
	stepD, stepT := T(T(sT*g)-T(s*gT))/det, T(T(s*gD)-T(sD*g))/det
	if !isFinite(stepD) || !isFinite(stepT) {
		return 0, 0, 0, errNoCritical
	}
	rd, rt := abs(stepD)/d, abs(stepT)/tau
	size := rd
	if rt > rd {
		size = rt
	}
	return stepD, stepT, size, nil
}
