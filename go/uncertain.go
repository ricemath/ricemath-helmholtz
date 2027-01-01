package helmholtz

import (
	"fmt"
	"math"
)

// WarningNearLimit is the kind of a warning for a value near a limit or corner.
const WarningNearLimit = "near_limit"

// cornerFraction is the largest step, as a fraction of the standard deviation, of a corner.
const cornerFraction = 0.01

// Measured is a number with its standard deviation, in the unit of the value.
type Measured struct{ Value, StdDev float64 }

// NewMeasured gives a measured number. It returns a *StdDevError when stdDev is negative,
// infinite or NaN. The value is checked by the function that receives it.
func NewMeasured(value, stdDev float64) (Measured, error) {
	m := Measured{Value: value, StdDev: stdDev}
	if err := m.Validate(""); err != nil {
		return Measured{}, err
	}
	return m, nil
}

// Exact gives a measured number with standard deviation 0.
func Exact(value float64) Measured { return Measured{Value: value} }

// Validate checks the standard deviation; name is the input name for the error.
func (m Measured) Validate(name string) error {
	if !(m.StdDev >= 0 && m.StdDev <= math.MaxFloat64) {
		return &StdDevError{Input: name}
	}
	return nil
}

// StdDevError reports a standard deviation that is negative, infinite or NaN.
type StdDevError struct{ Input string }

func (e *StdDevError) Error() string {
	if e.Input == "" {
		return "std_dev is negative, infinite or NaN"
	}
	return "std_dev of input " + e.Input + " is negative, infinite or NaN"
}

// Is reports whether target is the invalid-input category.
func (e *StdDevError) Is(target error) bool { return target == ErrInvalidInput }

// CorrelationError reports an invalid correlation matrix.
type CorrelationError struct{ Reason string }

func (e *CorrelationError) Error() string { return "correlation matrix " + e.Reason }

// Is reports whether target is the invalid-input category.
func (e *CorrelationError) Is(target error) bool { return target == ErrInvalidInput }

// UnavailableError explains why an output has no value.
type UnavailableError struct{ Reason string }

func (e *UnavailableError) Error() string { return "unavailable: " + e.Reason }

// Is reports whether target is the no-value category.
func (e *UnavailableError) Is(target error) bool { return target == ErrNoValue }

// Warning names a kind and the input that caused it.
type Warning struct{ Kind, Input string }

func (w Warning) String() string { return w.Kind + ": " + w.Input }

// Uncertain is a result with its standard deviation. A set Err means the output is not
// available: StdDev (and Value) are NaN then.
type Uncertain struct {
	Value, StdDev float64
	Warning       *Warning
	Err           error
}

// String formats the result and names any warning or error.
func (u Uncertain) String() string {
	if u.Err != nil {
		return "unavailable: " + u.Err.Error()
	}
	s := fmt.Sprintf("%g +/- %g", u.Value, u.StdDev)
	if u.Warning != nil {
		s += " (warning: " + u.Warning.String() + ")"
	}
	return s
}

// Propagated is a result with the full gradient (one entry per input, exact inputs too).
type Propagated struct {
	Output   Uncertain
	Gradient []float64
}

// CheckCorrelation checks a matrix: square, symmetric, diagonal 1, entries in -1..1 and
// positive semidefinite.
func CheckCorrelation(r [][]float64) error {
	n := len(r)
	bad := func(reason string) error { return &CorrelationError{Reason: reason} }
	for i := range r {
		if len(r[i]) != n {
			return bad("is not square")
		}
	}
	for i := 0; i < n; i++ {
		if !(r[i][i] == 1) {
			return bad("has a diagonal other than 1")
		}
		for j := 0; j < i; j++ {
			if math.IsNaN(r[i][j]) || r[i][j] != r[j][i] || math.Abs(r[i][j]) > 1 {
				return bad("is not symmetric or has an entry outside -1 to 1")
			}
		}
	}
	l := make([][]float64, n)
	for i := range l {
		l[i] = make([]float64, n)
	}
	for i := 0; i < n; i++ {
		for j := 0; j <= i; j++ {
			s := r[i][j]
			for k := 0; k < j; k++ {
				s -= l[i][k] * l[j][k]
			}
			pivot := l[j][j]
			switch {
			case i == j:
				if s < -1e-12 {
					return bad("is not positive semidefinite")
				}
				l[i][j] = math.Sqrt(math.Max(s, 0))
			case pivot > 1e-9:
				l[i][j] = s / pivot
			case math.Abs(s) > 1e-9:
				return bad("is not positive semidefinite")
			}
		}
	}
	return nil
}

