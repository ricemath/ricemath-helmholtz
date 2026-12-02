package helmholtz

// FlashPhase labels a stable phase: supercritical if t>Tcrit and p>Pcrit, otherwise liquid if rho>rhocrit, else vapor. Dimensionless; no errors.
type FlashPhase int

const (
	// FlashPhaseLiquid labels rho>rhocrit outside the supercritical region.
	FlashPhaseLiquid FlashPhase = iota
	// FlashPhaseVapor labels rho<=rhocrit outside the supercritical region.
	FlashPhaseVapor
	// FlashPhaseSupercritical labels t>Tcrit and p>Pcrit.
	FlashPhaseSupercritical
)

// String returns the dimensionless phase label without validation or errors.
func (p FlashPhase) String() string {
	switch p {
	case FlashPhaseLiquid:
		return "Liquid"
	case FlashPhaseVapor:
		return "Vapor"
	case FlashPhaseSupercritical:
		return "Supercritical"
	default:
		return "Unknown"
	}
}

// PtFlash holds the stable density (mol/m^3), phase and state in molar SI units. Formula: rho=density_pt(p,t); State=state(t,rho). Storage has no errors.
type PtFlash[T Float] struct {
	Phase FlashPhase
	Rho   T
	State State[T]
}

// PxFlash holds temperature (K), bulk density (mol/m^3), and optional vapor mole fraction. Formula: 1/rho=(1-q)/rhoL+q/rhoV on coexistence. Nil Quality means single phase; storage has no errors.
type PxFlash[T Float] struct {
	T, Rho  T
	Quality *T
}

// QualityFlash holds coexistence properties: T (K), P (Pa), densities (mol/m^3), U/H (J/mol), S (J/(mol K)). Formula: y=yL+q*(yV-yL), 1/rho=(1-q)/rhoL+q/rhoV. Storage has no errors.
type (
	QualityFlash[T Float] struct{ T, P, RhoL, RhoV, Rho, U, H, S T }
	// DensityFlashKind is a dimensionless variant tag; storage has no errors.
	DensityFlashKind int
)

const (
	// DensityFlashSingle identifies a homogeneous state.
	DensityFlashSingle DensityFlashKind = iota
	// DensityFlashTwoPhase identifies a split with 0<quality<1.
	DensityFlashTwoPhase
)

// DensityFlash holds a homogeneous State or Quality and Flash, selected by Kind. Fields use molar SI units; the split follows the volume lever rule. Storage has no errors.
type DensityFlash[T Float] struct {
	Kind    DensityFlashKind
	State   State[T]
	Quality T
	Flash   QualityFlash[T]
}

// NewDensityFlashSingle stores state(t,rho) in molar SI units; no validation or errors.
func NewDensityFlashSingle[T Float](s State[T]) DensityFlash[T] {
	return DensityFlash[T]{Kind: DensityFlashSingle, State: s}
}

// NewDensityFlashTwoPhase stores quality (mole fraction) and lever-rule properties in molar SI units; no validation or errors.
func NewDensityFlashTwoPhase[T Float](quality T, f QualityFlash[T]) DensityFlash[T] {
	return DensityFlash[T]{Kind: DensityFlashTwoPhase, Quality: quality, Flash: f}
}

// FlashPt evaluates rho=density_pt(p,t,Stable), then state(t,rho); p in Pa, t in K. Errors: InvalidInputError for fluid, p, t in order; density and state errors propagate.
func FlashPt[T Float](fluid *Fluid[T], p, t T) (PtFlash[T], error) {
	var e error
	rho := evaluateNext(&e, func() (T, error) { return DensityPt(fluid, p, t, PhaseStable) })
	s := evaluateNext(&e, func() (State[T], error) { return NewState(fluid, t, rho) })
	phase := FlashPhaseVapor
	if t > fluid.TCrit && p > fluid.PCrit {
		phase = FlashPhaseSupercritical
	} else if rho > fluid.RhoCrit {
		phase = FlashPhaseLiquid
	}
	return PtFlash[T]{phase, rho, s}, e
}

