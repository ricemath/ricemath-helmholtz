package helmholtz

// Derivs holds dimensionless alpha and its plain delta/tau partial derivatives.
// Fields are alpha, alpha_delta, alpha_tau, alpha_delta_delta,
// alpha_delta_tau, alpha_tau_tau; arithmetic propagates NaN and overflow.
type Derivs[T Float] struct{ A, AD, AT, ADd, ADt, ATt T }

// DerivsZero returns six dimensionless zero derivatives without validation.
func DerivsZero[T Float]() Derivs[T] { return Derivs[T]{} }

// Plus adds corresponding dimensionless derivatives; no errors are checked.
func (d Derivs[T]) Plus(v Derivs[T]) Derivs[T] {
	return Derivs[T]{d.A + v.A, d.AD + v.AD, d.AT + v.AT, d.ADd + v.ADd, d.ADt + v.ADt, d.ATt + v.ATt}
}

// ToArray returns dimensionless fields in A, AD, AT, ADd, ADt, ATt order without checks.
func (d Derivs[T]) ToArray() [6]T { return [6]T{d.A, d.AD, d.AT, d.ADd, d.ADt, d.ATt} }

func (d Derivs[T]) finite() (Derivs[T], error) {
	for _, v := range d.ToArray() {
		if !isFinite(v) {
			return Derivs[T]{}, &NoValueError{Reason: "a derivative is not a finite value of the type"}
		}
	}
	return d, nil
}

// IdealPower represents dimensionless N*tau^T; N and T must be finite.
type IdealPower[T Float] struct{ N, T T }

// PlanckEinstein represents dimensionless V*ln(1-exp(-Theta*tau)).
// V must be finite and Theta finite and positive; Ideal.Check reports invalid inputs.
type PlanckEinstein[T Float] struct{ V, Theta T }

// Ideal represents ln(delta)+A1+A2*tau+C*ln(tau) plus Power and Planck.
// All coefficients are dimensionless; Check reports invalid inputs.
type Ideal[T Float] struct {
	A1, A2, C T
	Power     []IdealPower[T]
	Planck    []PlanckEinstein[T]
}

// Check validates finite ideal coefficients, then positive Theta, in field order.
// It returns InvalidInputError naming the first invalid dimensionless field.
func (i Ideal[T]) Check() error {
	if err := firstError(checkFinite("a1", i.A1), checkFinite("a2", i.A2), checkFinite("c", i.C)); err != nil {
		return err
	}
	for _, v := range i.Power {
		if err := firstError(checkFinite("n", v.N), checkFinite("t", v.T)); err != nil {
			return err
		}
	}
	for _, v := range i.Planck {
		if err := firstError(checkFinite("v", v.V), checkPositive("theta", v.Theta)); err != nil {
			return err
		}
	}
	return nil
}

// PowerTerm represents N*delta^D*tau^T, multiplied by exp(-Gamma*delta^L)
// when L>0. Coefficients are dimensionless; Residual.Check checks their domains.
type PowerTerm[T Float] struct {
	N     T
	D     uint32
	T     T
	L     uint32
	Gamma T
}

// GaussTerm represents N*delta^D*tau^T*exp(-Eta*(delta-Epsilon)^2-Beta*(tau-Gamma)^2).
// Coefficients are dimensionless; Residual.Check checks their domains.
type GaussTerm[T Float] struct {
	N                            T
	D                            uint32
	T, Eta, Beta, Gamma, Epsilon T
}

// NonAnalyticTerm represents N*Delta^B*delta*psi, where
// theta=1-tau+BigA*((delta-1)^2)^(1/(2*Beta)), Delta=theta^2+BigB*((delta-1)^2)^A,
// psi=exp(-BigC*(delta-1)^2-BigD*(tau-1)^2). All coefficients are dimensionless;
// Residual.Check checks their domains, but evaluation at Delta=0 can still fail.
type NonAnalyticTerm[T Float] struct{ N, A, B, Beta, BigA, BigB, BigC, BigD T }

// Residual represents the dimensionless sum (Power+Gauss)+Nonanalytic.
// Check reports invalid coefficient fields in that order.
type Residual[T Float] struct {
	Power       []PowerTerm[T]
	Gauss       []GaussTerm[T]
	Nonanalytic []NonAnalyticTerm[T]
}

