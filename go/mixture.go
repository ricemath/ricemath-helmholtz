package helmholtz

// Mixture reducing functions, departure functions and the mixture Helmholtz energy; no data is shipped.
// n components have n(n-1)/2 pairs in the order (0,1), (0,2), ..., (1,2), ...; fractions sum to 1.
// Forms are from recall of Kunz and Wagner (2012) and Lemmon and Jacobsen; the papers were not read.

// PureCritical holds the critical values of a pure component: TC in K, RhoC in mol/m^3.
type PureCritical[T Float] struct{ TC, RhoC T }

// GergPair holds the dimensionless GERG-2008 parameters of the pair (i, j), i<j.
type GergPair[T Float] struct{ BetaT, GammaT, BetaV, GammaV T }

// LjPair holds the Lemmon-Jacobsen parameters of a pair: ZetaT in K, ZetaV in m^3/mol.
type LjPair[T Float] struct{ ZetaT, ZetaV T }

// Reducing holds the reducing values of a mixture: TR in K, RhoR in mol/m^3.
type Reducing[T Float] struct{ TR, RhoR T }

// Component is a pure component: its critical values and its two equation parts.
type Component[T Float] struct {
	Critical PureCritical[T]
	Ideal    Ideal[T]
	Residual Residual[T]
}

// MixtureAlpha holds the ideal and residual parts of the mixture alpha with their derivatives.
type MixtureAlpha[T Float] struct{ Ideal, Residual Derivs[T] }

// GergTerm is the dimensionless N*delta^D*tau^T*exp(-Eta*(delta-Epsilon)^2-Beta*(delta-Gamma)).
type GergTerm[T Float] struct {
	N                            T
	D                            uint32
	T, Eta, Epsilon, Beta, Gamma T
}

func gergOne[T Float](term GergTerm[T], delta, tau T) Derivs[T] {
	de, eta := delta-term.Epsilon, term.Eta
	w := -(2 * eta * de) - term.Beta
	c := term.N * powf(tau, term.T) * exp(T(-(eta*de*de))-T(term.Beta*(delta-term.Gamma)))
	d := T(term.D)
	dd, dd1 := powi(delta, term.D), powi(delta, term.D-1)
	a := c * dd
	ad := c * T(T(d*dd1)+T(dd*w))
	add := c * T(T(secondPower(term.D, delta)+T(2*d*dd1*w))+T(dd*T(T(w*w)-T(2*eta))))
	t := term.T
	return Derivs[T]{a, ad, t * a / tau, add, t * ad / tau, t * (t - 1) * a / (tau * tau)}
}

// GergTerms sums GERG-2008 exponential-Gaussian terms and their partials in slice order.
func GergTerms[T Float](terms []GergTerm[T], delta, tau T) (Derivs[T], error) {
	for _, v := range terms {
		if err := firstError(checkFinite("n", v.N), checkRule("d", v.D >= 1 && v.D <= 64, "must be in 1..=64"), checkFinite("t", v.T), checkNonNegative("eta", v.Eta), checkFinite("epsilon", v.Epsilon), checkNonNegative("beta", v.Beta), checkFinite("gamma", v.Gamma)); err != nil {
			return Derivs[T]{}, err
		}
	}
	if err := checkPoint(delta, tau); err != nil {
		return Derivs[T]{}, err
	}
	var sum Derivs[T]
	for _, v := range terms {
		sum = sum.Plus(gergOne(v, delta, tau))
	}
	return sum.finite()
}

func checkFractions[T Float](x []T) error {
	var sum T
	for _, v := range x {
		if err := checkNonNegative("x", v); err != nil {
			return err
		}
		sum += v
	}
	tol := max(64*epsilon[T](), T(1e-10))
	return checkRule("x", abs(sum-1) <= tol, "must sum to 1")
}

func pairCount(n int) int {
	if n < 1 {
		return 0
	}
	return n * (n - 1) / 2
}

// pairTerm is a value and its derivatives with respect to x_i and x_j.
type pairTerm[T Float] [3]T

func gergPair[T Float](xi, xj, beta, gamma, y T) pairTerm[T] {
	b2 := beta * beta
	den := b2*xi + xj
	if den <= 0 {
		return pairTerm[T]{}
	}
	c, q := 2*beta*gamma*y, xi*xj*(xi+xj)/den
	return pairTerm[T]{c * q, c * (xj*(2*xi+xj) - q*b2) / den, c * (xi*(xi+2*xj) - q) / den}
}

