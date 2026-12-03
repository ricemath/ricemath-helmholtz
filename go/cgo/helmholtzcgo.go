//go:build cgo

package helmholtzcgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_helmholtz_capi.a -ldl -lpthread -lm
#include "ricemath_helmholtz.h"
// All buffers are private to this synchronous call. No pointer is retained.
#define JOIN_(a,b) a##b
#define JOIN(a,b) JOIN_(a,b)
#define TYPE(n) JOIN(rm_helmholtz_##n, SUFFIX)
#define FN(n) JOIN(rm_helmholtz_##n, SUFFIX)
#define TAKE() (*data++)
#define COPY_STATE(state_value, o) do { \
 (o)[0]=(state_value).p; (o)[1]=(state_value).z; (o)[2]=(state_value).u; (o)[3]=(state_value).h;(o)[4]=(state_value).s; (o)[5]=(state_value).a; (o)[6]=(state_value).g; (o)[7]=(state_value).cv;(o)[8]=(state_value).cp; (o)[9]=(state_value).w; (o)[10]=(state_value).dp_drho;(o)[11]=(state_value).dp_dt; (o)[12]=(state_value).ln_phi; } while (0)
// One marshaling implementation serves both header precisions.
#define BRIDGE(NAME, REAL) \
static int32_t NAME(int op, const double *data, const double *args, \
 double *out, rm_helmholtz_error_detail *detail) { \
 TYPE(ideal_power) ip[64]; TYPE(planck_einstein) pe[64];TYPE(power_term) power[64]; TYPE(gauss_term) gauss[64];TYPE(nonanalytic_term) nonanalytic[64]; TYPE(ancillary_term) ancillary[64];TYPE(ideal) ideal = {0}; TYPE(residual) residual = {0}; TYPE(fluid) fluid = {0};TYPE(derivs) deriv = {0}; TYPE(state_values) state = {0};TYPE(saturation_values) sat = {0}; TYPE(saturation_p_values) satp = {0};TYPE(flash_values) flash = {0}; REAL value = 0; \
 int32_t status; size_t count = 0; \
 if (op >= 5 && op <= 12) { \
  fluid.t_red=TAKE(); fluid.rho_red=TAKE(); fluid.r=TAKE(); fluid.molar_mass=TAKE();fluid.t_crit=TAKE(); fluid.p_crit=TAKE(); fluid.rho_crit=TAKE(); fluid.rho_max=TAKE(); \
 } \
 if (op == 0 || (op >= 5 && op <= 12)) { \
  ideal.a1=TAKE(); ideal.a2=TAKE(); ideal.c=TAKE(); \
  ideal.power_len=(size_t)TAKE(); ideal.planck_len=(size_t)TAKE(); \
  for (size_t i=0; i<ideal.power_len && i<64; ++i) { ip[i].n=TAKE(); ip[i].t=TAKE(); }for (size_t i=0; i<ideal.planck_len && i<64; ++i) { pe[i].v=TAKE(); pe[i].theta=TAKE(); } \
  ideal.power=ip; ideal.planck=pe; fluid.ideal=ideal; \
 } \
 if (op >= 1 && op <= 12) { \
  residual.power_len=(size_t)TAKE(); residual.gauss_len=(size_t)TAKE(); residual.nonanalytic_len=(size_t)TAKE(); \
  for (size_t i=0; i<residual.power_len && i<64; ++i) { \
   power[i].n=TAKE(); power[i].d=(uint32_t)TAKE(); power[i].t=TAKE(); power[i].l=(uint32_t)TAKE(); power[i].gamma=TAKE(); \
  } \
  for (size_t i=0; i<residual.gauss_len && i<64; ++i) { \
   gauss[i].n=TAKE(); gauss[i].d=(uint32_t)TAKE(); gauss[i].t=TAKE(); gauss[i].eta=TAKE(); gauss[i].beta=TAKE(); gauss[i].gamma=TAKE(); gauss[i].epsilon=TAKE(); \
  } \
  for (size_t i=0; i<residual.nonanalytic_len && i<64; ++i) { \
   nonanalytic[i].n=TAKE(); nonanalytic[i].a=TAKE(); nonanalytic[i].b=TAKE(); nonanalytic[i].beta=TAKE();nonanalytic[i].big_a=TAKE(); nonanalytic[i].big_b=TAKE(); nonanalytic[i].big_c=TAKE(); nonanalytic[i].big_d=TAKE(); \
  } \
  residual.power=power; residual.gauss=gauss; residual.nonanalytic=nonanalytic; fluid.residual=residual; \
 } \
 if (op >= 13) { \
  count=(size_t)TAKE(); \
  for (size_t i=0; i<count && i<64; ++i) { ancillary[i].n=TAKE(); ancillary[i].t=TAKE(); } \
 } \
 switch (op) { \
 case 0: status=FN(alpha0)(&ideal,args[0],args[1],&deriv,detail); break; \
 case 1: status=FN(alphar)(&residual,args[0],args[1],&deriv,detail); break; \
 case 2: status=FN(power_terms)(power,residual.power_len,args[0],args[1],&deriv,detail); break; \
 case 3: status=FN(gauss_terms)(gauss,residual.gauss_len,args[0],args[1],&deriv,detail); break; \
 case 4: status=FN(nonanalytic_terms)(nonanalytic,residual.nonanalytic_len,args[0],args[1],&deriv,detail); break; \
 case 5: status=FN(state)(&fluid,args[0],args[1],&state,detail); break; \
 case 6: status=FN(density_pt)(&fluid,args[0],args[1],(int32_t)args[2],&value,detail); break; \
 case 7: status=FN(saturation_t)(&fluid,args[0],args[1],args[2],&sat,detail); break; \
 case 8: status=FN(saturation_p)(&fluid,args[0],args[1],args[2],args[3],&satp,detail); break; \
 case 9: status=FN(virial_b)(&fluid,args[0],&value,detail); break; \
 case 10: status=FN(virial_c)(&fluid,args[0],&value,detail); break; \
 case 11: status=FN(boyle_temperature)(&fluid,args[0],args[1],&value,detail); break; \
 case 12: status=FN(flash_pt)(&fluid,args[0],args[1],&flash,detail); break; \
 case 13: status=FN(ancillary_pressure)(ancillary,count,args[0],args[1],args[2],&value,detail); break; \
 case 14: status=FN(ancillary_liquid_density)(ancillary,count,args[0],args[1],args[2],&value,detail); break; \
 default: status=FN(ancillary_vapor_density)(ancillary,count,args[0],args[1],args[2],&value,detail); break; \
 } \
 if (status != 0) return status; \
 if (op <= 4) { out[0]=deriv.a; out[1]=deriv.a_d; out[2]=deriv.a_t; out[3]=deriv.a_dd; out[4]=deriv.a_dt; out[5]=deriv.a_tt; } \
 else if (op == 5) { COPY_STATE(state,out); } \
 else if (op == 7) { out[0]=sat.p; out[1]=sat.rho_l; out[2]=sat.rho_v; out[3]=sat.iterations; } \
 else if (op == 8) { out[0]=satp.t; out[1]=satp.rho_l; out[2]=satp.rho_v; out[3]=satp.iterations; } \
 else if (op == 12) { out[0]=flash.rho; out[1]=flash.phase; COPY_STATE(flash.state,out+2); } \
 else out[0]=value; \
 return status; \
}
#define SUFFIX
BRIDGE(bridge, double)
#undef SUFFIX
#define SUFFIX _f32
BRIDGE(bridge_f32, float)
#undef SUFFIX
*/
import "C"

