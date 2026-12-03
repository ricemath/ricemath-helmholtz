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
static int32_t NAME(int op, const double *data, const double *args, double *out, rm_helmholtz_error_detail *detail) { \
 TYPE(ideal_power) ip[64]; TYPE(planck_einstein) pe[64];TYPE(power_term) power[64]; TYPE(gauss_term) gauss[64];TYPE(nonanalytic_term) nonanalytic[64]; TYPE(ancillary_term) ancillary[64];TYPE(ideal) ideal = {0}; TYPE(residual) residual = {0}; TYPE(fluid) fluid = {0};TYPE(derivs) deriv = {0}; TYPE(state_values) state = {0};TYPE(saturation_values) sat = {0}; TYPE(saturation_p_values) satp = {0};TYPE(flash_values) flash = {0}; REAL value = 0; \
 int32_t status; size_t count = 0; \
 if (op >= 5 && op <= 12) { fluid.t_red=TAKE(); fluid.rho_red=TAKE(); fluid.r=TAKE(); fluid.molar_mass=TAKE();fluid.t_crit=TAKE(); fluid.p_crit=TAKE(); fluid.rho_crit=TAKE(); fluid.rho_max=TAKE(); } \
 if (op == 0 || (op >= 5 && op <= 12)) { ideal.a1=TAKE(); ideal.a2=TAKE(); ideal.c=TAKE(); ideal.power_len=(size_t)TAKE(); ideal.planck_len=(size_t)TAKE(); for (size_t i=0; i<ideal.power_len && i<64; ++i) { ip[i].n=TAKE(); ip[i].t=TAKE(); }for (size_t i=0; i<ideal.planck_len && i<64; ++i) { pe[i].v=TAKE(); pe[i].theta=TAKE(); } ideal.power=ip; ideal.planck=pe; fluid.ideal=ideal; } \
 if (op >= 1 && op <= 12) { residual.power_len=(size_t)TAKE(); residual.gauss_len=(size_t)TAKE(); residual.nonanalytic_len=(size_t)TAKE(); for (size_t i=0; i<residual.power_len && i<64; ++i) { power[i].n=TAKE(); power[i].d=(uint32_t)TAKE(); power[i].t=TAKE(); power[i].l=(uint32_t)TAKE(); power[i].gamma=TAKE(); } for (size_t i=0; i<residual.gauss_len && i<64; ++i) { gauss[i].n=TAKE(); gauss[i].d=(uint32_t)TAKE(); gauss[i].t=TAKE(); gauss[i].eta=TAKE(); gauss[i].beta=TAKE(); gauss[i].gamma=TAKE(); gauss[i].epsilon=TAKE(); } for (size_t i=0; i<residual.nonanalytic_len && i<64; ++i) { nonanalytic[i].n=TAKE(); nonanalytic[i].a=TAKE(); nonanalytic[i].b=TAKE(); nonanalytic[i].beta=TAKE();nonanalytic[i].big_a=TAKE(); nonanalytic[i].big_b=TAKE(); nonanalytic[i].big_c=TAKE(); nonanalytic[i].big_d=TAKE(); } residual.power=power; residual.gauss=gauss; residual.nonanalytic=nonanalytic; fluid.residual=residual; } \
 if (op >= 13) { count=(size_t)TAKE(); for (size_t i=0; i<count && i<64; ++i) { ancillary[i].n=TAKE(); ancillary[i].t=TAKE(); } } \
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
 else if (op == 12) { out[0]=flash.phase; out[1]=flash.rho; COPY_STATE(flash.state,out+2); } \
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

	h "github.com/ricemath/ricemath-helmholtz-rust/go"
)

// pack copies numeric fields, then slice lengths and elements, without using Go's ABI.
func pack(value any) []C.double { return packValue(nil, reflect.Indirect(reflect.ValueOf(value))) }