// Propagate gives the output standard deviation: the square root of the sum over i and j of
// g[i] g[j] u[i] u[j] r[i][j]. A nil corr is the identity.
func Propagate(gradient, stdDev []float64, corr [][]float64) (float64, error) {
	n := len(gradient)
	if len(stdDev) != n {
		return 0, &InvalidInputError{Name: "std_dev", Reason: "length differs from the gradient"}
	}
	for _, u := range stdDev {
		if !(u >= 0 && u <= math.MaxFloat64) {
			return 0, &StdDevError{}
		}
	}
	if corr != nil {
		if len(corr) != n {
			return 0, &CorrelationError{Reason: "size differs from the gradient"}
		}
		if err := CheckCorrelation(corr); err != nil {
			return 0, err
		}
	}
	var v float64
	for i := 0; i < n; i++ {
		for j := 0; j < n; j++ {
			r := pairCorrelation(corr, i, j)
			if stdDev[i] == 0 || r == 0 {
				continue
			}
			v += gradient[i] * stdDev[i] * gradient[j] * stdDev[j] * r
		}
	}
	if !math.IsInf(v, 0) && !math.IsNaN(v) {
		return math.Sqrt(math.Max(v, 0)), nil
	}
	return scaledSqrt(gradient, stdDev, corr)
}

// pairCorrelation returns entry (i, j) of corr, or the identity when corr is nil.
func pairCorrelation(corr [][]float64, i, j int) float64 {
	switch {
	case corr != nil:
		return corr[i][j]
	case i == j:
		return 1
	}
	return 0
}

// scaledSqrt is used when the plain sum overflows. With m the largest |gradient * stdDev|,
// the result is m * sqrt(sum of (g_i s_i / m)(g_j s_j / m) r_ij). A NaN or infinite value
// is an error, never a zero.
func scaledSqrt(gradient, stdDev []float64, corr [][]float64) (float64, error) {
	n := len(gradient)
	unavailable := &UnavailableError{Reason: "the combined standard deviation overflows"}
	m := 0.0
	for i := 0; i < n; i++ {
		if stdDev[i] == 0 {
			continue
		}
		a := math.Abs(gradient[i] * stdDev[i])
		if math.IsInf(a, 0) || math.IsNaN(a) {
			return 0, unavailable
		}
		if a > m {
			m = a
		}
	}
	scaled := 0.0
	for i := 0; i < n; i++ {
		for j := 0; j < n; j++ {
			r := pairCorrelation(corr, i, j)
			if stdDev[i] == 0 || r == 0 {
				continue
			}
			scaled += (gradient[i] * stdDev[i] / m) * (gradient[j] * stdDev[j] / m) * r
		}
	}
	if math.IsInf(m, 0) || math.IsNaN(scaled) || math.IsInf(scaled, 0) {
		return 0, unavailable
	}
	return m * math.Sqrt(math.Max(scaled, 0)), nil
}