import (
	"fmt"
	"reflect"
	"strings"

	helmholtz "github.com/ricemath/ricemath-helmholtz-rust/go"
)

// pack copies numeric fields, then slice lengths and elements, without using Go's ABI.
func pack(value any) []C.double { return packValue(nil, reflect.Indirect(reflect.ValueOf(value))) }

func packValue(data []C.double, v reflect.Value) []C.double {
	switch v.Kind() {
	case reflect.Struct:
		for i := 0; i < v.NumField(); i++ {
			f := v.Field(i)
			if f.Kind() == reflect.Slice {
				data = append(data, C.double(f.Len()))
			} else {
				data = packValue(data, f)
			}
		}
		for i := 0; i < v.NumField(); i++ {
			f := v.Field(i)
			if f.Kind() == reflect.Slice {
				data = packElements(data, f)
			}
		}
	case reflect.Slice:
		data = packElements(append(data, C.double(v.Len())), v)
	case reflect.Uint32:
		data = append(data, C.double(v.Uint()))
	default:
		data = append(data, C.double(v.Float()))
	}
	return data
}

func packElements(data []C.double, v reflect.Value) []C.double {
	for i := 0; i < min(v.Len(), 64); i++ {
		data = packValue(data, v.Index(i))
	}
	return data
}