// reduce is the sum shared by both methods, for T_r and the molar volume v=1/rho_r. The pure
// part is x^2*Y when quadratic, else x*Y.
func reduce[T Float, P any](x []T, pure []PureCritical[T], pairs []P, quadratic bool, dtDx, drhoDx []T, terms func(P, [2]T, [2]PureCritical[T]) [2]pairTerm[T]) (Reducing[T], error) {
	n := len(x)
	if err := firstError(
		checkRule("pure", len(pure) == n, "needs one entry per component"),
		checkRule("pairs", len(pairs) == pairCount(n), "needs n (n - 1) / 2 entries"),
		checkRule("dt_dx", len(dtDx) == n, "needs one entry per component"),
		checkRule("drho_dx", len(drhoDx) == n, "needs one entry per component"),
		checkFractions(x),
	); err != nil {
		return Reducing[T]{}, err
	}
	for _, c := range pure {
		if err := firstError(checkPositive("t_c", c.TC), checkPositive("rho_c", c.RhoC)); err != nil {
			return Reducing[T]{}, err
		}
	}
	var t, v T
	for i, xi := range x {
		vc := 1 / pure[i].RhoC
		weight, slope := xi, T(1)
		if quadratic {
			weight, slope = xi*xi, 2*xi
		}
		t += weight * pure[i].TC
		v += weight * vc
		dtDx[i] = slope * pure[i].TC
		drhoDx[i] = slope * vc
	}
	k := 0
	for i := range x {
		for j := i + 1; j < n; j++ {
			p := terms(pairs[k], [2]T{x[i], x[j]}, [2]PureCritical[T]{pure[i], pure[j]})
			k++
			t, v = t+p[0][0], v+p[1][0]
			dtDx[i], dtDx[j] = dtDx[i]+p[0][1], dtDx[j]+p[0][2]
			drhoDx[i], drhoDx[j] = drhoDx[i]+p[1][1], drhoDx[j]+p[1][2]
		}
	}
	rhoR := 1 / v // drhoDx holds dv/dx until the loop below
	for i := range drhoDx {
		drhoDx[i] = -(drhoDx[i] * rhoR * rhoR)
	}
	if !(isFinite(t) && t > 0 && isFinite(rhoR) && rhoR > 0) || checkSlopes(dtDx) != nil || checkSlopes(drhoDx) != nil {
		return Reducing[T]{}, &NoValueError{Reason: "the reducing values are not finite and positive"}
	}
	return Reducing[T]{t, rhoR}, nil
}

// ReducingGerg returns the GERG-2008 reducing functions T_r(x) in K and rho_r(x) in mol/m^3
func ReducingGerg[T Float](x []T, pure []PureCritical[T], pairs []GergPair[T], dtDx, drhoDx []T) (Reducing[T], error) {
	for _, p := range pairs {
		if err := firstError(checkPositive("beta_t", p.BetaT), checkPositive("gamma_t", p.GammaT), checkPositive("beta_v", p.BetaV), checkPositive("gamma_v", p.GammaV)); err != nil {
			return Reducing[T]{}, err
		}
	}
	third := 1 / T(3)
	return reduce(x, pure, pairs, true, dtDx, drhoDx, func(p GergPair[T], f [2]T, c [2]PureCritical[T]) [2]pairTerm[T] {
		tij := sqrt(c[0].TC * c[1].TC)
		s := powf(1/c[0].RhoC, third) + powf(1/c[1].RhoC, third)
		vij := T(0.125) * s * s * s
		return [2]pairTerm[T]{gergPair(f[0], f[1], p.BetaT, p.GammaT, tij), gergPair(f[0], f[1], p.BetaV, p.GammaV, vij)}
	})
}

// ReducingLj returns the Lemmon-Jacobsen reducing functions: T_r = sum x_i T_ci + sum_{i<j} x_i x_j zeta_t
func ReducingLj[T Float](x []T, pure []PureCritical[T], pairs []LjPair[T], dtDx, drhoDx []T) (Reducing[T], error) {
	for _, p := range pairs {
		if err := firstError(checkFinite("zeta_t", p.ZetaT), checkFinite("zeta_v", p.ZetaV)); err != nil {
			return Reducing[T]{}, err
		}
	}
	return reduce(x, pure, pairs, false, dtDx, drhoDx, func(p LjPair[T], f [2]T, _ [2]PureCritical[T]) [2]pairTerm[T] {
		return [2]pairTerm[T]{{f[0] * f[1] * p.ZetaT, f[1] * p.ZetaT, f[0] * p.ZetaT}, {f[0] * f[1] * p.ZetaV, f[1] * p.ZetaV, f[0] * p.ZetaV}}
	})
}

