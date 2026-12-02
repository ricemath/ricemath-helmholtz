package helmholtz

func virialFinite[T Float](v T) (T, error) {
	if !isFinite(v) {
		return 0, &NoValueError{Reason: "the result is not a finite value of the type"}
	}
	return v, nil
}

func virialCoefficients[T Float](fluid *Fluid[T], t T) (T, T, error) {
	if e := firstError(fluid.Check(), checkPositive("t", t)); e != nil {
		return 0, 0, e
	}
	r, e := Alphar(&fluid.Residual, T(0), fluid.TRed/t)
	return r.AD / fluid.RhoRed, r.ADd / T(fluid.RhoRed*fluid.RhoRed), e
}

// VirialB returns B=alphar_delta(0,tau)/rho_red in m^3/mol at t in K.
// Errors: InvalidInputError for fluid then t or tau; NoValueError for nonfinite results.
func VirialB[T Float](fluid *Fluid[T], t T) (T, error) {
	b, _, e := virialCoefficients(fluid, t)
	if e != nil {
		return 0, e
	}
	return virialFinite(b)
}

// VirialC returns C=alphar_delta_delta(0,tau)/rho_red^2 in m^6/mol^2 at t in K.
// Errors: InvalidInputError for fluid then t or tau; NoValueError for nonfinite results.
func VirialC[T Float](fluid *Fluid[T], t T) (T, error) {
	_, c, e := virialCoefficients(fluid, t)
	if e != nil {
		return 0, e
	}
	return virialFinite(c)
}

// BoyleTemperature bisects B(t)=0 in K on [tLo,tHi].
// Errors: InvalidInputError for fluid, t_lo, t_hi; NoValueError for no sign change or nonfinite B.
func BoyleTemperature[T Float](fluid *Fluid[T], tLo, tHi T) (T, error) {
	return virialRoot(fluid, tLo, tHi, func(t T) (T, error) { return VirialB(fluid, t) }, "B does not change sign on the interval")
}

// VirialBDt returns B\x27(t)=-(tau/t)*alphar_delta_tau/rho_red in m^3/(mol K).
// Errors: InvalidInputError for fluid then t or tau; NoValueError for nonfinite results.
func VirialBDt[T Float](fluid *Fluid[T], t T) (T, error) {
	if e := firstError(fluid.Check(), checkPositive("t", t)); e != nil {
		return 0, e
	}
	tau := fluid.TRed / t
	r, e := Alphar(&fluid.Residual, T(0), tau)
	if e != nil {
		return 0, e
	}
	return virialFinite(T(-T(tau/t)*r.ADt) / fluid.RhoRed)
}

// JouleThomsonZeroDensity returns (t*B\x27-B)/cp0 in K/Pa, cp0=R*(1-tau^2*alpha0_tt).
// Errors: InvalidInputError for fluid then t or tau; NoValueError for nonfinite results.
func JouleThomsonZeroDensity[T Float](fluid *Fluid[T], t T) (T, error) {
	if e := firstError(fluid.Check(), checkPositive("t", t)); e != nil {
		return 0, e
	}
	tau := fluid.TRed / t
	b, e := VirialB(fluid, t)
	if e != nil {
		return 0, e
	}
	db, e := VirialBDt(fluid, t)
	if e != nil {
		return 0, e
	}
	ideal, e := Alpha0(&fluid.Ideal, T(1), tau)
	if e != nil {
		return 0, e
	}
	cp0 := T(fluid.R * T(1-T(T(tau*tau)*ideal.ATt)))
	return virialFinite((T(t*db) - b) / cp0)
}

// JouleThomsonInversionZeroDensity bisects t*B\x27(t)-B(t)=0 and returns K.
// Errors: InvalidInputError for fluid, t_lo, t_hi; NoValueError for no sign change or nonfinite evaluations.
func JouleThomsonInversionZeroDensity[T Float](fluid *Fluid[T], tLo, tHi T) (T, error) {
	return virialRoot(fluid, tLo, tHi, func(t T) (T, error) {
		db, e := VirialBDt(fluid, t)
		if e != nil {
			return 0, e
		}
		b, e := VirialB(fluid, t)
		if e != nil {
			return 0, e
		}
		return virialFinite(T(t*db) - b)
	}, "zero-density Joule-Thomson numerator does not change sign on interval")
}

func virialRoot[T Float](fluid *Fluid[T], lo, hi T, fn func(T) (T, error), reason string) (T, error) {
	if e := firstError(fluid.Check(), checkPositive("t_lo", lo), checkRule("t_hi", isFinite(hi) && hi > lo, "must be finite and greater than t_lo")); e != nil {
		return 0, e
	}
	t, _, e := temperatureRoot(lo, hi, func(t T) (T, T, error) {
		v, e := fn(t)
		return v, 0, e
	}, reason, false)
	return t, e
}

// temperatureRoot carries a density payload for flashes. Virial roots stop before
// evaluating a rounded endpoint; flashes evaluate it and report iteration exhaustion.
func temperatureRoot[T Float](lo, hi T, fn func(T) (T, T, error), reason string, flash bool) (T, T, error) {
	a, rl, e := fn(lo)
	if e != nil {
		return 0, 0, e
	}
	b, rh, e := fn(hi)
	if e != nil {
		return 0, 0, e
	}
	if a == 0 {
		return lo, rl, nil
	}
	if b == 0 {
		return hi, rh, nil
	}
	if (a > 0) == (b > 0) {
		return 0, 0, &NoValueError{Reason: reason}
	}
	mid := lo
	for range 200 {
		mid = lo + T(T(0.5)*T(hi-lo))
		stalled := mid <= lo || mid >= hi
		if stalled && !flash {
			return mid, 0, nil
		}
		b, rh, e = fn(mid)
		if e != nil {
			return 0, 0, e
		}
		if b == 0 || stalled {
			return mid, rh, nil
		}
		if (b > 0) == (a > 0) {
			lo, a = mid, b
		} else {
			hi = mid
		}
	}
	if flash {
		return 0, 0, &NoConvergenceError{Reason: "flash temperature iteration exhausted"}
	}
	return mid, 0, nil
}