func checkPowerTerms[T Float](terms []PowerTerm[T]) error {
	for _, v := range terms {
		if err := firstError(checkFinite("n", v.N), checkRule("d", v.D >= 1 && v.D <= 64, "must be in 1..=64"), checkFinite("t", v.T), checkRule("l", v.L <= 64, "must be at most 64")); err != nil {
			return err
		}
		if v.L > 0 {
			if err := checkPositive("gamma", v.Gamma); err != nil {
				return err
			}
		}
	}
	return nil
}

func checkGaussTerms[T Float](terms []GaussTerm[T]) error {
	for _, v := range terms {
		if err := firstError(checkFinite("n", v.N), checkRule("d", v.D >= 1 && v.D <= 64, "must be in 1..=64"), checkFinite("t", v.T), checkNonNegative("eta", v.Eta), checkNonNegative("beta", v.Beta), checkFinite("gamma", v.Gamma), checkFinite("epsilon", v.Epsilon)); err != nil {
			return err
		}
	}
	return nil
}

func checkNonanalyticTerms[T Float](terms []NonAnalyticTerm[T]) error {
	for _, v := range terms {
		if err := firstError(checkFinite("n", v.N), checkRule("a", isFinite(v.A) && v.A >= 1, "must be finite and at least 1"), checkPositive("b", v.B), checkRule("beta", v.Beta > 0 && v.Beta <= fromF64[T](0.5), "must be greater than 0 and at most 1/2"), checkPositive("big_a", v.BigA), checkPositive("big_b", v.BigB), checkPositive("big_c", v.BigC), checkPositive("big_d", v.BigD)); err != nil {
			return err
		}
	}
	return nil
}

// Check validates the dimensionless residual terms in slice and field order.
// InvalidInputError names the first invalid field; L=0 leaves Gamma unchecked.
func (r Residual[T]) Check() error {
	return firstError(checkPowerTerms(r.Power), checkGaussTerms(r.Gauss), checkNonanalyticTerms(r.Nonanalytic))
}

// Fluid holds reducing constants (tau=TRed/temperature, delta=density/RhoRed)
// and caller-supplied Ideal and Residual data. Temperatures are K, densities
// mol/m^3, R is J/(mol K), MolarMass kg/mol, and PCrit Pa. Check reports invalid inputs.
type Fluid[T Float] struct {
	TRed, RhoRed, R, MolarMass, TCrit, PCrit, RhoCrit, RhoMax T
	Ideal                                                     Ideal[T]
	Residual                                                  Residual[T]
}

// Check requires positive finite constants and RhoMax>RhoCrit, then checks
// Ideal and Residual. InvalidInputError names the first invalid field in SI units.
func (f Fluid[T]) Check() error {
	if err := firstError(checkPositive("t_red", f.TRed), checkPositive("rho_red", f.RhoRed), checkPositive("r", f.R), checkPositive("molar_mass", f.MolarMass), checkPositive("t_crit", f.TCrit), checkPositive("p_crit", f.PCrit), checkPositive("rho_crit", f.RhoCrit), checkPositive("rho_max", f.RhoMax), checkRule("rho_max", f.RhoMax > f.RhoCrit, "must be greater than rho_crit")); err != nil {
		return err
	}
	return firstError(f.Ideal.Check(), f.Residual.Check())
}

// AncillaryTerm represents dimensionless N*theta^T with theta=1-temperature/TCrit.
// N must be finite and T finite and positive; consumers validate these inputs.
type AncillaryTerm[T Float] struct{ N, T T }

// Phase selects a density root; it has no unit and String never returns an error.
type Phase int

const (
	// PhaseLiquid selects the mechanically stable root of largest density.
	PhaseLiquid Phase = iota
	// PhaseVapor selects the mechanically stable root of smallest density.
	PhaseVapor
	// PhaseStable selects least Gibbs energy, choosing vapor on a tie.
	PhaseStable
)

// String returns liquid, vapor, stable, or unknown for an invalid phase.
func (p Phase) String() string {
	switch p {
	case PhaseLiquid:
		return "liquid"
	case PhaseVapor:
		return "vapor"
	case PhaseStable:
		return "stable"
	default:
		return "unknown"
	}
}