func call[T helmholtz.Float](op int, data []C.double, args ...T) ([15]T, error) {
	var input [4]C.double
	var output [15]C.double
	var result [15]T
	for i, v := range args {
		input[i] = C.double(v)
	}
	var detail C.rm_helmholtz_error_detail
	var status C.int32_t
	if T(1)+T(0x1p-24) == T(1) {
		status = C.bridge_f32(C.int(op), &data[0], &input[0], &output[0], &detail)
	} else {
		status = C.bridge(C.int(op), &data[0], &input[0], &output[0], &detail)
	}
	if status != 0 {
		return result, statusError(status, &detail, op)
	}
	for i, v := range output {
		result[i] = T(v)
	}
	return result, nil
}

func statusError(status C.int32_t, d *C.rm_helmholtz_error_detail, op int) error {
	reason, name := C.GoString(&d.reason[0]), C.GoString(&d.field[0])
	if name == "" {
		names := strings.Fields([]string{
			"ideal delta tau", "residual delta tau", "terms terms delta tau", "terms terms delta tau", "terms terms delta tau",
			"fluid t rho", "fluid p t phase", "fluid t rho_l0 rho_v0", "fluid p t0 rho_l0 rho_v0",
			"fluid t", "fluid t", "fluid t_lo t_hi", "fluid p t",
			"terms terms t_crit p_crit t", "terms terms t_crit rho_crit t", "terms terms t_crit rho_crit t",
		}[op])
		if pos := int(status)/256 - 1; pos >= 0 && pos < len(names) {
			name = names[pos]
		}
	}
	switch C.rm_helmholtz_error_kind(status) {
	case C.RM_HELMHOLTZ_INVALID_INPUT:
		return &helmholtz.InvalidInputError{Name: name, Reason: reason}
	case C.RM_HELMHOLTZ_NO_VALUE:
		return &helmholtz.NoValueError{Reason: reason}
	case C.RM_HELMHOLTZ_NO_CONVERGENCE:
		return &helmholtz.NoConvergenceError{Reason: reason}
	default:
		return fmt.Errorf("cgo status %s (%d): %s", C.GoString(C.rm_helmholtz_error_kind_name(status)), int(status), reason)
	}
}

func derivs[T helmholtz.Float](v [15]T, err error) (helmholtz.Derivs[T], error) {
	return helmholtz.Derivs[T]{A: v[0], AD: v[1], AT: v[2], ADd: v[3], ADt: v[4], ATt: v[5]}, err
}

func stateValue[T helmholtz.Float](v []T) helmholtz.State[T] {
	return helmholtz.State[T]{P: v[0], Z: v[1], U: v[2], H: v[3], S: v[4], A: v[5], G: v[6], Cv: v[7], Cp: v[8], W: v[9], DpDrho: v[10], DpDt: v[11], LnPhi: v[12]}
}
func scalar[T helmholtz.Float](v [15]T, err error) (T, error) { return v[0], err }

