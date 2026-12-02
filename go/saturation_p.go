package helmholtz

import "math"

// SaturationP is the solution of p_l = p_v = p and K_l = K_v with K = delta*alphar_d+alphar+ln(delta).
// T is the saturation temperature in K, RhoL and RhoV are the liquid and vapor densities in mol/m^3,
// Iterations is the Newton step count from 1 to 100.
type SaturationP[T Float] struct {
	T, RhoL, RhoV T
	Iterations    uint32
}

type satParts[T Float] struct{ pp, pr, pt, k, kr, kt T }

func satPartsAt[T Float](fluid *Fluid[T], t, rho T) (satParts[T], error) {
	delta := rho / fluid.RhoRed
	tau := fluid.TRed / t
	r, err := Alphar(&fluid.Residual, delta, tau)
	if err != nil {
		return satParts[T]{}, err
	}
	rt := T(fluid.R * t)
	x1 := T(delta * r.AD)
	return satParts[T]{
		pp: T(T(rho*rt) * T(1+x1)),
		pr: T(rt * T(T(1+T(2*x1))+T(T(delta*delta)*r.ADd))),
		pt: T(T(rho*fluid.R) * T(T(1+x1)-T(T(delta*tau)*r.ADt))),
		k:  T(T(x1+r.A) + ln(delta)),
		kr: T(T(T(2*r.AD)+T(delta*r.ADd))+T(1/delta)) / fluid.RhoRed,
		kt: T(-T(tau/t)) * T(T(delta*r.ADt)+r.AT),
	}, nil
}

func det3[T Float](m [3][3]T) T {
	a, b, c, d, e, f, g, h, i := m[0][0], m[0][1], m[0][2], m[1][0], m[1][1], m[1][2], m[2][0], m[2][1], m[2][2]
	return T(T(a*T(T(e*i)-T(f*h))) - T(b*T(T(d*i)-T(f*g)))) + T(c*T(T(d*h)-T(e*g)))
}

func newtonStep[T Float](a, b *satParts[T], p T) [3]T {
	u, v, w := -T(T(a.pp/p)-1), -T(T(b.pp/p)-1), -T(a.k-b.k)
	m := [3][3]T{{a.pt / p, a.pr / p, 0}, {b.pt / p, 0, b.pr / p}, {a.kt - b.kt, a.kr, -b.kr}}
	det := det3(m)
	col := func(j int, rhs [3]T) T {
		c := m
		for r := range 3 {
			c[r][j] = rhs[r]
		}
		return det3(c) / det
	}
	rhs := [3]T{u, v, w}
	return [3]T{col(0, rhs), col(1, rhs), col(2, rhs)}
}

func haltStep[T Float](x, s [3]T, tc T) ([3]T, T, error) {
	lam := T(1)
	for range 30 {
		next := [3]T{x[0] + T(lam*s[0]), x[1] + T(lam*s[1]), x[2] + T(lam*s[2])}
		if next[0] > 0 && next[0] < tc && next[1] > next[2] && next[2] > 0 && isFinite(next[0]) && isFinite(next[1]) && isFinite(next[2]) {
			var e T
			for j := range 3 {
				if rel := abs(T(lam*s[j])) / next[j]; rel > e {
					e = rel
				}
			}
			return next, e, nil
		}
		lam /= 2
	}
	return x, 0, &NoConvergenceError{Reason: "saturation pressure step halving exhausted"}
}

func checkSaturationPInputs[T Float](fluid *Fluid[T], p, t0, rhoL0, vaporStart T) error {
	return firstError(fluid.Check(), checkPositive("p", p), checkRule("p", p < fluid.PCrit, "must be below p_crit"),
		checkPositive("t0", t0), checkRule("t0", t0 < fluid.TCrit, "must be below t_crit"),
		checkPositive("rho_l0", rhoL0), checkPositive("rho_v0", vaporStart),
		checkRule("rho_v0", vaporStart < rhoL0, "must be below rho_l0"))
}

