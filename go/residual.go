package helmholtz

// Explicit T conversions at product/sum boundaries preserve rounding without fused operations.

func checkPoint[T Float](delta, tau T) error {
	return firstError(checkNonNegative("delta", delta), checkPositive("tau", tau))
}

func secondPower[T Float](d uint32, delta T) T {
	if d >= 2 {
		return T(d) * T(d-1) * powi(delta, d-2)
	}
	return 0
}

func powerOne[T Float](term PowerTerm[T], delta, tau T) Derivs[T] {
	var g, h T
	e := T(1)
	if term.L != 0 {
		l := T(term.L)
		dl := term.Gamma * powi(delta, term.L)
		g = l * dl
		h = l * term.Gamma * powi(delta, term.L-1)
		e = exp(-dl)
	}
	d := T(term.D)
	c := term.N * powf(tau, term.T) * e
	dd, dd1 := powi(delta, term.D), powi(delta, term.D-1)
	a := c * dd
	ad := c * (T(d*dd1) - T(dd*h))
	shift := T(2*d) - 1 + T(term.L)
	add := c * T(secondPower(term.D, delta)+T(dd1*h*(g-shift)))
	return Derivs[T]{a, ad, term.T * a / tau, add, term.T * ad / tau, term.T * (term.T - 1) * a / (tau * tau)}
}

func gaussOne[T Float](term GaussTerm[T], delta, tau T) Derivs[T] {
	de, tg := delta-term.Epsilon, tau-term.Gamma
	eta := term.Eta
	c := term.N * powf(tau, term.T) * exp(T(-(eta*de*de))-T(term.Beta*tg*tg))
	d := T(term.D)
	dd, dd1 := powi(delta, term.D), powi(delta, term.D-1)
	a := c * dd
	ad := c * T(T(d*dd1)-T(2*eta*de*dd))
	add := c * T(T(secondPower(term.D, delta)-T(4*eta*d*de*dd1))+T(T(T(4*eta*eta*de*de)-T(2*eta))*dd))
	f := term.T/tau - T(2*term.Beta*tg)
	return Derivs[T]{a, ad, a * f, add, ad * f, a * (T(f*f) - term.T/(tau*tau) - T(2*term.Beta))}
}

// deltaB returns Delta^b and its plain partials, stored in Derivs field order.
func deltaB[T Float](term NonAnalyticTerm[T], delta, tau T) (Derivs[T], error) {
	a, b, beta, bigA, bigB := term.A, term.B, term.Beta, term.BigA, term.BigB
	dm := delta - 1
	u := dm * dm
	e1 := T(0.5) / beta
	ue1, ue1m1, ua1 := powf(u, e1), powf(u, e1-1), powf(u, a-1)
	theta := T(1-tau) + T(bigA*ue1)
	dl := T(theta*theta) + T(bigB*u*ua1)
	if dl <= 0 {
		return Derivs[T]{}, &NoValueError{Reason: "Delta = 0 (delta = 1 and tau = 1): the second derivatives are infinite"}
	}
	p := T(bigA*theta*(2/beta)*ue1m1) + T(2*bigB*a*ua1)
	dld := dm * p
	dldd := T(T(T(p+T(4*bigB*a*(a-1)*ua1))+T(2*bigA*bigA/(beta*beta)*powf(u, T(2*e1)-1))) + T(bigA*theta*(4/beta)*(e1-1)*ue1m1))
	db := powf(dl, b)
	db1 := db / dl
	db2 := db1 / dl
	bm1 := b - 1
	return Derivs[T]{
		A: db, AD: b * db1 * dld,
		ADd: b * T(T(db1*dldd)+T(bm1*db2*dld*dld)),
		AT:  -2 * theta * b * db1,
		ATt: T(2*b*db1) + T(4*theta*theta*b*bm1*db2),
		ADt: T(-(bigA * b * (2 / beta) * db1 * dm * ue1m1)) - T(2*theta*b*bm1*db2*dld),
	}, nil
}

func nonanalyticOne[T Float](term NonAnalyticTerm[T], delta, tau T) (Derivs[T], error) {
	x, err := deltaB(term, delta, tau)
	if err != nil {
		return Derivs[T]{}, err
	}
	c, d, n := term.BigC, term.BigD, term.N
	dm := delta - 1
	u := dm * dm
	tm := tau - 1
	psi := exp(T(-(c * u)) - T(d*tm*tm))
	pd := -2 * c * dm * psi
	pdd := T(T(2*c*u)-1) * 2 * c * psi
	pt := -2 * d * tm * psi
	ptt := T(T(2*d*tm*tm)-1) * 2 * d * psi
	pm := 4 * c * d * dm * tm * psi
	db := x.A
	return Derivs[T]{
		A:   n * db * delta * psi,
		AD:  n * T(T(db*T(psi+T(delta*pd)))+T(x.AD*delta*psi)),
		AT:  n * delta * T(T(x.AT*psi)+T(db*pt)),
		ADd: n * T(T(T(db*T(T(2*pd)+T(delta*pdd)))+T(2*x.AD*T(psi+T(delta*pd))))+T(x.ADd*delta*psi)),
		ADt: n * T(T(T(T(db*T(pt+T(delta*pm)))+T(delta*x.AD*pt))+T(x.AT*T(psi+T(delta*pd))))+T(x.ADt*delta*psi)),
		ATt: n * delta * T(T(T(x.ATt*psi)+T(2*x.AT*pt))+T(db*ptt)),
	}, nil
}