func alpha0[T helmholtz.Float](ideal *helmholtz.Ideal[T], delta, tau T) (helmholtz.Derivs[T], error) {
	return derivs(call(0, pack(ideal), delta, tau))
}

func alphar[T helmholtz.Float](residual *helmholtz.Residual[T], delta, tau T) (helmholtz.Derivs[T], error) {
	return derivs(call(1, pack(residual), delta, tau))
}

func powerTerms[T helmholtz.Float](terms []helmholtz.PowerTerm[T], delta, tau T) (helmholtz.Derivs[T], error) {
	return derivs(call(2, pack(&helmholtz.Residual[T]{Power: terms}), delta, tau))
}

func gaussTerms[T helmholtz.Float](terms []helmholtz.GaussTerm[T], delta, tau T) (helmholtz.Derivs[T], error) {
	return derivs(call(3, pack(&helmholtz.Residual[T]{Gauss: terms}), delta, tau))
}

func nonanalyticTerms[T helmholtz.Float](terms []helmholtz.NonAnalyticTerm[T], delta, tau T) (helmholtz.Derivs[T], error) {
	return derivs(call(4, pack(&helmholtz.Residual[T]{Nonanalytic: terms}), delta, tau))
}

func newState[T helmholtz.Float](fluid *helmholtz.Fluid[T], t, rho T) (helmholtz.State[T], error) {
	v, e := call(5, pack(fluid), t, rho)
	return stateValue(v[:]), e
}

func densityPt[T helmholtz.Float](fluid *helmholtz.Fluid[T], p, t T, phase helmholtz.Phase) (T, error) {
	if phase < helmholtz.PhaseLiquid || phase > helmholtz.PhaseStable {
		phase = 3
	}
	return scalar(call(6, pack(fluid), p, t, T(phase)))
}

func saturationT[T helmholtz.Float](fluid *helmholtz.Fluid[T], t, rhoL0, vaporStart T) (helmholtz.Saturation[T], error) {
	v, e := call(7, pack(fluid), t, rhoL0, vaporStart)
	return helmholtz.Saturation[T]{P: v[0], RhoL: v[1], RhoV: v[2], Iterations: uint32(v[3])}, e
}

func newSaturationP[T helmholtz.Float](fluid *helmholtz.Fluid[T], p, t0, rhoL0, vaporStart T) (helmholtz.SaturationP[T], error) {
	v, e := call(8, pack(fluid), p, t0, rhoL0, vaporStart)
	return helmholtz.SaturationP[T]{T: v[0], RhoL: v[1], RhoV: v[2], Iterations: uint32(v[3])}, e
}

func virialB[T helmholtz.Float](fluid *helmholtz.Fluid[T], t T) (T, error) {
	return scalar(call(9, pack(fluid), t))
}

func virialC[T helmholtz.Float](fluid *helmholtz.Fluid[T], t T) (T, error) {
	return scalar(call(10, pack(fluid), t))
}

func boyleTemperature[T helmholtz.Float](fluid *helmholtz.Fluid[T], tLo, tHi T) (T, error) {
	return scalar(call(11, pack(fluid), tLo, tHi))
}

func flashPt[T helmholtz.Float](fluid *helmholtz.Fluid[T], p, t T) (helmholtz.PtFlash[T], error) {
	v, e := call(12, pack(fluid), p, t)
	return helmholtz.PtFlash[T]{Rho: v[0], Phase: helmholtz.FlashPhase(v[1]), State: stateValue(v[2:])}, e
}

func ancillaryPressure[T helmholtz.Float](terms []helmholtz.AncillaryTerm[T], tCrit, pCrit, t T) (T, error) {
	return scalar(call(13, pack(terms), tCrit, pCrit, t))
}

func ancillaryLiquidDensity[T helmholtz.Float](terms []helmholtz.AncillaryTerm[T], tCrit, rhoCrit, t T) (T, error) {
	return scalar(call(14, pack(terms), tCrit, rhoCrit, t))
}

