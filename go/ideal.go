package helmholtz

import "math"

// Alpha0 returns dimensionless ln(delta)+A1+A2*tau+C*ln(tau)+sum N*tau^T+
// sum V*ln(1-exp(-Theta*tau)) and its plain partials. It checks Ideal, then
// positive finite delta and tau; InvalidInputError names the first bad field,
// and NoValueError reports nonfinite derivatives.
func Alpha0[T Float](ideal *Ideal[T], delta, tau T) (Derivs[T], error) {
	if err := firstError(ideal.Check(), checkPositive("delta", delta), checkPositive("tau", tau)); err != nil {
		return Derivs[T]{}, err
	}
	tau2 := tau * tau
	a := T(T(T(ln(delta)+ideal.A1)+T(ideal.A2*tau)) + T(ideal.C*ln(tau)))
	at := ideal.A2 + ideal.C/tau
	att := -(ideal.C / tau2)
	for _, term := range ideal.Power {
		p := term.N * powf(tau, term.T)
		a += p
		at += term.T * p / tau
		att += term.T * (term.T - 1) * p / tau2
	}
	ln2 := T(math.Ln2)
	for _, term := range ideal.Planck {
		x := term.Theta * tau
		q, m := exp(-x), expM1(-x)
		l := ln1p(-q)
		if x <= ln2 {
			l = ln(-m)
		}
		a += T(term.V * l)
		at += T(term.V * term.Theta * (q / -m))
		att -= T(term.V * term.Theta * term.Theta * (q / (m * m)))
	}
	return (Derivs[T]{a, 1 / delta, at, -(1 / (delta * delta)), 0, att}).finite()
}

// SinhCoshTerms returns dimensionless sum V*ln(sinh(Theta*tau)) minus
// sum V*ln(cosh(Theta*tau)) and plain partials. Density derivatives are zero.
// InvalidInputError names the first bad V or positive Theta (sinh before cosh),
// then positive finite tau. NoValueError reports nonfinite derivatives.
func SinhCoshTerms[T Float](sinh, cosh []PlanckEinstein[T], tau T) (Derivs[T], error) {
	for _, terms := range [][]PlanckEinstein[T]{sinh, cosh} {
		for _, term := range terms {
			if err := firstError(checkFinite("v", term.V), checkPositive("theta", term.Theta)); err != nil {
				return Derivs[T]{}, err
			}
		}
	}
	if err := checkPositive("tau", tau); err != nil {
		return Derivs[T]{}, err
	}
	ln2 := T(math.Ln2)
	var a, at, att T
	for i, terms := range [][]PlanckEinstein[T]{sinh, cosh} {
		for _, term := range terms {
			x := term.Theta * tau
			twice := 2 * x
			q, m := exp(-twice), expM1(-twice)
			p := 1 + q
			if i == 0 {
				l := ln1p(-q)
				if twice <= ln2 {
					l = ln(-m)
				}
				a += T(term.V * (T(x+l) - ln2))
				at += T(term.V * term.Theta * (p / -m))
				att -= T(term.V * term.Theta * term.Theta * (4 * q / (m * m)))
			} else {
				a -= T(term.V * (T(x+ln1p(q)) - ln2))
				at -= T(term.V * term.Theta * (-m / p))
				att -= T(term.V * term.Theta * term.Theta * (4 * q / (p * p)))
			}
		}
	}
	return (Derivs[T]{A: a, AT: at, ATt: att}).finite()
}