// MixtureAlphaOf returns alpha = sum x_i (alpha0_i(delta_i, tau_i) + ln x_i) + sum x_i alphar_i(delta, tau)
func MixtureAlphaOf[T Float](x []T, components []Component[T], reducing Reducing[T], delta, tau T, idealDx, residualDx []T) (MixtureAlpha[T], error) {
	n := len(x)
	if err := firstError(
		checkRule("components", len(components) == n, "needs one entry per component"),
		checkRule("ideal_dx", len(idealDx) == n, "needs one entry per component"),
		checkRule("residual_dx", len(residualDx) == n, "needs one entry per component"),
		checkFractions(x),
		checkPositive("t_r", reducing.TR), checkPositive("rho_r", reducing.RhoR),
		checkPositive("delta", delta), checkPositive("tau", tau),
	); err != nil {
		return MixtureAlpha[T]{}, err
	}
	var ideal, residual Derivs[T]
	for i, xi := range x {
		c := &components[i]
		if err := firstError(checkPositive("t_c", c.Critical.TC), checkPositive("rho_c", c.Critical.RhoC)); err != nil {
			return MixtureAlpha[T]{}, err
		}
		s := reducing.RhoR / c.Critical.RhoC
		r := c.Critical.TC / reducing.TR
		pure, err := Alpha0(&c.Ideal, delta*s, tau*r)
		if err != nil {
			return MixtureAlpha[T]{}, err
		}
		res, err := Alphar(&c.Residual, delta, tau)
		if err != nil {
			return MixtureAlpha[T]{}, err
		}
		lnX := ln(xi)
		idealDx[i] = pure.A + lnX + 1
		residualDx[i] = res.A
		ideal = ideal.Plus(Derivs[T]{xi*pure.A + mixLn(xi, lnX), xi * pure.AD * s, xi * pure.AT * r, xi * pure.ADd * s * s, xi * pure.ADt * s * r, xi * pure.ATt * r * r})
		residual = residual.Plus(scaled(res, xi))
	}
	fi, err := ideal.finite()
	fr, err2 := residual.finite()
	return MixtureAlpha[T]{fi, fr}, firstError(err, err2)
}

// DeparturePair holds F_ij and the terms of alphar_ij(delta, tau) of the pair (i, j), i<j.
// Pairs that share one set of terms, each with its own F, are generalized; own terms with F=1
// are binary-specific.
type DeparturePair[T Float] struct {
	F     T
	Power []PowerTerm[T]
	Gerg  []GergTerm[T]
}

func addDeparture[T Float](x []T, pairs []DeparturePair[T], delta, tau T, dx []T) (Derivs[T], error) {
	n := len(x)
	if err := checkRule("pairs", len(pairs) == pairCount(n), "needs n (n - 1) / 2 entries"); err != nil {
		return Derivs[T]{}, err
	}
	var sum Derivs[T]
	k := 0
	for i, xi := range x {
		for j := i + 1; j < n; j++ {
			pair := pairs[k]
			k++
			if err := checkFinite("f", pair.F); err != nil {
				return Derivs[T]{}, err
			}
			p, err := PowerTerms(pair.Power, delta, tau)
			g, err2 := GergTerms(pair.Gerg, delta, tau)
			if err = firstError(err, err2); err != nil {
				return Derivs[T]{}, err
			}
			part := p.Plus(g)
			dx[i] += x[j] * pair.F * part.A
			dx[j] += xi * pair.F * part.A
			w := xi * x[j] * pair.F
			sum = sum.Plus(scaled(part, w))
		}
	}
	return sum.finite()
}

func scaled[T Float](d Derivs[T], w T) Derivs[T] {
	return Derivs[T]{w * d.A, w * d.AD, w * d.AT, w * d.ADd, w * d.ADt, w * d.ATt}
}

func mixLn[T Float](xi, lnX T) T {
	if xi > 0 {
		return xi * lnX
	}
	return 0
}

func checkSlopes[T Float](values []T) error {
	for _, v := range values {
		if !isFinite(v) {
			return &NoValueError{Reason: "a composition derivative is not finite"}
		}
	}
	return nil
}

// Departure returns sum_{i<j} x_i x_j F_ij alphar_ij(delta, tau) with its partials at constant x; dx[i] gets
// sum_{j!=i} x_j F_ij alphar_ij. InvalidInputError for bad input; NoValueError for a nonfinite result.
func Departure[T Float](x []T, pairs []DeparturePair[T], delta, tau T, dx []T) (Derivs[T], error) {
	if err := firstError(checkRule("dx", len(dx) == len(x), "needs one entry per component"), checkFractions(x), checkPoint(delta, tau)); err != nil {
		return Derivs[T]{}, err
	}
	clear(dx)
	sum, err := addDeparture(x, pairs, delta, tau, dx)
	return sum, firstError(err, checkSlopes(dx))
}

// MixtureAlphaDeparture is MixtureAlphaOf plus Departure added to Residual and residualDx.
func MixtureAlphaDeparture[T Float](x []T, components []Component[T], reducing Reducing[T], pairs []DeparturePair[T], delta, tau T, idealDx, residualDx []T) (MixtureAlpha[T], error) {
	m, err := MixtureAlphaOf(x, components, reducing, delta, tau, idealDx, residualDx)
	if err != nil {
		return MixtureAlpha[T]{}, err
	}
	sum, err := addDeparture(x, pairs, delta, tau, residualDx)
	if err = firstError(err, checkSlopes(residualDx)); err == nil {
		m.Residual, err = m.Residual.Plus(sum).finite()
	}
	return m, err
}