func flashProperty[T Float](f *Fluid[T], t, rho T, entropy bool) (T, error) {
	s, e := NewState(f, t, rho)
	if entropy {
		return s.S, e
	}
	return s.H, e
}

func flashCoexistence[T Float](f *Fluid[T], p, lo, hi T) *SaturationP[T] {
	if p >= f.PCrit || lo >= f.TCrit {
		return nil
	}
	top := hi
	if top > f.TCrit {
		top = f.TCrit
	}
	for i := 0; i < 64; i++ {
		t := lo + T(T(top-lo)*T(float64(i)/64))
		l, e := DensityPt(f, p, t, PhaseLiquid)
		if e != nil {
			continue
		}
		v, e := DensityPt(f, p, t, PhaseVapor)
		if e != nil {
			continue
		}
		if l-v <= T(T(1024*epsilon[T]())*l) {
			continue
		}
		s, e := NewSaturationP(f, p, t, l, v)
		if e == nil && s.T >= lo && s.T <= hi && s.RhoL <= f.RhoMax && s.RhoL-s.RhoV > T(T(1024*epsilon[T]())*s.RhoL) {
			return &s
		}
	}
	return nil
}

func flashMixture[T Float](f *Fluid[T], s *SaturationP[T], target T, entropy bool) (*PxFlash[T], error) {
	var e error
	l := evaluateNext(&e, func() (T, error) { return flashProperty(f, s.T, s.RhoL, entropy) })
	v := evaluateNext(&e, func() (T, error) { return flashProperty(f, s.T, s.RhoV, entropy) })
	span := v - l
	tol := T(T(1024*epsilon[T]()) * T(abs(l)+abs(v)))
	if e != nil || span <= 0 || target < l-tol || target > v+tol {
		return nil, e
	}
	q := T(0)
	if target >= v {
		q = 1
	} else if target > l {
		q = (target - l) / span
	}
	return &PxFlash[T]{s.T, 1 / T(T(1-q)/s.RhoL+q/s.RhoV), &q}, nil
}

// FlashPh solves h(t,rho(p,t))=h or the coexistence lever rule, p in Pa, h in J/mol, bracket in K. Errors: InvalidInputError for fluid,p,h,t_lo,t_hi; NoValueError for no bracket; NoConvergenceError after 200 steps; helper errors propagate.
func FlashPh[T Float](fluid *Fluid[T], p, h, tLo, tHi T) (PxFlash[T], error) {
	return flashPx(fluid, p, h, tLo, tHi, false)
}

// FlashPs solves s(t,rho(p,t))=s or the coexistence lever rule, p in Pa, s in J/(mol K), bracket in K. Errors: InvalidInputError for fluid,p,s,t_lo,t_hi; NoValueError for no bracket; NoConvergenceError after 200 steps; helper errors propagate.
func FlashPs[T Float](fluid *Fluid[T], p, s, tLo, tHi T) (PxFlash[T], error) {
	return flashPx(fluid, p, s, tLo, tHi, true)
}

func flashPx[T Float](f *Fluid[T], p, target, lo, hi T, entropy bool) (PxFlash[T], error) {
	name := "h"
	if entropy {
		name = "s"
	}
	if e := firstError(f.Check(), checkPositive("p", p), checkFinite(name, target), checkPositive("t_lo", lo), checkFinite("t_hi", hi), checkRule("t_hi", hi > lo, "must be above t_lo")); e != nil {
		return PxFlash[T]{}, e
	}
	if s := flashCoexistence(f, p, lo, hi); s != nil {
		r, e := flashMixture(f, s, target, entropy)
		if e != nil {
			return PxFlash[T]{}, e
		}
		if r != nil {
			return *r, nil
		}
	}
	evaluate := func(t T) (T, T, error) {
		rho, e := DensityPt(f, p, t, PhaseStable)
		if e != nil {
			return 0, 0, e
		}
		v, e := flashProperty(f, t, rho, entropy)
		return v - target, rho, e
	}
	t, rho, e := temperatureRoot(lo, hi, evaluate, "no temperature sign change", true)
	return PxFlash[T]{T: t, Rho: rho}, e
}

