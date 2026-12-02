package helmholtz

func sumOfPowers[T Float](terms []AncillaryTerm[T], tc, xc T, name string, temp T, derivative bool) (T, error) {
	for _, v := range terms {
		if err := firstError(checkFinite("n", v.N), checkPositive("t", v.T)); err != nil {
			return 0, err
		}
	}
	if err := firstError(checkPositive("t_crit", tc), checkPositive(name, xc), checkRule("t", isFinite(temp) && temp > 0 && temp <= tc, "must be finite, greater than 0 and at most t_crit")); err != nil {
		return 0, err
	}
	theta, s := (tc-temp)/tc, T(0)
	for _, v := range terms {
		if derivative {
			s += T(T(v.N*v.T) * powf(theta, v.T-1))
		} else {
			s += T(v.N * powf(theta, v.T))
		}
	}
	return s, nil
}
func ancillaryValue[T Float](v T, err error) (T, error) {
	if err != nil {
		return 0, err
	}
	if !isFinite(v) {
		return 0, &NoValueError{Reason: "the ancillary value is not a finite value of the type"}
	}
	return v, nil
}

// AncillaryPressure returns pc*exp(tc/t*sum(n*theta^exponent)) in Pa, theta=(tc-t)/tc.
// Errors: InvalidInputError for terms, tc, pc, t in that order; NoValueError for a nonfinite result.
func AncillaryPressure[T Float](terms []AncillaryTerm[T], tCrit, pCrit, t T) (T, error) {
	s, err := sumOfPowers(terms, tCrit, pCrit, "p_crit", t, false)
	return ancillaryValue(T(pCrit*exp(T(T(tCrit/t)*s)))*T(1+0x1p-40), err)
}

// AncillaryLiquidDensity returns rhoc*(1+sum(n*theta^exponent)) in mol/m^3.
// Errors: InvalidInputError for terms, tc, rhoc, t in order; NoValueError for a nonfinite result.
func AncillaryLiquidDensity[T Float](terms []AncillaryTerm[T], tCrit, rhoCrit, t T) (T, error) {
	s, err := sumOfPowers(terms, tCrit, rhoCrit, "rho_crit", t, false)
	return ancillaryValue(T(rhoCrit*(1+s)), err)
}

// AncillaryVaporDensity returns rhoc*exp(sum(n*theta^exponent)) in mol/m^3.
// Errors: InvalidInputError for terms, tc, rhoc, t in order; NoValueError for a nonfinite result.
func AncillaryVaporDensity[T Float](terms []AncillaryTerm[T], tCrit, rhoCrit, t T) (T, error) {
	s, err := sumOfPowers(terms, tCrit, rhoCrit, "rho_crit", t, false)
	return ancillaryValue(T(rhoCrit*exp(s)), err)
}

// SurfaceTension returns sum(n*theta^exponent) in N/m, theta=(tc-t)/tc.
// Errors: InvalidInputError for terms, tc, t in order; NoValueError for a nonfinite result.
func SurfaceTension[T Float](terms []AncillaryTerm[T], tCrit, t T) (T, error) {
	return ancillaryValue(sumOfPowers(terms, tCrit, T(1), "t_crit", t, false))
}

// SurfaceTensionDt returns -sum(n*exponent*theta^(exponent-1))/tc in N/(m K).
// Errors: InvalidInputError for terms, tc, t in order; NoValueError for a nonfinite slope.
func SurfaceTensionDt[T Float](terms []AncillaryTerm[T], tCrit, t T) (T, error) {
	s, err := sumOfPowers(terms, tCrit, T(1), "t_crit", t, true)
	return ancillaryValue(-s/tCrit, err)
}

// AncillaryPressureDt returns p*(tc/t)*(-s1/tc-s/t) in Pa/K, s1=d(sum)/dtheta.
// Errors: InvalidInputError for terms, tc, pc, t in order; NoValueError for nonfinite pressure or slope.
func AncillaryPressureDt[T Float](terms []AncillaryTerm[T], tCrit, pCrit, t T) (T, error) {
	s, err := sumOfPowers(terms, tCrit, pCrit, "p_crit", t, false)
	if err != nil {
		return 0, err
	}
	p, err := AncillaryPressure(terms, tCrit, pCrit, t)
	if err != nil {
		return 0, err
	}
	s1, err := sumOfPowers(terms, tCrit, pCrit, "p_crit", t, true)
	return ancillaryValue(T(T(p*T(tCrit/t))*T(-s1/tCrit-s/t)), err)
}

// AncillaryLiquidDensityDt returns -rhoc*s1/tc in mol/(m^3 K), s1=d(sum)/dtheta.
// Errors: InvalidInputError for terms, tc, rhoc, t in order; NoValueError for a nonfinite slope.
func AncillaryLiquidDensityDt[T Float](terms []AncillaryTerm[T], tCrit, rhoCrit, t T) (T, error) {
	s, err := sumOfPowers(terms, tCrit, rhoCrit, "rho_crit", t, true)
	return ancillaryValue(T(-rhoCrit*s)/tCrit, err)
}

// AncillaryVaporDensityDt returns -rhoc*exp(s)*s1/tc in mol/(m^3 K), s1=d(sum)/dtheta.
// Errors: InvalidInputError for terms, tc, rhoc, t in order; NoValueError for a nonfinite slope.
func AncillaryVaporDensityDt[T Float](terms []AncillaryTerm[T], tCrit, rhoCrit, t T) (T, error) {
	s, err := sumOfPowers(terms, tCrit, rhoCrit, "rho_crit", t, false)
	if err != nil {
		return 0, err
	}
	s1, err := sumOfPowers(terms, tCrit, rhoCrit, "rho_crit", t, true)
	return ancillaryValue(T(T(-rhoCrit*exp(s))*s1)/tCrit, err)
}
