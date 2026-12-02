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
 (o)[0]=(state_value).p; (o)[1]=(state_value).z; (o)[2]=(state_value).u; (o)[3]=(state_value).h; \
 (o)[4]=(state_value).s; (o)[5]=(state_value).a; (o)[6]=(state_value).g; (o)[7]=(state_value).cv; \
 (o)[8]=(state_value).cp; (o)[9]=(state_value).w; (o)[10]=(state_value).dp_drho; \
 (o)[11]=(state_value).dp_dt; (o)[12]=(state_value).ln_phi; } while (0)

#define SUFFIX
static int32_t bridge(int op, const double *data, const double *args,
 double *out, rm_helmholtz_error_detail *detail) {
 TYPE(ideal_power) ip[64]; TYPE(planck_einstein) pe[64];
 TYPE(power_term) power[64]; TYPE(gauss_term) gauss[64];
 TYPE(nonanalytic_term) nonanalytic[64]; TYPE(ancillary_term) ancillary[64];
 TYPE(ideal) ideal = {0}; TYPE(residual) residual = {0}; TYPE(fluid) fluid = {0};
 TYPE(derivs) deriv = {0}; TYPE(state_values) state = {0};
 TYPE(saturation_values) sat = {0}; TYPE(saturation_p_values) satp = {0};
 TYPE(flash_values) flash = {0}; double value = 0;
 int32_t status; size_t count = 0;
 if (op >= 5 && op <= 12) {
  fluid.t_red=TAKE(); fluid.rho_red=TAKE(); fluid.r=TAKE(); fluid.molar_mass=TAKE();
  fluid.t_crit=TAKE(); fluid.p_crit=TAKE(); fluid.rho_crit=TAKE(); fluid.rho_max=TAKE();
 }
 if (op == 0 || (op >= 5 && op <= 12)) {
  ideal.a1=TAKE(); ideal.a2=TAKE(); ideal.c=TAKE();
  ideal.power_len=(size_t)TAKE(); ideal.planck_len=(size_t)TAKE();
  for (size_t i=0; i<ideal.power_len && i<64; ++i) { ip[i].n=TAKE(); ip[i].t=TAKE(); }
  for (size_t i=0; i<ideal.planck_len && i<64; ++i) { pe[i].v=TAKE(); pe[i].theta=TAKE(); }
  ideal.power=ip; ideal.planck=pe; fluid.ideal=ideal;
 }
 if (op >= 1 && op <= 12) {
  residual.power_len=(size_t)TAKE(); residual.gauss_len=(size_t)TAKE(); residual.nonanalytic_len=(size_t)TAKE();
  for (size_t i=0; i<residual.power_len && i<64; ++i) {
   power[i].n=TAKE(); power[i].d=(uint32_t)TAKE(); power[i].t=TAKE(); power[i].l=(uint32_t)TAKE(); power[i].gamma=TAKE();
  }
  for (size_t i=0; i<residual.gauss_len && i<64; ++i) {
   gauss[i].n=TAKE(); gauss[i].d=(uint32_t)TAKE(); gauss[i].t=TAKE(); gauss[i].eta=TAKE(); gauss[i].beta=TAKE(); gauss[i].gamma=TAKE(); gauss[i].epsilon=TAKE();
  }
  for (size_t i=0; i<residual.nonanalytic_len && i<64; ++i) {
   nonanalytic[i].n=TAKE(); nonanalytic[i].a=TAKE(); nonanalytic[i].b=TAKE(); nonanalytic[i].beta=TAKE();
   nonanalytic[i].big_a=TAKE(); nonanalytic[i].big_b=TAKE(); nonanalytic[i].big_c=TAKE(); nonanalytic[i].big_d=TAKE();
  }
  residual.power=power; residual.gauss=gauss; residual.nonanalytic=nonanalytic; fluid.residual=residual;
 }
 if (op >= 13) {
  count=(size_t)TAKE();
  for (size_t i=0; i<count && i<64; ++i) { ancillary[i].n=TAKE(); ancillary[i].t=TAKE(); }
 }
 switch (op) {
 case 0: status=FN(alpha0)(&ideal,args[0],args[1],&deriv,detail); break;
 case 1: status=FN(alphar)(&residual,args[0],args[1],&deriv,detail); break;
 case 2: status=FN(power_terms)(power,residual.power_len,args[0],args[1],&deriv,detail); break;
 case 3: status=FN(gauss_terms)(gauss,residual.gauss_len,args[0],args[1],&deriv,detail); break;
 case 4: status=FN(nonanalytic_terms)(nonanalytic,residual.nonanalytic_len,args[0],args[1],&deriv,detail); break;
 case 5: status=FN(state)(&fluid,args[0],args[1],&state,detail); break;
 case 6: status=FN(density_pt)(&fluid,args[0],args[1],(int32_t)args[2],&value,detail); break;
 case 7: status=FN(saturation_t)(&fluid,args[0],args[1],args[2],&sat,detail); break;
 case 8: status=FN(saturation_p)(&fluid,args[0],args[1],args[2],args[3],&satp,detail); break;
 case 9: status=FN(virial_b)(&fluid,args[0],&value,detail); break;
 case 10: status=FN(virial_c)(&fluid,args[0],&value,detail); break;
 case 11: status=FN(boyle_temperature)(&fluid,args[0],args[1],&value,detail); break;
 case 12: status=FN(flash_pt)(&fluid,args[0],args[1],&flash,detail); break;
 case 13: status=FN(ancillary_pressure)(ancillary,count,args[0],args[1],args[2],&value,detail); break;
 case 14: status=FN(ancillary_liquid_density)(ancillary,count,args[0],args[1],args[2],&value,detail); break;
 default: status=FN(ancillary_vapor_density)(ancillary,count,args[0],args[1],args[2],&value,detail); break;
 }
 if (status != 0) return status;
 if (op <= 4) { out[0]=deriv.a; out[1]=deriv.a_d; out[2]=deriv.a_t; out[3]=deriv.a_dd; out[4]=deriv.a_dt; out[5]=deriv.a_tt; }
 else if (op == 5) { COPY_STATE(state,out); }
 else if (op == 7) { out[0]=sat.p; out[1]=sat.rho_l; out[2]=sat.rho_v; out[3]=sat.iterations; }
 else if (op == 8) { out[0]=satp.t; out[1]=satp.rho_l; out[2]=satp.rho_v; out[3]=satp.iterations; }
 else if (op == 12) { out[0]=flash.rho; out[1]=flash.phase; COPY_STATE(flash.state,out+2); }
 else out[0]=value;
 return status;
}
#undef SUFFIX

