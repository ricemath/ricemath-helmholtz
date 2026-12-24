/* Optional uncertainty API of ricemath_helmholtz. It includes the plain header, which is unchanged.
 * A plain caller never needs this file.
 *
 * Frozen layouts, shared with every library of the family (each type has its own guard, and the
 * guard name is defined inside it, so two headers can define the same type in either order):
 *   rm_measured         { double value, std_dev; }                 16 bytes, offsets 0, 8
 *   rm_measured_out     { double value, std_dev; int32_t note; }   24 bytes, offsets 0, 8, 16
 *   rm_measured_f32     { float value, std_dev; }                  8 bytes, offsets 0, 4
 *   rm_measured_out_f32 { float value, std_dev; int32_t note; }    12 bytes, offsets 0, 4, 8
 * rm_helmholtz_water_conductivity_critical_u (and _f32_u) holds the five critical fields as
 * rm_measured (cp, cv, viscosity, drho_dp, drho_dp_ref), as the plain structure holds reals.
 *
 * Measured calls rm_helmholtz_<name>_u (double) and rm_helmholtz_<name>_f32_u (float): the plain
 * argument order, each measured input (t, rho, ...) passed as one rm_measured by value, one
 * rm_measured_out pointer in place of the plain out, then detail last. The terms, t_crit, p_crit,
 * rho_crit and ice arguments stay exact. Callers must inspect out->note after a 0 return.
 * The value has the bits of the plain call; all-exact inputs give std_dev 0. The lower-level
 * _propagate form below takes the arrays instead. The input arrays of a call are the plain
 * arrays `value` and `std_dev` with one entry per measured input, in the order of the list below.
 *
 * note: 0 is nothing to report; else kind + 256 * (input position + 1). Kind 1 near_limit, kind 2
 * unavailable (value and std_dev are NaN); a kind alone is a seam with no named input. A call
 * with a note returns status 0. rm_helmholtz_note_text(note) gives a static text; do not free it.
 *
 * Every _propagate export: plain exact arguments, then
 *   value, std_dev      one entry per measured input
 *   correlation         NULL (identity) or row-major n x n table (symmetric, diagonal 1, PSD)
 *   out                 one measured_out record (the value has the bits of the plain call)
 *   out_grad            NULL, or the full gradient, output by input, row-major (n entries here)
 *   detail              NULL or an error detail, as in the plain API
 * Status: 0, a status of the plain header, or the new kinds below. A new kind alone, or with the
 * position of the input (kind + 256 * (k + 1)) for 7. Output memory changes only when 0 returns.
 * Measured inputs: water_viscosity (t, rho); water_viscosity_enhanced (t, rho, drho_dp,
 * drho_dp_ref); water_conductivity (t, rho); water_conductivity_enhanced (t, rho, cp, cv,
 * viscosity, drho_dp, drho_dp_ref); melting_pressure, sublimation_pressure and the eight
 * ancillary functions (t). Terms, t_crit, p_crit, rho_crit and ice stay exact arguments. */
