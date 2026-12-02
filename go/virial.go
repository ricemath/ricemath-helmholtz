package helmholtz

// VirialB returns alphar_delta(0,tau)/rho_red in m^3/mol; invalid fluid/t/tau or nonfinite results return errors.
func VirialB[T Float](f *Fluid[T], t T) (T, error) { return virialValue(f, t, 0) }

// VirialC returns alphar_delta_delta(0,tau)/rho_red^2 in m^6/mol^2; errors as VirialB.
func VirialC[T Float](f *Fluid[T], t T) (T, error) { return virialValue(f, t, 1) }

// VirialBDt returns -(tau/t)*alphar_delta_tau/rho_red in m^3/(mol K); errors as VirialB.
func VirialBDt[T Float](f *Fluid[T], t T) (T, error) { return virialValue(f, t, 2) }

// JouleThomsonZeroDensity returns (t*B'-B)/cp0 in K/Pa; errors as VirialB and Alpha0.
func JouleThomsonZeroDensity[T Float](f *Fluid[T], t T) (T, error) { return virialValue(f, t, 3) }

// BoyleTemperature bisects B(t)=0 in K; invalid fluid/t_lo/t_hi or an absent bracket return errors.
func BoyleTemperature[T Float](f *Fluid[T], lo, hi T) (T, error) {
	return virialRoot(f, lo, hi, func(t T) (T, error) { return VirialB(f, t) }, "B does not change sign on the interval")
}

// JouleThomsonInversionZeroDensity bisects t*B'-B=0 in K; errors as BoyleTemperature.
func JouleThomsonInversionZeroDensity[T Float](f *Fluid[T], lo, hi T) (T, error) {
	return virialRoot(f, lo, hi, func(t T) (T, error) { return virialValue(f, t, 4) }, "zero-density Joule-Thomson numerator does not change sign on interval")
}

func virialFinite[T Float](v T) (T, error) {
	if !isFinite(v) {
		return 0, &NoValueError{Reason: "the result is not a finite value of the type"}
	}
	return v, nil
}

func virialValue[T Float](f *Fluid[T], t T, kind int) (T, error) {
	if e := firstError(f.Check(), checkPositive("t", t)); e != nil {
		return 0, e
	}
	tau := f.TRed / t
	var e error
	r := evaluateNext(&e, func() (Derivs[T], error) { return Alphar(&f.Residual, T(0), tau) })
	if kind <= 2 {
		v := r.AD / f.RhoRed
		if kind == 1 {
			v = r.ADd / T(f.RhoRed*f.RhoRed)
		}
		if kind == 2 {
			v = T(-T(tau/t)*r.ADt) / f.RhoRed
		}
		return finiteResult(v, e)
	}
	b := T(0)
	if kind == 3 {
		b = evaluateNext(&e, func() (T, error) { return virialFinite(r.AD / f.RhoRed) })
	}
	db := evaluateNext(&e, func() (T, error) { return virialFinite(T(-T(tau/t)*r.ADt) / f.RhoRed) })
	if kind == 4 {
		b = evaluateNext(&e, func() (T, error) { return virialFinite(r.AD / f.RhoRed) })
		return finiteResult(T(t*db)-b, e)
	}
	ideal := evaluateNext(&e, func() (Derivs[T], error) { return Alpha0(&f.Ideal, T(1), tau) })
	cp0 := T(f.R * T(1-T(T(tau*tau)*ideal.ATt)))
	return finiteResult((T(t*db)-b)/cp0, e)
}

func finiteResult[T Float](v T, e error) (T, error) {
	if e != nil {
		return 0, e
	}
	return virialFinite(v)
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

// temperatureRoot carries a density payload for flashes. Virial roots stop before evaluating a rounded endpoint; flashes evaluate it and report iteration exhaustion.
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