#define SUFFIX _f32
static int32_t bridge_f32(int op, const double *data, const double *args,
 double *out, rm_helmholtz_error_detail *detail) {
 TYPE(ideal_power) ip[64]; TYPE(planck_einstein) pe[64];
 TYPE(power_term) power[64]; TYPE(gauss_term) gauss[64];
 TYPE(nonanalytic_term) nonanalytic[64]; TYPE(ancillary_term) ancillary[64];
 TYPE(ideal) ideal = {0}; TYPE(residual) residual = {0}; TYPE(fluid) fluid = {0};
 TYPE(derivs) deriv = {0}; TYPE(state_values) state = {0};
 TYPE(saturation_values) sat = {0}; TYPE(saturation_p_values) satp = {0};
 TYPE(flash_values) flash = {0}; float value = 0;
 int32_t status; size_t count = 0;
 if (op >= 5 && op <= 12) {
  fluid.t_red=TAKE(); fluid.rho_red=TAKE(); fluid.r=TAKE(); fluid.molar_mass=TAKE();
  fluid.t_crit=TAKE(); fluid.p_crit=TAKE(); fluid.rho_crit=TAKE(); fluid.rho_max=TAKE();
 }
 if (op == 0 || (op >= 5 && op <= 12)) {
  ideal.a1=TAKE(); ideal.a2=TAKE(); ideal.c=TAKE();
  ideal.power_len=(size_t)TAKE(); ideal.planck_len=(size_t)TAKE();
  for (size_t i=0; i<ideal.power_len && i<64; ++i) { ip[i].n=TAKE(); ip[i].t=TAKE(); }
  for (size_t i=0; i<ideal.planck_len && i<64; ++i) { pe[i].v=TAKE(); pe[i].theta=TAKE(); }
  ideal.power=ip; ideal.planck=pe; fluid.ideal=ideal;
 }
 if (op >= 1 && op <= 12) {
  residual.power_len=(size_t)TAKE(); residual.gauss_len=(size_t)TAKE(); residual.nonanalytic_len=(size_t)TAKE();
  for (size_t i=0; i<residual.power_len && i<64; ++i) {
   power[i].n=TAKE(); power[i].d=(uint32_t)TAKE(); power[i].t=TAKE(); power[i].l=(uint32_t)TAKE(); power[i].gamma=TAKE();
  }
  for (size_t i=0; i<residual.gauss_len && i<64; ++i) {
   gauss[i].n=TAKE(); gauss[i].d=(uint32_t)TAKE(); gauss[i].t=TAKE(); gauss[i].eta=TAKE(); gauss[i].beta=TAKE(); gauss[i].gamma=TAKE(); gauss[i].epsilon=TAKE();
  }
  for (size_t i=0; i<residual.nonanalytic_len && i<64; ++i) {
   nonanalytic[i].n=TAKE(); nonanalytic[i].a=TAKE(); nonanalytic[i].b=TAKE(); nonanalytic[i].beta=TAKE();
   nonanalytic[i].big_a=TAKE(); nonanalytic[i].big_b=TAKE(); nonanalytic[i].big_c=TAKE(); nonanalytic[i].big_d=TAKE();
  }
  residual.power=power; residual.gauss=gauss; residual.nonanalytic=nonanalytic; fluid.residual=residual;
 }
 if (op >= 13) {
  count=(size_t)TAKE();
  for (size_t i=0; i<count && i<64; ++i) { ancillary[i].n=TAKE(); ancillary[i].t=TAKE(); }
 }
 switch (op) {
 case 0: status=FN(alpha0)(&ideal,args[0],args[1],&deriv,detail); break;
 case 1: status=FN(alphar)(&residual,args[0],args[1],&deriv,detail); break;
 case 2: status=FN(power_terms)(power,residual.power_len,args[0],args[1],&deriv,detail); break;
 case 3: status=FN(gauss_terms)(gauss,residual.gauss_len,args[0],args[1],&deriv,detail); break;
 case 4: status=FN(nonanalytic_terms)(nonanalytic,residual.nonanalytic_len,args[0],args[1],&deriv,detail); break;
 case 5: status=FN(state)(&fluid,args[0],args[1],&state,detail); break;
 case 6: status=FN(density_pt)(&fluid,args[0],args[1],(int32_t)args[2],&value,detail); break;
 case 7: status=FN(saturation_t)(&fluid,args[0],args[1],args[2],&sat,detail); break;
 case 8: status=FN(saturation_p)(&fluid,args[0],args[1],args[2],args[3],&satp,detail); break;
 case 9: status=FN(virial_b)(&fluid,args[0],&value,detail); break;
 case 10: status=FN(virial_c)(&fluid,args[0],&value,detail); break;
 case 11: status=FN(boyle_temperature)(&fluid,args[0],args[1],&value,detail); break;
 case 12: status=FN(flash_pt)(&fluid,args[0],args[1],&flash,detail); break;
 case 13: status=FN(ancillary_pressure)(ancillary,count,args[0],args[1],args[2],&value,detail); break;
 case 14: status=FN(ancillary_liquid_density)(ancillary,count,args[0],args[1],args[2],&value,detail); break;
 default: status=FN(ancillary_vapor_density)(ancillary,count,args[0],args[1],args[2],&value,detail); break;
 }
 if (status != 0) return status;
 if (op <= 4) { out[0]=deriv.a; out[1]=deriv.a_d; out[2]=deriv.a_t; out[3]=deriv.a_dd; out[4]=deriv.a_dt; out[5]=deriv.a_tt; }
 else if (op == 5) { COPY_STATE(state,out); }
 else if (op == 7) { out[0]=sat.p; out[1]=sat.rho_l; out[2]=sat.rho_v; out[3]=sat.iterations; }
 else if (op == 8) { out[0]=satp.t; out[1]=satp.rho_l; out[2]=satp.rho_v; out[3]=satp.iterations; }
 else if (op == 12) { out[0]=flash.rho; out[1]=flash.phase; COPY_STATE(flash.state,out+2); }
 else out[0]=value;
 return status;
}
#undef SUFFIX
*/
import "C"

