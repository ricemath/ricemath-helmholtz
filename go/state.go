package helmholtz

// State holds properties of alpha = alpha0 + alphar in molar SI units.
// It stores values without validation; NewState reports input and property errors.
type State[T Float] struct {
	P      T // Pressure rho*R*t*z in Pa.
	Z      T // Compressibility 1+delta*alphar_d, dimensionless.
	U      T // Internal energy R*t*tau*alpha_t in J/mol.
	H      T // Enthalpy R*t*(z+tau*alpha_t) in J/mol.
	S      T // Entropy R*(tau*alpha_t-alpha) in J/(mol K).
	A      T // Helmholtz energy R*t*alpha in J/mol.
	G      T // Gibbs energy R*t*(alpha+z) in J/mol.
	Cv     T // Isochoric heat capacity -R*tau^2*alpha_tt in J/(mol K).
	Cp     T // Isobaric heat capacity cv+R*y^2/dpr in J/(mol K).
	W      T // Speed sqrt(R*t/M*(dpr-y^2/ctt)) in m/s.
	DpDrho T // Isothermal pressure derivative R*t*dpr in Pa m^3/mol.
	DpDt   T // Isochoric pressure derivative rho*R*y in Pa/K.
	LnPhi  T // Log fugacity coefficient alphar+x1-ln1p(x1), dimensionless.
}

// ToArray copies the thirteen properties in field order, preserving molar SI units.
// This conversion performs no arithmetic and cannot fail.
func (s State[T]) ToArray() [13]T {
	return [13]T{s.P, s.Z, s.U, s.H, s.S, s.A, s.G, s.Cv, s.Cp, s.W, s.DpDrho, s.DpDt, s.LnPhi}
}

// StateDerived holds response properties calculated from State.
// It stores values without validation; NewStateDerived reports calculation errors.
type StateDerived[T Float] struct {
	KappaT          T // 1/(rho*dp_drho), isothermal compressibility in 1/Pa.
	AlphaP          T // dp_dt/(rho*dp_drho), thermal expansion in 1/K.
	MuJt            T // (t*alpha_p-1)/(rho*cp), Joule-Thomson coefficient in K/Pa.
	KappaS          T // 1/(rho*M*w*w), isentropic compressibility in 1/Pa.
	Gamma           T // cp/cv, dimensionless heat capacity ratio.
	KappaIsentropic T // rho*M*w*w/p, dimensionless isentropic exponent.
}

// ToArray copies the six response properties in field order with their documented units.
// This conversion performs no arithmetic and cannot fail.
func (s StateDerived[T]) ToArray() [6]T {
	return [6]T{s.KappaT, s.AlphaP, s.MuJt, s.KappaS, s.Gamma, s.KappaIsentropic}
}

// NewStateDerived evaluates the response formulas documented on StateDerived at t in K,
// rho in mol/m^3. Errors: those of NewState, or NoValueError for a nonfinite response.
func NewStateDerived[T Float](fluid *Fluid[T], t, rho T) (StateDerived[T], error) {
	s, err := NewState(fluid, t, rho)
	if err != nil {
		return StateDerived[T]{}, err
	}
	m := fluid.MolarMass
	result := StateDerived[T]{
		KappaT:          1 / T(rho*s.DpDrho),
		AlphaP:          s.DpDt / T(rho*s.DpDrho),
		MuJt:            (T(t*T(s.DpDt/T(rho*s.DpDrho))) - 1) / T(rho*s.Cp),
		KappaS:          1 / T(T(T(rho*m)*s.W)*s.W),
		Gamma:           s.Cp / s.Cv,
		KappaIsentropic: T(T(T(rho*m)*s.W)*s.W) / s.P,
	}
	for _, v := range result.ToArray() {
		if !isFinite(v) {
			return StateDerived[T]{}, &NoValueError{Reason: "a derived state property is not finite"}
		}
	}
	return result, nil
}

// NewState evaluates Helmholtz state relations, including p=rho*R*t*(1+delta*alphar_d),
// at t in K and rho in mol/m^3. Outputs use the units documented on State.
// Errors: InvalidInputError for the fluid then t and rho (finite, positive), or reduced
// delta and tau outside the type's range; NoValueError for unavailable derivatives,
// mechanical instability, nonpositive pressure or squared sound speed, or nonfinite outputs.
func NewState[T Float](fluid *Fluid[T], t, rho T) (State[T], error) {
	if err := firstError(fluid.Check(), checkPositive("t", t), checkPositive("rho", rho)); err != nil {
		return State[T]{}, err
	}
	delta, tau := rho/fluid.RhoRed, fluid.TRed/t
	i, err := Alpha0(&fluid.Ideal, delta, tau)
	if err != nil {
		return State[T]{}, err
	}
	r, err := Alphar(&fluid.Residual, delta, tau)
	if err != nil {
		return State[T]{}, err
	}
	rt := T(fluid.R * t)
	x1, x2, x3 := T(delta*r.AD), T(T(delta*delta)*r.ADd), T(T(delta*tau)*r.ADt)
	dpr, z := T(T(1+T(2*x1))+x2), T(1+x1)
	if dpr <= 0 || z <= 0 {
		return State[T]{}, &NoValueError{Reason: "mechanically unstable state or nonpositive pressure"}
	}
	tat, ctt, y := T(tau*T(i.AT+r.AT)), T(T(tau*tau)*T(i.ATt+r.ATt)), T(T(1+x1)-x3)
	w2 := T(T(rt/fluid.MolarMass) * T(dpr-T(T(y*y)/ctt)))
	if w2 <= 0 {
		return State[T]{}, &NoValueError{Reason: "nonpositive squared speed of sound"}
	}
	ar, cv := T(i.A+r.A), T(-fluid.R*ctt)
	result := State[T]{
		P: T(T(rho*rt) * z), Z: z, U: T(rt * tat), H: T(rt * T(z+tat)),
		S: T(fluid.R * T(tat-ar)), A: T(rt * ar), G: T(rt * T(ar+z)), Cv: cv,
		Cp: cv + T(fluid.R*T(T(y*y)/dpr)), W: sqrt(w2),
		DpDrho: T(rt * dpr), DpDt: T(T(rho*fluid.R) * y), LnPhi: T(r.A+x1) - ln1p(x1),
	}
	for _, v := range result.ToArray() {
		if !isFinite(v) {
			return State[T]{}, &NoValueError{Reason: "a state property is not a finite value of the type"}
		}
	}
	return result, nil
}