func checkQuality[T Float](q T) error {
	return checkRule("quality", isFinite(q) && q >= 0 && q <= 1, "must be finite and between 0 and 1 inclusive")
}

func qualityState[T Float](f *Fluid[T], t, p, q, rl, rv T) (QualityFlash[T], error) {
	var e error
	l := evaluateNext(&e, func() (State[T], error) { return NewState(f, t, rl) })
	v := evaluateNext(&e, func() (State[T], error) { return NewState(f, t, rv) })
	return QualityFlash[T]{t, p, rl, rv, 1 / T(T(1-q)/rl+q/rv), l.U + T(q*T(v.U-l.U)), l.H + T(q*T(v.H-l.H)), l.S + T(q*T(v.S-l.S))}, e
}

// FlashTq applies the volume and energy lever rules at saturation, t in K, quality in [0,1], starts in mol/m^3. Errors: InvalidInputError for fluid,t,quality in order, then saturation and state errors.
func FlashTq[T Float](fluid *Fluid[T], t, quality, rhoL0, vaporStart T) (QualityFlash[T], error) {
	return flashQuality(fluid, t, quality, "t", func() (QualityFlash[T], error) {
		s, e := SaturationT(fluid, t, rhoL0, vaporStart)
		if e != nil {
			return QualityFlash[T]{}, e
		}
		return qualityState(fluid, t, s.P, quality, s.RhoL, s.RhoV)
	})
}

// FlashPq applies 1/rho=(1-q)/rhoL+q/rhoV and energy lever rules; p in Pa, t0 in K, starts in mol/m^3. Errors: invalid fluid/p/quality, then saturation/state errors.
func FlashPq[T Float](fluid *Fluid[T], p, quality, t0, rhoL0, vaporStart T) (QualityFlash[T], error) {
	return flashQuality(fluid, p, quality, "p", func() (QualityFlash[T], error) {
		s, e := NewSaturationP(fluid, p, t0, rhoL0, vaporStart)
		if e != nil {
			return QualityFlash[T]{}, e
		}
		return qualityState(fluid, s.T, p, quality, s.RhoL, s.RhoV)
	})
}

func flashQuality[T Float](f *Fluid[T], x, q T, name string, fn func() (QualityFlash[T], error)) (QualityFlash[T], error) {
	e := firstError(f.Check(), checkPositive(name, x), checkQuality(q))
	r := evaluateNext(&e, fn)
	return r, e
}

// FlashTrho splits the open coexistence dome with q=(1/rho-1/rhoL)/(1/rhoV-1/rhoL). Inputs: t in K, rho and starts in mol/m^3. Endpoints and t>=TCrit give single states. Errors: InvalidInputError for fluid,t,rho,rho_l0,rho_v0 in order, including start ordering; saturation, state, and quality flash errors propagate.
func FlashTrho[T Float](fluid *Fluid[T], t, rho, rhoL0, vaporStart T) (DensityFlash[T], error) {
	if e := firstError(fluid.Check(), checkPositive("t", t), checkPositive("rho", rho), checkPositive("rho_l0", rhoL0), checkPositive("rho_v0", vaporStart), checkRule("rho_v0", vaporStart < rhoL0, "must be less than rho_l0")); e != nil {
		return DensityFlash[T]{}, e
	}
	if t < fluid.TCrit {
		sat, e := SaturationT(fluid, t, rhoL0, vaporStart)
		if e != nil {
			return DensityFlash[T]{}, e
		}
		if rho < sat.RhoL && rho > sat.RhoV {
			q := (T(1/rho) - T(1/sat.RhoL)) / (T(1/sat.RhoV) - T(1/sat.RhoL))
			f, e := FlashTq(fluid, t, q, sat.RhoL, sat.RhoV)
			return NewDensityFlashTwoPhase(q, f), e
		}
	}
	s, e := NewState(fluid, t, rho)
	return NewDensityFlashSingle(s), e
}

// evaluateNext records the first error and skips later calls in the same calculation.
func evaluateNext[V any](err *error, fn func() (V, error)) (v V) {
	if *err == nil {
		v, *err = fn()
	}
	return v
}