import (
	"fmt"

	helmholtz "github.com/ricemath/ricemath-helmholtz-rust/go"
)

// marshal helpers copy values explicitly; Go struct layout is never used as a C ABI.
func appendValues[T helmholtz.Float](data []C.double, values ...T) []C.double {
	for _, v := range values {
		data = append(data, C.double(v))
	}
	return data
}

func packIdeal[T helmholtz.Float](data []C.double, ideal *helmholtz.Ideal[T]) []C.double {
	data = appendValues(data, ideal.A1, ideal.A2, ideal.C)
	data = append(data, C.double(len(ideal.Power)), C.double(len(ideal.Planck)))
	for _, v := range ideal.Power[:min(len(ideal.Power), 64)] {
		data = appendValues(data, v.N, v.T)
	}
	for _, v := range ideal.Planck[:min(len(ideal.Planck), 64)] {
		data = appendValues(data, v.V, v.Theta)
	}
	return data
}

func packResidual[T helmholtz.Float](data []C.double, r *helmholtz.Residual[T]) []C.double {
	data = append(data, C.double(len(r.Power)), C.double(len(r.Gauss)), C.double(len(r.Nonanalytic)))
	for _, v := range r.Power[:min(len(r.Power), 64)] {
		data = append(data, C.double(v.N), C.double(v.D), C.double(v.T), C.double(v.L), C.double(v.Gamma))
	}
	for _, v := range r.Gauss[:min(len(r.Gauss), 64)] {
		data = append(data, C.double(v.N), C.double(v.D), C.double(v.T), C.double(v.Eta), C.double(v.Beta), C.double(v.Gamma), C.double(v.Epsilon))
	}
	for _, v := range r.Nonanalytic[:min(len(r.Nonanalytic), 64)] {
		data = appendValues(data, v.N, v.A, v.B, v.Beta, v.BigA, v.BigB, v.BigC, v.BigD)
	}
	return data
}