// PropagateMeasured combines a value, the full gradient and the measured inputs into a
// Propagated result. names label the inputs in errors; it may be nil.
func PropagateMeasured(value float64, gradient []float64, in []Measured, names []string, corr [][]float64) (Propagated, error) {
	u := make([]float64, len(in))
	for i, m := range in {
		name := ""
		if i < len(names) {
			name = names[i]
		}
		if err := m.Validate(name); err != nil {
			return Propagated{}, err
		}
		u[i] = m.StdDev
	}
	s, err := Propagate(gradient, u, corr)
	if err != nil {
		return Propagated{}, err
	}
	g := append([]float64(nil), gradient...)
	return Propagated{Output: Uncertain{Value: value, StdDev: s}, Gradient: g}, nil
}

// CheckRange checks one measured input against [lo, hi]. A nominal value outside the range
// gives an *InvalidInputError. A nominal value inside whose interval of 2 standard deviations
// leaves the range gives a near_limit warning naming the input.
func CheckRange(name string, m Measured, lo, hi float64) (*Warning, error) {
	if err := m.Validate(name); err != nil {
		return nil, err
	}
	if !(m.Value >= lo && m.Value <= hi) {
		return nil, &InvalidInputError{Name: name, Reason: "outside the valid range"}
	}
	if m.Value-2*m.StdDev < lo || m.Value+2*m.StdDev > hi {
		return &Warning{Kind: WarningNearLimit, Input: name}, nil
	}
	return nil, nil
}

// Seam describes a seam of a formula that lies near a branch-deciding quantity.
type Seam struct {
	// Input names the branch-deciding input.
	Input string
	// Decider and Location: the quantity and the place where the formula changes.
	Decider, Location float64
	// StdDev is the standard deviation of the decider.
	StdDev float64
	// Step is the runtime step of the output across the seam.
	Step float64
	// Sides holds one complete gradient for each side combination that applies.
	Sides [][]float64
}

// Near reports whether the seam lies within two standard deviations of the decider.
func (s Seam) Near() bool { return math.Abs(s.Decider-s.Location) <= 2*s.StdDev }

// ApplySeams applies the seams to a propagated result. stdDev and corr are those of the
// inputs. A seam that is not near changes nothing. A near seam is a corner when its step is
// at most 0.01 times the largest side standard deviation u: the result then warns near_limit,
// takes the standard deviation u plus the step of the selected (largest) side, and the
// gradient is scaled by the same factor. Any other near seam is a jump: the output has NaN
// value and standard deviation and an Err.
func ApplySeams(p Propagated, stdDev []float64, corr [][]float64, seams ...Seam) (Propagated, error) {
	out := Propagated{Output: p.Output, Gradient: append([]float64(nil), p.Gradient...)}
	for _, s := range seams {
		if !s.Near() || len(s.Sides) == 0 {
			continue
		}
		best, sel := -1.0, -1
		for k, g := range s.Sides {
			u, err := Propagate(g, stdDev, corr)
			if err != nil {
				return Propagated{}, err
			}
			if u > best {
				best, sel = u, k
			}
		}
		if !(s.Step >= 0) || s.Step > cornerFraction*best {
			out.Output = Uncertain{
				Value: math.NaN(), StdDev: math.NaN(),
				Err: &UnavailableError{Reason: "jump at " + s.Input},
			}
			return out, nil
		}
		total := best + s.Step
		if out.Output.StdDev > total {
			total = out.Output.StdDev
		}
		out.Output.StdDev = total
		out.Output.Warning = &Warning{Kind: WarningNearLimit, Input: s.Input}
		g := s.Sides[sel]
		scale := 1.0
		if best > 0 {
			scale = total / best
		}
		for i := range out.Gradient {
			if i < len(g) {
				out.Gradient[i] = g[i] * scale
			}
		}
	}
	return out, nil
}

// AllUnavailable returns an error when every output has an Err, else nil.
func AllUnavailable(outs ...Uncertain) error {
	if len(outs) == 0 {
		return &UnavailableError{Reason: "no output"}
	}
	for _, o := range outs {
		if o.Err == nil {
			return nil
		}
	}
	return &UnavailableError{Reason: "every output is unavailable"}
}