#ifndef RICEMATH_HELMHOLTZ_UNCERTAIN_H
#define RICEMATH_HELMHOLTZ_UNCERTAIN_H
#include "ricemath_helmholtz.h"
#ifdef __cplusplus
extern "C" {
#endif
#ifndef RM_MEASURED_DEFINED
#define RM_MEASURED_DEFINED
typedef struct { double value, std_dev; } rm_measured;
#endif
#ifndef RM_MEASURED_OUT_DEFINED
#define RM_MEASURED_OUT_DEFINED
typedef struct { double value, std_dev; int32_t note; } rm_measured_out;
#endif
#ifndef RM_MEASURED_F32_DEFINED
#define RM_MEASURED_F32_DEFINED
typedef struct { float value, std_dev; } rm_measured_f32;
#endif
#ifndef RM_MEASURED_OUT_F32_DEFINED
#define RM_MEASURED_OUT_F32_DEFINED
typedef struct { float value, std_dev; int32_t note; } rm_measured_out_f32;
#endif
typedef struct rm_helmholtz_water_conductivity_critical_u { rm_measured cp, cv, viscosity, drho_dp, drho_dp_ref; } rm_helmholtz_water_conductivity_critical_u;
typedef struct rm_helmholtz_water_conductivity_critical_f32_u { rm_measured_f32 cp, cv, viscosity, drho_dp, drho_dp_ref; } rm_helmholtz_water_conductivity_critical_f32_u;
#define RM_HELMHOLTZ_BAD_STD_DEV 7
#define RM_HELMHOLTZ_BAD_CORRELATION 8
#define RM_HELMHOLTZ_UNAVAILABLE 9
#define RM_HELMHOLTZ_NOTE_NEAR_LIMIT 1
#define RM_HELMHOLTZ_NOTE_UNAVAILABLE 2
const char * rm_helmholtz_note_text(int32_t note);
/* Ancillary functions: measured input t. */
int32_t rm_helmholtz_ancillary_pressure_propagate(const rm_helmholtz_ancillary_term * terms, size_t terms_len, double t_crit, double p_crit, const double * value, const double * std_dev, const double * correlation, rm_measured_out * out, double * out_grad, rm_helmholtz_error_detail * detail);
int32_t rm_helmholtz_ancillary_pressure_dt_propagate(const rm_helmholtz_ancillary_term * terms, size_t terms_len, double t_crit, double p_crit, const double * value, const double * std_dev, const double * correlation, rm_measured_out * out, double * out_grad, rm_helmholtz_error_detail * detail);
int32_t rm_helmholtz_ancillary_liquid_density_propagate(const rm_helmholtz_ancillary_term * terms, size_t terms_len, double t_crit, double rho_crit, const double * value, const double * std_dev, const double * correlation, rm_measured_out * out, double * out_grad, rm_helmholtz_error_detail * detail);
int32_t rm_helmholtz_ancillary_liquid_density_dt_propagate(const rm_helmholtz_ancillary_term * terms, size_t terms_len, double t_crit, double rho_crit, const double * value, const double * std_dev, const double * correlation, rm_measured_out * out, double * out_grad, rm_helmholtz_error_detail * detail);
int32_t rm_helmholtz_ancillary_vapor_density_propagate(const rm_helmholtz_ancillary_term * terms, size_t terms_len, double t_crit, double rho_crit, const double * value, const double * std_dev, const double * correlation, rm_measured_out * out, double * out_grad, rm_helmholtz_error_detail * detail);
int32_t rm_helmholtz_ancillary_vapor_density_dt_propagate(const rm_helmholtz_ancillary_term * terms, size_t terms_len, double t_crit, double rho_crit, const double * value, const double * std_dev, const double * correlation, rm_measured_out * out, double * out_grad, rm_helmholtz_error_detail * detail);
int32_t rm_helmholtz_surface_tension_propagate(const rm_helmholtz_ancillary_term * terms, size_t terms_len, double t_crit, const double * value, const double * std_dev, const double * correlation, rm_measured_out * out, double * out_grad, rm_helmholtz_error_detail * detail);
int32_t rm_helmholtz_surface_tension_dt_propagate(const rm_helmholtz_ancillary_term * terms, size_t terms_len, double t_crit, const double * value, const double * std_dev, const double * correlation, rm_measured_out * out, double * out_grad, rm_helmholtz_error_detail * detail);
int32_t rm_helmholtz_ancillary_pressure_propagate_f32(const rm_helmholtz_ancillary_term_f32 * terms, size_t terms_len, float t_crit, float p_crit, const float * value, const float * std_dev, const float * correlation, rm_measured_out_f32 * out, float * out_grad, rm_helmholtz_error_detail * detail);
int32_t rm_helmholtz_ancillary_pressure_dt_propagate_f32(const rm_helmholtz_ancillary_term_f32 * terms, size_t terms_len, float t_crit, float p_crit, const float * value, const float * std_dev, const float * correlation, rm_measured_out_f32 * out, float * out_grad, rm_helmholtz_error_detail * detail);
int32_t rm_helmholtz_ancillary_liquid_density_propagate_f32(const rm_helmholtz_ancillary_term_f32 * terms, size_t terms_len, float t_crit, float rho_crit, const float * value, const float * std_dev, const float * correlation, rm_measured_out_f32 * out, float * out_grad, rm_helmholtz_error_detail * detail);
int32_t rm_helmholtz_ancillary_liquid_density_dt_propagate_f32(const rm_helmholtz_ancillary_term_f32 * terms, size_t terms_len, float t_crit, float rho_crit, const float * value, const float * std_dev, const float * correlation, rm_measured_out_f32 * out, float * out_grad, rm_helmholtz_error_detail * detail);
int32_t rm_helmholtz_ancillary_vapor_density_propagate_f32(const rm_helmholtz_ancillary_term_f32 * terms, size_t terms_len, float t_crit, float rho_crit, const float * value, const float * std_dev, const float * correlation, rm_measured_out_f32 * out, float * out_grad, rm_helmholtz_error_detail * detail);
int32_t rm_helmholtz_ancillary_vapor_density_dt_propagate_f32(const rm_helmholtz_ancillary_term_f32 * terms, size_t terms_len, float t_crit, float rho_crit, const float * value, const float * std_dev, const float * correlation, rm_measured_out_f32 * out, float * out_grad, rm_helmholtz_error_detail * detail);
int32_t rm_helmholtz_surface_tension_propagate_f32(const rm_helmholtz_ancillary_term_f32 * terms, size_t terms_len, float t_crit, const float * value, const float * std_dev, const float * correlation, rm_measured_out_f32 * out, float * out_grad, rm_helmholtz_error_detail * detail);
int32_t rm_helmholtz_surface_tension_dt_propagate_f32(const rm_helmholtz_ancillary_term_f32 * terms, size_t terms_len, float t_crit, const float * value, const float * std_dev, const float * correlation, rm_measured_out_f32 * out, float * out_grad, rm_helmholtz_error_detail * detail);
/* Water functions. */
int32_t rm_helmholtz_water_viscosity_propagate(const double * value, const double * std_dev, const double * correlation, rm_measured_out * out, double * out_grad, rm_helmholtz_error_detail * detail);
int32_t rm_helmholtz_water_viscosity_enhanced_propagate(const double * value, const double * std_dev, const double * correlation, rm_measured_out * out, double * out_grad, rm_helmholtz_error_detail * detail);
int32_t rm_helmholtz_water_conductivity_propagate(const double * value, const double * std_dev, const double * correlation, rm_measured_out * out, double * out_grad, rm_helmholtz_error_detail * detail);
int32_t rm_helmholtz_water_conductivity_enhanced_propagate(const double * value, const double * std_dev, const double * correlation, rm_measured_out * out, double * out_grad, rm_helmholtz_error_detail * detail);
int32_t rm_helmholtz_sublimation_pressure_propagate(const double * value, const double * std_dev, const double * correlation, rm_measured_out * out, double * out_grad, rm_helmholtz_error_detail * detail);
int32_t rm_helmholtz_melting_pressure_propagate(int32_t ice, const double * value, const double * std_dev, const double * correlation, rm_measured_out * out, double * out_grad, rm_helmholtz_error_detail * detail);
int32_t rm_helmholtz_water_viscosity_propagate_f32(const float * value, const float * std_dev, const float * correlation, rm_measured_out_f32 * out, float * out_grad, rm_helmholtz_error_detail * detail);
int32_t rm_helmholtz_water_viscosity_enhanced_propagate_f32(const float * value, const float * std_dev, const float * correlation, rm_measured_out_f32 * out, float * out_grad, rm_helmholtz_error_detail * detail);
int32_t rm_helmholtz_water_conductivity_propagate_f32(const float * value, const float * std_dev, const float * correlation, rm_measured_out_f32 * out, float * out_grad, rm_helmholtz_error_detail * detail);
int32_t rm_helmholtz_water_conductivity_enhanced_propagate_f32(const float * value, const float * std_dev, const float * correlation, rm_measured_out_f32 * out, float * out_grad, rm_helmholtz_error_detail * detail);
int32_t rm_helmholtz_sublimation_pressure_propagate_f32(const float * value, const float * std_dev, const float * correlation, rm_measured_out_f32 * out, float * out_grad, rm_helmholtz_error_detail * detail);
int32_t rm_helmholtz_melting_pressure_propagate_f32(int32_t ice, const float * value, const float * std_dev, const float * correlation, rm_measured_out_f32 * out, float * out_grad, rm_helmholtz_error_detail * detail);
/* Measured calls, double precision. */
int32_t rm_helmholtz_ancillary_pressure_u(const rm_helmholtz_ancillary_term * terms, size_t terms_len, double t_crit, double p_crit, rm_measured t, rm_measured_out * out, rm_helmholtz_error_detail * detail);
int32_t rm_helmholtz_ancillary_pressure_dt_u(const rm_helmholtz_ancillary_term * terms, size_t terms_len, double t_crit, double p_crit, rm_measured t, rm_measured_out * out, rm_helmholtz_error_detail * detail);
int32_t rm_helmholtz_ancillary_liquid_density_u(const rm_helmholtz_ancillary_term * terms, size_t terms_len, double t_crit, double rho_crit, rm_measured t, rm_measured_out * out, rm_helmholtz_error_detail * detail);
int32_t rm_helmholtz_ancillary_liquid_density_dt_u(const rm_helmholtz_ancillary_term * terms, size_t terms_len, double t_crit, double rho_crit, rm_measured t, rm_measured_out * out, rm_helmholtz_error_detail * detail);
int32_t rm_helmholtz_ancillary_vapor_density_u(const rm_helmholtz_ancillary_term * terms, size_t terms_len, double t_crit, double rho_crit, rm_measured t, rm_measured_out * out, rm_helmholtz_error_detail * detail);
int32_t rm_helmholtz_ancillary_vapor_density_dt_u(const rm_helmholtz_ancillary_term * terms, size_t terms_len, double t_crit, double rho_crit, rm_measured t, rm_measured_out * out, rm_helmholtz_error_detail * detail);
int32_t rm_helmholtz_surface_tension_u(const rm_helmholtz_ancillary_term * terms, size_t terms_len, double t_crit, rm_measured t, rm_measured_out * out, rm_helmholtz_error_detail * detail);
int32_t rm_helmholtz_surface_tension_dt_u(const rm_helmholtz_ancillary_term * terms, size_t terms_len, double t_crit, rm_measured t, rm_measured_out * out, rm_helmholtz_error_detail * detail);
int32_t rm_helmholtz_water_viscosity_u(rm_measured t, rm_measured rho, rm_measured_out * out, rm_helmholtz_error_detail * detail);
int32_t rm_helmholtz_water_viscosity_enhanced_u(rm_measured t, rm_measured rho, rm_measured drho_dp, rm_measured drho_dp_ref, rm_measured_out * out, rm_helmholtz_error_detail * detail);
int32_t rm_helmholtz_water_conductivity_u(rm_measured t, rm_measured rho, rm_measured_out * out, rm_helmholtz_error_detail * detail);
int32_t rm_helmholtz_water_conductivity_enhanced_u(rm_measured t, rm_measured rho, const rm_helmholtz_water_conductivity_critical_u * critical, rm_measured_out * out, rm_helmholtz_error_detail * detail);
int32_t rm_helmholtz_sublimation_pressure_u(rm_measured t, rm_measured_out * out, rm_helmholtz_error_detail * detail);
int32_t rm_helmholtz_melting_pressure_u(int32_t ice, rm_measured t, rm_measured_out * out, rm_helmholtz_error_detail * detail);
/* Measured calls, single precision. */
int32_t rm_helmholtz_ancillary_pressure_f32_u(const rm_helmholtz_ancillary_term_f32 * terms, size_t terms_len, float t_crit, float p_crit, rm_measured_f32 t, rm_measured_out_f32 * out, rm_helmholtz_error_detail * detail);
int32_t rm_helmholtz_ancillary_pressure_dt_f32_u(const rm_helmholtz_ancillary_term_f32 * terms, size_t terms_len, float t_crit, float p_crit, rm_measured_f32 t, rm_measured_out_f32 * out, rm_helmholtz_error_detail * detail);
int32_t rm_helmholtz_ancillary_liquid_density_f32_u(const rm_helmholtz_ancillary_term_f32 * terms, size_t terms_len, float t_crit, float rho_crit, rm_measured_f32 t, rm_measured_out_f32 * out, rm_helmholtz_error_detail * detail);
int32_t rm_helmholtz_ancillary_liquid_density_dt_f32_u(const rm_helmholtz_ancillary_term_f32 * terms, size_t terms_len, float t_crit, float rho_crit, rm_measured_f32 t, rm_measured_out_f32 * out, rm_helmholtz_error_detail * detail);
int32_t rm_helmholtz_ancillary_vapor_density_f32_u(const rm_helmholtz_ancillary_term_f32 * terms, size_t terms_len, float t_crit, float rho_crit, rm_measured_f32 t, rm_measured_out_f32 * out, rm_helmholtz_error_detail * detail);
int32_t rm_helmholtz_ancillary_vapor_density_dt_f32_u(const rm_helmholtz_ancillary_term_f32 * terms, size_t terms_len, float t_crit, float rho_crit, rm_measured_f32 t, rm_measured_out_f32 * out, rm_helmholtz_error_detail * detail);
int32_t rm_helmholtz_surface_tension_f32_u(const rm_helmholtz_ancillary_term_f32 * terms, size_t terms_len, float t_crit, rm_measured_f32 t, rm_measured_out_f32 * out, rm_helmholtz_error_detail * detail);
int32_t rm_helmholtz_surface_tension_dt_f32_u(const rm_helmholtz_ancillary_term_f32 * terms, size_t terms_len, float t_crit, rm_measured_f32 t, rm_measured_out_f32 * out, rm_helmholtz_error_detail * detail);
int32_t rm_helmholtz_water_viscosity_f32_u(rm_measured_f32 t, rm_measured_f32 rho, rm_measured_out_f32 * out, rm_helmholtz_error_detail * detail);
int32_t rm_helmholtz_water_viscosity_enhanced_f32_u(rm_measured_f32 t, rm_measured_f32 rho, rm_measured_f32 drho_dp, rm_measured_f32 drho_dp_ref, rm_measured_out_f32 * out, rm_helmholtz_error_detail * detail);
int32_t rm_helmholtz_water_conductivity_f32_u(rm_measured_f32 t, rm_measured_f32 rho, rm_measured_out_f32 * out, rm_helmholtz_error_detail * detail);
int32_t rm_helmholtz_water_conductivity_enhanced_f32_u(rm_measured_f32 t, rm_measured_f32 rho, const rm_helmholtz_water_conductivity_critical_f32_u * critical, rm_measured_out_f32 * out, rm_helmholtz_error_detail * detail);
int32_t rm_helmholtz_sublimation_pressure_f32_u(rm_measured_f32 t, rm_measured_out_f32 * out, rm_helmholtz_error_detail * detail);
int32_t rm_helmholtz_melting_pressure_f32_u(int32_t ice, rm_measured_f32 t, rm_measured_out_f32 * out, rm_helmholtz_error_detail * detail);
#ifdef __cplusplus
}
#endif
#endif