func packValue(data []C.double, v reflect.Value) []C.double {
	if v.Kind() == reflect.Struct {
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
	} else if v.Kind() == reflect.Slice {
		data = packElements(append(data, C.double(v.Len())), v)
	} else if v.Kind() == reflect.Uint32 {
		data = append(data, C.double(v.Uint()))
	} else {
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

// wrap uses the pure Go function only for its type, never for evaluation.
func wrap[F any](op int, signature F) F {
	typ := reflect.TypeOf(signature)
	return reflect.MakeFunc(typ, func(args []reflect.Value) []reflect.Value {
		data := pack(args[0].Interface())
		if op >= 2 && op <= 4 {
			lengths := make([]C.double, 3, len(data)+2)
			lengths[op-2] = data[0]
			data = append(lengths, data[1:]...)
		}
		var input [4]C.double
		for i, v := range args[1:] {
			input[i] = C.double(v.Convert(reflect.TypeFor[float64]()).Float())
		}
		if op == 6 && (input[2] < 0 || input[2] > 2) {
			input[2] = 3
		}
		var output [15]C.double
		var detail C.rm_helmholtz_error_detail
		status := C.int32_t(0)
		if typ.In(1).Kind() == reflect.Float32 {
			status = C.bridge_f32(C.int(op), &data[0], &input[0], &output[0], &detail)
		} else {
			status = C.bridge(C.int(op), &data[0], &input[0], &output[0], &detail)
		}
		value, err := reflect.New(typ.Out(0)).Elem(), reflect.Zero(typ.Out(1))
		if status != 0 {
			err = reflect.ValueOf(statusError(status, &detail, op))
		} else {
			unpack(value, output[:])
		}
		return []reflect.Value{value, err}
	}).Interface().(F)
}

func unpack(v reflect.Value, data []C.double) []C.double {
	if v.Kind() == reflect.Struct {
		for i := 0; i < v.NumField(); i++ {
			data = unpack(v.Field(i), data)
		}
		return data
	}
	v.Set(reflect.ValueOf(float64(data[0])).Convert(v.Type()))
	return data[1:]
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
		return &h.InvalidInputError{Name: name, Reason: reason}
	case C.RM_HELMHOLTZ_NO_VALUE:
		return &h.NoValueError{Reason: reason}
	case C.RM_HELMHOLTZ_NO_CONVERGENCE:
		return &h.NoConvergenceError{Reason: reason}
	default:
		return fmt.Errorf("cgo status %s (%d): %s", C.GoString(C.rm_helmholtz_error_kind_name(status)), int(status), reason)
	}
}

// Rust entry points share the pure Go signatures; F32 selects float32.
var (
	Alpha0                    = wrap(0, h.Alpha0[float64])
	Alpha0F32                 = wrap(0, h.Alpha0[float32])
	Alphar                    = wrap(1, h.Alphar[float64])
	AlpharF32                 = wrap(1, h.Alphar[float32])
	PowerTerms                = wrap(2, h.PowerTerms[float64])
	PowerTermsF32             = wrap(2, h.PowerTerms[float32])
	GaussTerms                = wrap(3, h.GaussTerms[float64])
	GaussTermsF32             = wrap(3, h.GaussTerms[float32])
	NonanalyticTerms          = wrap(4, h.NonanalyticTerms[float64])
	NonanalyticTermsF32       = wrap(4, h.NonanalyticTerms[float32])
	NewState                  = wrap(5, h.NewState[float64])
	NewStateF32               = wrap(5, h.NewState[float32])
	DensityPt                 = wrap(6, h.DensityPt[float64])
	DensityPtF32              = wrap(6, h.DensityPt[float32])
	SaturationT               = wrap(7, h.SaturationT[float64])
	SaturationTF32            = wrap(7, h.SaturationT[float32])
	NewSaturationP            = wrap(8, h.NewSaturationP[float64])
	NewSaturationPF32         = wrap(8, h.NewSaturationP[float32])
	VirialB                   = wrap(9, h.VirialB[float64])
	VirialBF32                = wrap(9, h.VirialB[float32])
	VirialC                   = wrap(10, h.VirialC[float64])
	VirialCF32                = wrap(10, h.VirialC[float32])
	BoyleTemperature          = wrap(11, h.BoyleTemperature[float64])
	BoyleTemperatureF32       = wrap(11, h.BoyleTemperature[float32])
	FlashPt                   = wrap(12, h.FlashPt[float64])
	FlashPtF32                = wrap(12, h.FlashPt[float32])
	AncillaryPressure         = wrap(13, h.AncillaryPressure[float64])
	AncillaryPressureF32      = wrap(13, h.AncillaryPressure[float32])
	AncillaryLiquidDensity    = wrap(14, h.AncillaryLiquidDensity[float64])
	AncillaryLiquidDensityF32 = wrap(14, h.AncillaryLiquidDensity[float32])
	AncillaryVaporDensity     = wrap(15, h.AncillaryVaporDensity[float64])
	AncillaryVaporDensityF32  = wrap(15, h.AncillaryVaporDensity[float32])
)
