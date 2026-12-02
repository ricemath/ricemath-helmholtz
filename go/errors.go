package helmholtz

import "errors"

// Error categories support errors.Is, including through wrapping.
var (
	ErrInvalidInput  = errors.New("invalid input")
	ErrNoValue       = errors.New("no value")
	ErrNoConvergence = errors.New("no convergence")
)

// InvalidInputError identifies an invalid argument or field.
type InvalidInputError struct{ Name, Reason string }

func (e *InvalidInputError) Error() string { return "invalid input " + e.Name + ": " + e.Reason }

// Is reports whether target is the invalid-input category.
func (e *InvalidInputError) Is(target error) bool { return target == ErrInvalidInput }

// NoValueError explains why valid arguments produced no usable value.
type NoValueError struct{ Reason string }

func (e *NoValueError) Error() string { return "no value: " + e.Reason }

// Is reports whether target is the no-value category.
func (e *NoValueError) Is(target error) bool { return target == ErrNoValue }

// NoConvergenceError identifies an iteration that did not converge.
type NoConvergenceError struct{ Reason string }

func (e *NoConvergenceError) Error() string { return "no convergence: " + e.Reason }

// Is reports whether target is the no-convergence category.
func (e *NoConvergenceError) Is(target error) bool { return target == ErrNoConvergence }