func packFluid[T helmholtz.Float](f *helmholtz.Fluid[T]) []C.double {
	data := appendValues(nil, f.TRed, f.RhoRed, f.R, f.MolarMass, f.TCrit, f.PCrit, f.RhoCrit, f.RhoMax)
	return packResidual(packIdeal(data, &f.Ideal), &f.Residual)
}

func packAncillary[T helmholtz.Float](terms []helmholtz.AncillaryTerm[T]) []C.double {
	data := []C.double{C.double(len(terms))}
	for _, v := range terms[:min(len(terms), 64)] {
		data = appendValues(data, v.N, v.T)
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
		names := []string{"fluid", "t", "rho"}
		switch op {
		case 0:
			names = []string{"ideal", "delta", "tau"}
		case 1:
			names = []string{"residual", "delta", "tau"}
		case 2, 3, 4:
			names = []string{"terms", "terms", "delta", "tau"}
		case 6:
			names = []string{"fluid", "p", "t", "phase"}
		case 7:
			names = []string{"fluid", "t", "rho_l0", "rho_v0"}
		case 8:
			names = []string{"fluid", "p", "t0", "rho_l0", "rho_v0"}
		case 11:
			names = []string{"fluid", "t_lo", "t_hi"}
		case 12:
			names = []string{"fluid", "p", "t"}
		case 13:
			names = []string{"terms", "terms", "t_crit", "p_crit", "t"}
		case 14, 15:
			names = []string{"terms", "terms", "t_crit", "rho_crit", "t"}
		}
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

// Alpha0 calls the Rust C library; units and input rules match helmholtz.Alpha0.
func Alpha0(ideal *helmholtz.Ideal[float64], delta, tau float64) (helmholtz.Derivs[float64], error) {
	return derivs(call(0, packIdeal(nil, ideal), delta, tau))
}

// Alphar calls the Rust C library; units and input rules match helmholtz.Alphar.
func Alphar(residual *helmholtz.Residual[float64], delta, tau float64) (helmholtz.Derivs[float64], error) {
	return derivs(call(1, packResidual(nil, residual), delta, tau))
}

// PowerTerms calls the Rust C library; units and input rules match helmholtz.PowerTerms.
func PowerTerms(terms []helmholtz.PowerTerm[float64], delta, tau float64) (helmholtz.Derivs[float64], error) {
	return derivs(call(2, packResidual(nil, &helmholtz.Residual[float64]{Power: terms}), delta, tau))
}

// GaussTerms calls the Rust C library; units and input rules match helmholtz.GaussTerms.
func GaussTerms(terms []helmholtz.GaussTerm[float64], delta, tau float64) (helmholtz.Derivs[float64], error) {
	return derivs(call(3, packResidual(nil, &helmholtz.Residual[float64]{Gauss: terms}), delta, tau))
}

// NonanalyticTerms calls the Rust C library; units and input rules match helmholtz.NonanalyticTerms.
func NonanalyticTerms(terms []helmholtz.NonAnalyticTerm[float64], delta, tau float64) (helmholtz.Derivs[float64], error) {
	return derivs(call(4, packResidual(nil, &helmholtz.Residual[float64]{Nonanalytic: terms}), delta, tau))
}

// NewState calls the Rust C library; units and input rules match helmholtz.NewState.
func NewState(fluid *helmholtz.Fluid[float64], t, rho float64) (helmholtz.State[float64], error) {
	v, e := call(5, packFluid(fluid), t, rho)
	return stateValue(v[:]), e
}

// DensityPt calls the Rust C library; units and input rules match helmholtz.DensityPt.
func DensityPt(fluid *helmholtz.Fluid[float64], p, t float64, phase helmholtz.Phase) (float64, error) {
	if phase < helmholtz.PhaseLiquid || phase > helmholtz.PhaseStable {
		phase = 3
	}
	return scalar(call(6, packFluid(fluid), p, t, float64(phase)))
}

// SaturationT calls the Rust C library; units and input rules match helmholtz.SaturationT.
func SaturationT(fluid *helmholtz.Fluid[float64], t, rhoL0, vaporStart float64) (helmholtz.Saturation[float64], error) {
	v, e := call(7, packFluid(fluid), t, rhoL0, vaporStart)
	return helmholtz.Saturation[float64]{P: v[0], RhoL: v[1], RhoV: v[2], Iterations: uint32(v[3])}, e
}

// NewSaturationP calls the Rust C library; units and input rules match helmholtz.NewSaturationP.
func NewSaturationP(fluid *helmholtz.Fluid[float64], p, t0, rhoL0, vaporStart float64) (helmholtz.SaturationP[float64], error) {
	v, e := call(8, packFluid(fluid), p, t0, rhoL0, vaporStart)
	return helmholtz.SaturationP[float64]{T: v[0], RhoL: v[1], RhoV: v[2], Iterations: uint32(v[3])}, e
}

// VirialB calls the Rust C library; units and input rules match helmholtz.VirialB.
func VirialB(fluid *helmholtz.Fluid[float64], t float64) (float64, error) {
	return scalar(call(9, packFluid(fluid), t))
}

// VirialC calls the Rust C library; units and input rules match helmholtz.VirialC.
func VirialC(fluid *helmholtz.Fluid[float64], t float64) (float64, error) {
	return scalar(call(10, packFluid(fluid), t))
}

// BoyleTemperature calls the Rust C library; units and input rules match helmholtz.BoyleTemperature.
func BoyleTemperature(fluid *helmholtz.Fluid[float64], tLo, tHi float64) (float64, error) {
	return scalar(call(11, packFluid(fluid), tLo, tHi))
}

// FlashPt calls the Rust C library; units and input rules match helmholtz.FlashPt.
func FlashPt(fluid *helmholtz.Fluid[float64], p, t float64) (helmholtz.PtFlash[float64], error) {
	v, e := call(12, packFluid(fluid), p, t)
	return helmholtz.PtFlash[float64]{Rho: v[0], Phase: helmholtz.FlashPhase(v[1]), State: stateValue(v[2:])}, e
}

// AncillaryPressure calls the Rust C library; units and input rules match helmholtz.AncillaryPressure.
func AncillaryPressure(terms []helmholtz.AncillaryTerm[float64], tCrit, pCrit, t float64) (float64, error) {
	return scalar(call(13, packAncillary(terms), tCrit, pCrit, t))
}

// AncillaryLiquidDensity calls the Rust C library; units and input rules match helmholtz.AncillaryLiquidDensity.
func AncillaryLiquidDensity(terms []helmholtz.AncillaryTerm[float64], tCrit, rhoCrit, t float64) (float64, error) {
	return scalar(call(14, packAncillary(terms), tCrit, rhoCrit, t))
}

// AncillaryVaporDensity calls the Rust C library; units and input rules match helmholtz.AncillaryVaporDensity.
func AncillaryVaporDensity(terms []helmholtz.AncillaryTerm[float64], tCrit, rhoCrit, t float64) (float64, error) {
	return scalar(call(15, packAncillary(terms), tCrit, rhoCrit, t))
}

// Alpha0F32 calls the Rust C library; units and input rules match helmholtz.Alpha0.
func Alpha0F32(ideal *helmholtz.Ideal[float32], delta, tau float32) (helmholtz.Derivs[float32], error) {
	return derivs(call(0, packIdeal(nil, ideal), delta, tau))
}

// AlpharF32 calls the Rust C library; units and input rules match helmholtz.Alphar.
func AlpharF32(residual *helmholtz.Residual[float32], delta, tau float32) (helmholtz.Derivs[float32], error) {
	return derivs(call(1, packResidual(nil, residual), delta, tau))
}

// PowerTermsF32 calls the Rust C library; units and input rules match helmholtz.PowerTerms.
func PowerTermsF32(terms []helmholtz.PowerTerm[float32], delta, tau float32) (helmholtz.Derivs[float32], error) {
	return derivs(call(2, packResidual(nil, &helmholtz.Residual[float32]{Power: terms}), delta, tau))
}

// GaussTermsF32 calls the Rust C library; units and input rules match helmholtz.GaussTerms.
func GaussTermsF32(terms []helmholtz.GaussTerm[float32], delta, tau float32) (helmholtz.Derivs[float32], error) {
	return derivs(call(3, packResidual(nil, &helmholtz.Residual[float32]{Gauss: terms}), delta, tau))
}

// NonanalyticTermsF32 calls the Rust C library; units and input rules match helmholtz.NonanalyticTerms.
func NonanalyticTermsF32(terms []helmholtz.NonAnalyticTerm[float32], delta, tau float32) (helmholtz.Derivs[float32], error) {
	return derivs(call(4, packResidual(nil, &helmholtz.Residual[float32]{Nonanalytic: terms}), delta, tau))
}

// NewStateF32 calls the Rust C library; units and input rules match helmholtz.NewState.
func NewStateF32(fluid *helmholtz.Fluid[float32], t, rho float32) (helmholtz.State[float32], error) {
	v, e := call(5, packFluid(fluid), t, rho)
	return stateValue(v[:]), e
}

// DensityPtF32 calls the Rust C library; units and input rules match helmholtz.DensityPt.
func DensityPtF32(fluid *helmholtz.Fluid[float32], p, t float32, phase helmholtz.Phase) (float32, error) {
	if phase < helmholtz.PhaseLiquid || phase > helmholtz.PhaseStable {
		phase = 3
	}
	return scalar(call(6, packFluid(fluid), p, t, float32(phase)))
}

// SaturationTF32 calls the Rust C library; units and input rules match helmholtz.SaturationT.
func SaturationTF32(fluid *helmholtz.Fluid[float32], t, rhoL0, vaporStart float32) (helmholtz.Saturation[float32], error) {
	v, e := call(7, packFluid(fluid), t, rhoL0, vaporStart)
	return helmholtz.Saturation[float32]{P: v[0], RhoL: v[1], RhoV: v[2], Iterations: uint32(v[3])}, e
}

// NewSaturationPF32 calls the Rust C library; units and input rules match helmholtz.NewSaturationP.
func NewSaturationPF32(fluid *helmholtz.Fluid[float32], p, t0, rhoL0, vaporStart float32) (helmholtz.SaturationP[float32], error) {
	v, e := call(8, packFluid(fluid), p, t0, rhoL0, vaporStart)
	return helmholtz.SaturationP[float32]{T: v[0], RhoL: v[1], RhoV: v[2], Iterations: uint32(v[3])}, e
}

// VirialBF32 calls the Rust C library; units and input rules match helmholtz.VirialB.
func VirialBF32(fluid *helmholtz.Fluid[float32], t float32) (float32, error) {
	return scalar(call(9, packFluid(fluid), t))
}

// VirialCF32 calls the Rust C library; units and input rules match helmholtz.VirialC.
func VirialCF32(fluid *helmholtz.Fluid[float32], t float32) (float32, error) {
	return scalar(call(10, packFluid(fluid), t))
}

// BoyleTemperatureF32 calls the Rust C library; units and input rules match helmholtz.BoyleTemperature.
func BoyleTemperatureF32(fluid *helmholtz.Fluid[float32], tLo, tHi float32) (float32, error) {
	return scalar(call(11, packFluid(fluid), tLo, tHi))
}

// FlashPtF32 calls the Rust C library; units and input rules match helmholtz.FlashPt.
func FlashPtF32(fluid *helmholtz.Fluid[float32], p, t float32) (helmholtz.PtFlash[float32], error) {
	v, e := call(12, packFluid(fluid), p, t)
	return helmholtz.PtFlash[float32]{Rho: v[0], Phase: helmholtz.FlashPhase(v[1]), State: stateValue(v[2:])}, e
}

// AncillaryPressureF32 calls the Rust C library; units and input rules match helmholtz.AncillaryPressure.
func AncillaryPressureF32(terms []helmholtz.AncillaryTerm[float32], tCrit, pCrit, t float32) (float32, error) {
	return scalar(call(13, packAncillary(terms), tCrit, pCrit, t))
}

// AncillaryLiquidDensityF32 calls the Rust C library; units and input rules match helmholtz.AncillaryLiquidDensity.
func AncillaryLiquidDensityF32(terms []helmholtz.AncillaryTerm[float32], tCrit, rhoCrit, t float32) (float32, error) {
	return scalar(call(14, packAncillary(terms), tCrit, rhoCrit, t))
}

// AncillaryVaporDensityF32 calls the Rust C library; units and input rules match helmholtz.AncillaryVaporDensity.
func AncillaryVaporDensityF32(terms []helmholtz.AncillaryTerm[float32], tCrit, rhoCrit, t float32) (float32, error) {
	return scalar(call(15, packAncillary(terms), tCrit, rhoCrit, t))
}