func ancillaryVaporDensity[T helmholtz.Float](terms []helmholtz.AncillaryTerm[T], tCrit, rhoCrit, t T) (T, error) {
	return scalar(call(15, pack(terms), tCrit, rhoCrit, t))
}

var (
	// Alpha0 and Alpha0F32 call Rust at their respective precisions; input rules match helmholtz.Alpha0.
	Alpha0, Alpha0F32 = alpha0[float64], alpha0[float32]
	// Alphar and AlpharF32 call Rust at their respective precisions; input rules match helmholtz.Alphar.
	Alphar, AlpharF32 = alphar[float64], alphar[float32]
	// PowerTerms and PowerTermsF32 call Rust at their respective precisions; input rules match helmholtz.PowerTerms.
	PowerTerms, PowerTermsF32 = powerTerms[float64], powerTerms[float32]
	// GaussTerms and GaussTermsF32 call Rust at their respective precisions; input rules match helmholtz.GaussTerms.
	GaussTerms, GaussTermsF32 = gaussTerms[float64], gaussTerms[float32]
	// NonanalyticTerms and NonanalyticTermsF32 call Rust at their respective precisions; input rules match helmholtz.NonanalyticTerms.
	NonanalyticTerms, NonanalyticTermsF32 = nonanalyticTerms[float64], nonanalyticTerms[float32]
	// NewState and NewStateF32 call Rust at their respective precisions; input rules match helmholtz.NewState.
	NewState, NewStateF32 = newState[float64], newState[float32]
	// DensityPt and DensityPtF32 call Rust at their respective precisions; input rules match helmholtz.DensityPt.
	DensityPt, DensityPtF32 = densityPt[float64], densityPt[float32]
	// SaturationT and SaturationTF32 call Rust at their respective precisions; input rules match helmholtz.SaturationT.
	SaturationT, SaturationTF32 = saturationT[float64], saturationT[float32]
	// NewSaturationP and NewSaturationPF32 call Rust at their respective precisions; input rules match helmholtz.NewSaturationP.
	NewSaturationP, NewSaturationPF32 = newSaturationP[float64], newSaturationP[float32]
	// VirialB and VirialBF32 call Rust at their respective precisions; input rules match helmholtz.VirialB.
	VirialB, VirialBF32 = virialB[float64], virialB[float32]
	// VirialC and VirialCF32 call Rust at their respective precisions; input rules match helmholtz.VirialC.
	VirialC, VirialCF32 = virialC[float64], virialC[float32]
	// BoyleTemperature and BoyleTemperatureF32 call Rust at their respective precisions; input rules match helmholtz.BoyleTemperature.
	BoyleTemperature, BoyleTemperatureF32 = boyleTemperature[float64], boyleTemperature[float32]
	// FlashPt and FlashPtF32 call Rust at their respective precisions; input rules match helmholtz.FlashPt.
	FlashPt, FlashPtF32 = flashPt[float64], flashPt[float32]
	// AncillaryPressure and AncillaryPressureF32 call Rust at their respective precisions; input rules match helmholtz.AncillaryPressure.
	AncillaryPressure, AncillaryPressureF32 = ancillaryPressure[float64], ancillaryPressure[float32]
	// AncillaryLiquidDensity and AncillaryLiquidDensityF32 call Rust at their respective precisions; input rules match helmholtz.AncillaryLiquidDensity.
	AncillaryLiquidDensity, AncillaryLiquidDensityF32 = ancillaryLiquidDensity[float64], ancillaryLiquidDensity[float32]
	// AncillaryVaporDensity and AncillaryVaporDensityF32 call Rust at their respective precisions; input rules match helmholtz.AncillaryVaporDensity.
	AncillaryVaporDensity, AncillaryVaporDensityF32 = ancillaryVaporDensity[float64], ancillaryVaporDensity[float32]
)
