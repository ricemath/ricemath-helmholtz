// Abs is exact; sqrt is correctly rounded including float32. Other wrappers use Go algorithms rather than Rust libm, computing float32 in float64 before rounding (including FMA double rounding); fixture bounds cover differences.

package helmholtz

import "math"

func is32[T Float]() bool { return T(1)+T(0x1p-24) == T(1) }
func epsilon[T Float]() T {
	if is32[T]() {
		return 0x1p-23
	}
	return 0x1p-52
}
func fromF64[T Float](v float64) T { return T(v) }
func fromU32[T Float](v uint32) T  { return T(v) }
func toF64[T Float](v T) float64   { return float64(v) }
func isFinite[T Float](v T) bool   { return !math.IsNaN(float64(v)) && !math.IsInf(float64(v), 0) }
func abs[T Float](v T) T           { return T(math.Abs(float64(v))) }
func sqrt[T Float](v T) T          { return T(math.Sqrt(float64(v))) }
func exp[T Float](v T) T           { return T(math.Exp(float64(v))) }

//nolint:revive // Match the requested Rust trait helper name.
func exp_m1[T Float](v T) T { return T(math.Expm1(float64(v))) }
func ln[T Float](v T) T     { return T(math.Log(float64(v))) }

//nolint:revive // Match the requested Rust trait helper name.
func ln_1p[T Float](v T) T   { return T(math.Log1p(float64(v))) }
func powf[T Float](v, y T) T { return T(math.Pow(float64(v), float64(y))) }

//nolint:revive // Match the requested Rust trait helper name.
func mul_add[T Float](v, a, b T) T  { return T(math.FMA(float64(v), float64(a), float64(b))) }
func powi[T Float](v T, k uint32) T { return T(math.Pow(float64(v), float64(k))) }
func checkRule(name string, ok bool, reason string) error {
	if !ok {
		return &InvalidInputError{Name: name, Reason: reason}
	}
	return nil
}

func checkPositive[T Float](name string, v T) error {
	return checkRule(name, isFinite(v) && v > 0, "must be finite and greater than 0")
}

func checkFinite[T Float](n string, v T) error { return checkRule(n, isFinite(v), "must be finite") }

func checkNonNegative[T Float](name string, v T) error {
	return checkRule(name, isFinite(v) && v >= 0, "must be finite and at least 0")
}

func firstError(checks ...error) error {
	for _, err := range checks {
		if err != nil {
			return err
		}
	}
	return nil
}
