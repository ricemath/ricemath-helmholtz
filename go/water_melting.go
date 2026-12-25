package helmholtz

// IceForm is the solid phase of ordinary water on a melting curve (IAPWS R14-08(2011)).
// The values match the C library: 0 Ih, 1 III, 2 V, 3 VI, 4 VII.
type IceForm int32

// The ice forms.
const (
	IceIh IceForm = iota
	IceIII
	IceV
	IceVI
	IceVII
)

// MeltingRange is the valid temperature range of the melting curve of ice, as Lo and Hi in K,
// ends included (Section 3 of IAPWS R14-08(2011)). Use it to check a temperature before a
// melting pressure. The Hi of ice VII is the highest temperature with measurements.
// Errors: InvalidInputError for an ice value that is not one of the five forms.
// This package has no melting pressure function; only the range is offered.
func MeltingRange[T Float](ice IceForm) (MeltingLimits[T], error) {
	ends := [5][2]float64{{251.165, 273.16}, {251.165, 256.164}, {256.164, 273.31}, {273.31, 355}, {355, 715}}
	if ice < IceIh || ice > IceVII {
		return MeltingLimits[T]{}, &InvalidInputError{Name: "ice", Reason: "must be one of the five ice forms"}
	}
	e := ends[ice]
	return MeltingLimits[T]{Lo: fromF64[T](e[0]), Hi: fromF64[T](e[1])}, nil
}

// MeltingLimits holds the lowest (Lo) and highest (Hi) temperature in K of a melting curve.
type MeltingLimits[T Float] struct{ Lo, Hi T }