func sumTerms[T Float, V any](terms []V, delta, tau T, check func([]V) error, one func(V, T, T) (Derivs[T], error)) (Derivs[T], error) {
	if err := firstError(check(terms), checkPoint(delta, tau)); err != nil {
		return Derivs[T]{}, err
	}
	var sum Derivs[T]
	for _, term := range terms {
		d, err := one(term, delta, tau)
		if err != nil {
			return Derivs[T]{}, err
		}
		sum = sum.Plus(d)
	}
	return sum.finite()
}

// PowerTerms returns dimensionless sum N*delta^D*tau^T*exp(-Gamma*delta^L) and partials (L=0 omits damping).
// InvalidInputError names the first bad coefficient, then delta>=0 or tau>0; NoValueError means nonfinite output.
func PowerTerms[T Float](terms []PowerTerm[T], delta, tau T) (Derivs[T], error) {
	return sumTerms(terms, delta, tau, checkPowerTerms[T], func(v PowerTerm[T], d, t T) (Derivs[T], error) { return powerOne(v, d, t), nil })
}

// GaussTerms returns dimensionless sum N*delta^D*tau^T*exp(-Eta*(delta-Epsilon)^2-Beta*(tau-Gamma)^2) and partials.
// InvalidInputError names the first bad coefficient, then delta>=0 or tau>0; NoValueError means nonfinite output.
func GaussTerms[T Float](terms []GaussTerm[T], delta, tau T) (Derivs[T], error) {
	return sumTerms(terms, delta, tau, checkGaussTerms[T], func(v GaussTerm[T], d, t T) (Derivs[T], error) { return gaussOne(v, d, t), nil })
}

// NonanalyticTerms returns dimensionless sum N*Delta^B*delta*psi and partials; Delta and psi follow NonAnalyticTerm.
// InvalidInputError names the first bad coefficient, then delta>=0 or tau>0; NoValueError means Delta=0 or nonfinite output.
func NonanalyticTerms[T Float](terms []NonAnalyticTerm[T], delta, tau T) (Derivs[T], error) {
	return sumTerms(terms, delta, tau, checkNonanalyticTerms[T], nonanalyticOne[T])
}

// Alphar returns dimensionless (PowerTerms+GaussTerms)+NonanalyticTerms and partials.
// Residual.Check precedes finite delta>=0 and tau>0 checks. InvalidInputError names
// the first bad input; NoValueError means Delta=0 or nonfinite output.
func Alphar[T Float](res *Residual[T], delta, tau T) (Derivs[T], error) {
	if err := firstError(res.Check(), checkPoint(delta, tau)); err != nil {
		return Derivs[T]{}, err
	}
	var sum Derivs[T]
	for _, call := range []func() (Derivs[T], error){
		func() (Derivs[T], error) { return PowerTerms(res.Power, delta, tau) },
		func() (Derivs[T], error) { return GaussTerms(res.Gauss, delta, tau) },
		func() (Derivs[T], error) { return NonanalyticTerms(res.Nonanalytic, delta, tau) },
	} {
		d, err := call()
		if err != nil {
			return Derivs[T]{}, err
		}
		sum = sum.Plus(d)
	}
	return sum.finite()
}

// DoubleExpTerm represents dimensionless N*delta^D*tau^T*exp(-Gd*delta^Ld-Gt*tau^Lt).
// DoubleExpTerms checks finite N,T; D,Ld in 1..64; positive finite Gd,Gt; and Lt>0.
type DoubleExpTerm[T Float] struct {
	N  T
	D  uint32
	T  T
	Ld uint32
	Gd T
	Lt uint32
	Gt T
}

// DoubleExpTerms sums DoubleExpTerm values and plain partials in slice order,
// including delta=0. All inputs and outputs are dimensionless. InvalidInputError
// names the first bad coefficient, then finite delta>=0 or tau>0; NoValueError means nonfinite output.
func DoubleExpTerms[T Float](terms []DoubleExpTerm[T], delta, tau T) (Derivs[T], error) {
	for _, v := range terms {
		if err := firstError(checkFinite("n", v.N), checkRule("d", v.D >= 1 && v.D <= 64, "must be in 1..=64"), checkFinite("t", v.T), checkRule("ld", v.Ld >= 1 && v.Ld <= 64, "must be in 1..=64"), checkPositive("gd", v.Gd), checkRule("lt", v.Lt > 0, "must be greater than 0"), checkPositive("gt", v.Gt)); err != nil {
			return Derivs[T]{}, err
		}
	}
	if err := checkPoint(delta, tau); err != nil {
		return Derivs[T]{}, err
	}
	var sum Derivs[T]
	for _, v := range terms {
		p := powerOne(PowerTerm[T]{v.N, v.D, 0, v.Ld, v.Gd}, delta, tau)
		lt := T(v.Lt)
		g := powf(tau, v.T) * exp(-v.Gt*powf(tau, lt))
		u := v.T/tau - T(v.Gt*lt*powf(tau, lt-1))
		gt := g * u
		gtt := g * T(T(T(u*u)-v.T/(tau*tau))-T(v.Gt*lt*(lt-1)*powf(tau, lt-2)))
		sum = sum.Plus(Derivs[T]{p.A * g, p.AD * g, p.A * gt, p.ADd * g, p.AD * gt, p.A * gtt})
	}
	return sum.finite()
}
