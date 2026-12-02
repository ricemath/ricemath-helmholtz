package helmholtz

import "math"

type pressPoint[T Float] struct{ f, s, k T }

// press returns residual pressure, slope and reduced Gibbs energy up to a function of T.
func press[T Float](fluid *Fluid[T], p, rt, tau, rho T) (pressPoint[T], bool) {
	delta := rho / fluid.RhoRed
	r, err := Alphar(&fluid.Residual, delta, tau)
	if err != nil {
		return pressPoint[T]{}, false
	}
	x1 := T(delta * r.AD)
	f := T(T(rho*rt)*T(1+x1)) - p
	s := T(rt * T(T(1+T(2*x1))+T(T(delta*delta)*r.ADd)))
	k := T(T(x1+r.A) + ln(delta))
	if !isFinite(f) || !isFinite(s) || !isFinite(k) {
		return pressPoint[T]{}, false
	}
	return pressPoint[T]{f, s, k}, true
}

func densityBranch[T Float](fluid *Fluid[T], p, rt, tau, rho0 T) (T, bool) {
	rho, prev := rho0, T(math.Inf(1))
	eps := epsilon[T]()
	for range 200 {
		pt, ok := press(fluid, p, rt, tau, rho)
		if !ok || pt.s <= 0 {
			return 0, false
		}
		step := pt.f / pt.s
		next := rho - step
		if !isFinite(next) || next <= 0 || next > fluid.RhoMax {
			return 0, false
		}
		size := abs(step)
		if size <= T(T(4*eps)*next) || (size <= T(T(1024*eps)*next) && size >= prev) {
			return next, true
		}
		prev, rho = size, next
	}
	return 0, false
}

func stableRoot[T Float](fluid *Fluid[T], p, rt, tau, l, v T) (T, error) {
	if abs(l-v) <= T(T(1024*epsilon[T]())*l) {
		return v, nil
	}
	pl, okl := press(fluid, p, rt, tau, l)
	pv, okv := press(fluid, p, rt, tau, v)
	if !okl || !okv {
		return 0, &NoValueError{Reason: "non-finite Gibbs energy"}
	}
	if pl.k < pv.k {
		return l, nil
	}
	return v, nil
}

// DensityPt returns the density in mol/m^3 solving p = rho*R*t*(1+delta*alphar_d), p in Pa and t in K,
// as the mechanically stable root in (0, RhoMax] of the asked phase; a missing branch falls back to the other.
// Errors: InvalidInputError for the fluid, p, t in that order; NoValueError when no branch converges
// or a Gibbs energy is not finite.
func DensityPt[T Float](fluid *Fluid[T], p, t T, phase Phase) (T, error) {
	if err := firstError(fluid.Check(), checkPositive("p", p), checkPositive("t", t)); err != nil {
		return 0, err
	}
	rt := T(fluid.R * t)
	tau := fluid.TRed / t
	v, okv := densityBranch(fluid, p, rt, tau, p/rt)
	var l T
	okl := false
	if pt, ok := press(fluid, p, rt, tau, fluid.RhoMax); ok && pt.f >= 0 {
		l, okl = densityBranch(fluid, p, rt, tau, fluid.RhoMax)
	}
	switch {
	case okl && okv:
		switch phase {
		case PhaseLiquid:
			return l, nil
		case PhaseVapor:
			return v, nil
		case PhaseStable:
		}
		return stableRoot(fluid, p, rt, tau, l, v)
	case okl:
		return l, nil
	case okv:
		return v, nil
	}
	return 0, &NoValueError{Reason: "neither density branch converged to a root"}
}

var errNoSpinodal = &NoValueError{Reason: "no spinodal bracket"}

func stiffness[T Float](fluid *Fluid[T], t, rho T) (T, error) {
	d := rho / fluid.RhoRed
	r, err := Alphar(&fluid.Residual, d, fluid.TRed/t)
	if err != nil {
		return 0, err
	}
	s := T(T(1+T(T(2*d)*r.AD)) + T(T(d*d)*r.ADd))
	if !isFinite(s) {
		return 0, errNoSpinodal
	}
	return s, nil
}

func spinodalGrid[T Float](fluid *Fluid[T], i uint32) T {
	return T(fluid.RhoMax * exp(T(fromF64[T](-40*math.Ln2)*fromF64[T](float64(i)/512))))
}

func bisectSpinodal[T Float](fluid *Fluid[T], t, a, b, sa T) (T, error) {
	for range 200 {
		mid := a + T((b-a)*0.5)
		if abs(b-a) <= T(T(4*epsilon[T]())*mid) {
			return mid, nil
		}
		sm, err := stiffness(fluid, t, mid)
		if err != nil {
			return 0, err
		}
		if sm == 0 {
			return mid, nil
		}
		if (sm < 0) == (sa < 0) {
			a, sa = mid, sm
		} else {
			b = mid
		}
	}
	return 0, &NoConvergenceError{Reason: "bisection exceeded 200 steps"}
}

func spinodal[T Float](fluid *Fluid[T], t T, vapor bool) (T, error) {
	at := func(i uint32) T {
		if vapor {
			i = 512 - i
		}
		return spinodalGrid(fluid, i)
	}
	a := at(0)
	sa, err := stiffness(fluid, t, a)
	for i := uint32(1); i <= 512 && err == nil; i++ {
		b := at(i)
		var sb T
		if sb, err = stiffness(fluid, t, b); err != nil {
			break
		}
		if sa == 0 {
			return a, nil
		} else if sb == 0 {
			return b, nil
		}
		if (sa < 0) != (sb < 0) {
			return bisectSpinodal(fluid, t, a, b, sa)
		}
		a, sa = b, sb
	}
	if err != nil {
		return 0, err
	}
	return 0, errNoSpinodal
}

// SpinodalDensities returns the least and greatest spinodal densities in mol/m^3 at t in K.
// It scans 512 logarithmic intervals from each end of [RhoMax*2^-40, RhoMax] for a sign change of
// 1+2*delta*alphar_d+delta^2*alphar_dd, then bisects to 4*eps*rho.
// Errors: InvalidInputError for the fluid then t; NoValueError when no root is bracketed or a value
// is not finite; NoConvergenceError when bisection exceeds 200 steps.
func SpinodalDensities[T Float](fluid *Fluid[T], t T) ([2]T, error) {
	if err := firstError(fluid.Check(), checkPositive("t", t)); err != nil {
		return [2]T{}, err
	}
	v, err := spinodal(fluid, t, true)
	if err != nil {
		return [2]T{}, err
	}
	l, err := spinodal(fluid, t, false)
	return [2]T{v, l}, err
}