// NewSaturationP solves p_l = p_v = p and K_l = K_v by Newton's method with a 3 x 3 Cramer solve and
// step halving; p in Pa, t0 in K, rhoL0 and vaporStart in mol/m^3.
// Errors: InvalidInputError for the fluid, p (finite, 0 < p < PCrit), t0 (0 < t0 < TCrit), rho_l0 (>0),
// rho_v0 (0 < rho_v0 < rho_l0) in that order; NoValueError for a nonfinite evaluation;
// NoConvergenceError after exhausted step halving or 100 Newton steps.
func NewSaturationP[T Float](fluid *Fluid[T], p T, t0 T, rhoL0 T, vaporStart T) (SaturationP[T], error) {
	if err := checkSaturationPInputs(fluid, p, t0, rhoL0, vaporStart); err != nil {
		return SaturationP[T]{}, err
	}
	x, prev, eps := [3]T{t0, rhoL0, vaporStart}, T(math.Inf(1)), epsilon[T]()
	for it := uint32(1); it <= 100; it++ {
		a, err := satPartsAt(fluid, x[0], x[1])
		if err != nil {
			return SaturationP[T]{}, err
		}
		b, err := satPartsAt(fluid, x[0], x[2])
		if err != nil {
			return SaturationP[T]{}, err
		}
		next, e, err := haltStep(x, newtonStep(&a, &b, p), fluid.TCrit)
		if err != nil {
			return SaturationP[T]{}, err
		}
		x = next
		if e <= T(4*eps) || (e <= T(1024*eps) && e >= prev) {
			return SaturationP[T]{x[0], x[1], x[2], it}, nil
		}
		prev = e
	}
	return SaturationP[T]{}, &NoConvergenceError{Reason: "saturation pressure iteration exhausted"}
}

// AncillaryTemperature inverts an increasing ancillary pressure fit in K by bisection on ln(p_fit/p),
// stopping at width 4*eps*t; tMin in K, p in Pa.
// Errors: InvalidInputError as AncillaryPressure, then t_min (0 < tMin < tCrit) and p (0 < p < pCrit);
// NoValueError below the bracket; NoConvergenceError after 200 halvings.
func AncillaryTemperature[T Float](terms []AncillaryTerm[T], tCrit T, pCrit T, tMin T, p T) (T, error) {
	if _, err := AncillaryPressure(terms, tCrit, pCrit, tCrit); err != nil {
		return 0, err
	}
	if err := firstError(checkPositive("t_min", tMin), checkRule("t_min", tMin < tCrit, "must be below t_crit"),
		checkPositive("p", p), checkRule("p", p < pCrit, "must be below p_crit")); err != nil {
		return 0, err
	}
	lower, err := AncillaryPressure(terms, tCrit, pCrit, tMin)
	if err != nil {
		return 0, err
	}
	if p < lower {
		return 0, &NoValueError{Reason: "pressure below ancillary bracket"}
	}
	if p == lower {
		return tMin, nil
	}
	lo, hi := tMin, tCrit
	for range 200 {
		t := lo + T(hi-lo)/2
		pt, err := AncillaryPressure(terms, tCrit, pCrit, t)
		if err != nil {
			return 0, err
		}
		residual := ln(T(pt / p))
		if residual == 0 || hi-lo <= T(T(4*epsilon[T]())*t) {
			return t, nil
		}
		if residual < 0 {
			lo = t
		} else {
			hi = t
		}
	}
	return 0, &NoConvergenceError{Reason: "ancillary temperature bisection exhausted"}
}

// SaturationPFromAncillary solves saturation at p in Pa using three caller ancillary fits for the
// start (tMin in K). Errors: those of AncillaryTemperature, AncillaryLiquidDensity,
// AncillaryVaporDensity and NewSaturationP, in that order.
func SaturationPFromAncillary[T Float](fluid *Fluid[T], pressure []AncillaryTerm[T], liquid []AncillaryTerm[T], vapor []AncillaryTerm[T], tMin T, p T) (SaturationP[T], error) {
	t0, err := AncillaryTemperature(pressure, fluid.TCrit, fluid.PCrit, tMin, p)
	if err != nil {
		return SaturationP[T]{}, err
	}
	rhoL0, err := AncillaryLiquidDensity(liquid, fluid.TCrit, fluid.RhoCrit, t0)
	if err != nil {
		return SaturationP[T]{}, err
	}
	vaporStart, err := AncillaryVaporDensity(vapor, fluid.TCrit, fluid.RhoCrit, t0)
	if err != nil {
		return SaturationP[T]{}, err
	}
	return NewSaturationP(fluid, p, t0, rhoL0, vaporStart)
}
