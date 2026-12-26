/* .Call wrappers over the RiceMath Helmholtz C library (capi/include/ricemath_helmholtz.h). */
#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>
#include <stdint.h>
#include <string.h>
#include "ricemath_helmholtz.h"
#include "ricemath_helmholtz_uncertain.h"

static SEXP list_get(SEXP list, const char *name) {
  SEXP names = Rf_getAttrib(list, R_NamesSymbol);
  if (TYPEOF(list) != VECSXP || names == R_NilValue) return R_NilValue;
  for (R_xlen_t i = 0; i < XLENGTH(list); i++)
    if (strcmp(CHAR(STRING_ELT(names, i)), name) == 0) return VECTOR_ELT(list, i);
  return R_NilValue;
}

static double num_field(SEXP list, const char *name) {
  SEXP v = list_get(list, name);
  if (v == R_NilValue || XLENGTH(v) < 1) Rf_error("field '%s' is missing", name);
  return Rf_asReal(v);
}

/* Reads a numeric matrix with ncol columns; NULL means no rows. */
static const double *mat(SEXP m, int ncol, size_t *rows, const char *name) {
  if (m == R_NilValue) { *rows = 0; return NULL; }
  if (!Rf_isReal(m) || XLENGTH(m) % ncol != 0)
    Rf_error("'%s' must be a numeric matrix with %d columns", name, ncol);
  *rows = (size_t)(XLENGTH(m) / ncol);
  return REAL(m);
}

static uint32_t to_u32(double x, const char *name) {
  if (!(x >= 0 && x <= 4294967295.0) || x != (double)(uint32_t)x)
    Rf_error("'%s' must be a whole number from 0 to 4294967295", name);
  return (uint32_t)x;
}

static rm_helmholtz_ancillary_term *pairs(SEXP m, size_t *n, const char *name) {
  const double *v = mat(m, 2, n, name);
  rm_helmholtz_ancillary_term *t = (rm_helmholtz_ancillary_term *)R_alloc(*n + 1, sizeof *t);
  for (size_t i = 0; i < *n; i++) { t[i].n = v[i]; t[i].t = v[*n + i]; }
  return t;
}

static rm_helmholtz_power_term *powers(SEXP m, size_t *n) {
  const double *v = mat(m, 5, n, "power");
  rm_helmholtz_power_term *t = (rm_helmholtz_power_term *)R_alloc(*n + 1, sizeof *t);
  for (size_t i = 0; i < *n; i++) {
    t[i].n = v[i]; t[i].d = to_u32(v[*n + i], "d"); t[i].t = v[2 * *n + i];
    t[i].l = to_u32(v[3 * *n + i], "l"); t[i].gamma = v[4 * *n + i];
  }
  return t;
}

static rm_helmholtz_gauss_term *gausses(SEXP m, size_t *n) {
  const double *v = mat(m, 7, n, "gauss");
  rm_helmholtz_gauss_term *t = (rm_helmholtz_gauss_term *)R_alloc(*n + 1, sizeof *t);
  for (size_t i = 0; i < *n; i++) {
    t[i].n = v[i]; t[i].d = to_u32(v[*n + i], "d"); t[i].t = v[2 * *n + i];
    t[i].eta = v[3 * *n + i]; t[i].beta = v[4 * *n + i];
    t[i].gamma = v[5 * *n + i]; t[i].epsilon = v[6 * *n + i];
  }
  return t;
}

static rm_helmholtz_nonanalytic_term *nonanalytics(SEXP m, size_t *n) {
  const double *v = mat(m, 8, n, "nonanalytic");
  rm_helmholtz_nonanalytic_term *t = (rm_helmholtz_nonanalytic_term *)R_alloc(*n + 1, sizeof *t);
  for (size_t i = 0; i < *n; i++) {
    t[i].n = v[i]; t[i].a = v[*n + i]; t[i].b = v[2 * *n + i]; t[i].beta = v[3 * *n + i];
    t[i].big_a = v[4 * *n + i]; t[i].big_b = v[5 * *n + i];
    t[i].big_c = v[6 * *n + i]; t[i].big_d = v[7 * *n + i];
  }
  return t;
}


static rm_helmholtz_double_exp_term *dexps(SEXP m, size_t *n) {
  const double *v = mat(m, 7, n, "double_exp");
  rm_helmholtz_double_exp_term *t = (rm_helmholtz_double_exp_term *)R_alloc(*n + 1, sizeof *t);
  for (size_t i = 0; i < *n; i++) {
    t[i].n = v[i]; t[i].d = to_u32(v[*n + i], "d"); t[i].t = v[2 * *n + i];
    t[i].ld = to_u32(v[3 * *n + i], "ld"); t[i].gd = v[4 * *n + i];
    t[i].lt = to_u32(v[5 * *n + i], "lt"); t[i].gt = v[6 * *n + i];
  }
  return t;
}

static rm_helmholtz_planck_einstein *plancks(SEXP m, size_t *n, const char *name) {
  const double *v = mat(m, 2, n, name);
  rm_helmholtz_planck_einstein *t = (rm_helmholtz_planck_einstein *)R_alloc(*n + 1, sizeof *t);
  for (size_t i = 0; i < *n; i++) { t[i].v = v[i]; t[i].theta = v[*n + i]; }
  return t;
}

static rm_helmholtz_gerg_term *gergs(SEXP m, size_t *n) {
  const double *v = mat(m, 7, n, "gerg");
  rm_helmholtz_gerg_term *t = (rm_helmholtz_gerg_term *)R_alloc(*n + 1, sizeof *t);
  for (size_t i = 0; i < *n; i++) {
    t[i].n = v[i]; t[i].d = to_u32(v[*n + i], "d"); t[i].t = v[2 * *n + i];
    t[i].eta = v[3 * *n + i]; t[i].epsilon = v[4 * *n + i];
    t[i].beta = v[5 * *n + i]; t[i].gamma = v[6 * *n + i];
  }
  return t;
}

static void build_residual(SEXP r, rm_helmholtz_residual *out) {
  memset(out, 0, sizeof *out);
  out->power = powers(list_get(r, "power"), &out->power_len);
  out->gauss = gausses(list_get(r, "gauss"), &out->gauss_len);
  out->nonanalytic = nonanalytics(list_get(r, "nonanalytic"), &out->nonanalytic_len);
}

static void build_ideal(SEXP s, rm_helmholtz_ideal *out) {
  memset(out, 0, sizeof *out);
  out->a1 = num_field(s, "a1"); out->a2 = num_field(s, "a2"); out->c = num_field(s, "c");
  size_t n = 0, p = 0;
  const double *pw = mat(list_get(s, "power"), 2, &n, "ideal$power");
  rm_helmholtz_ideal_power *pt = (rm_helmholtz_ideal_power *)R_alloc(n + 1, sizeof *pt);
  for (size_t i = 0; i < n; i++) { pt[i].n = pw[i]; pt[i].t = pw[n + i]; }
  const double *pe = mat(list_get(s, "planck"), 2, &p, "ideal$planck");
  rm_helmholtz_planck_einstein *pl = (rm_helmholtz_planck_einstein *)R_alloc(p + 1, sizeof *pl);
  for (size_t i = 0; i < p; i++) { pl[i].v = pe[i]; pl[i].theta = pe[p + i]; }
  out->power = pt; out->power_len = n; out->planck = pl; out->planck_len = p;
}

static void build_fluid(SEXP f, rm_helmholtz_fluid *out) {
  memset(out, 0, sizeof *out);
  out->t_red = num_field(f, "t_red"); out->rho_red = num_field(f, "rho_red");
  out->r = num_field(f, "r"); out->molar_mass = num_field(f, "molar_mass");
  out->t_crit = num_field(f, "t_crit"); out->p_crit = num_field(f, "p_crit");
  out->rho_crit = num_field(f, "rho_crit"); out->rho_max = num_field(f, "rho_max");
  build_ideal(list_get(f, "ideal"), &out->ideal);
  build_residual(list_get(f, "residual"), &out->residual);
}

static SEXP result(int32_t code, const double *v, int n, const rm_helmholtz_error_detail *d) {
  static const char *const nm[4] = {"code", "values", "field", "reason"};
  SEXP out = PROTECT(Rf_allocVector(VECSXP, 4));
  SEXP names = PROTECT(Rf_allocVector(STRSXP, 4));
  for (int i = 0; i < 4; i++) SET_STRING_ELT(names, i, Rf_mkChar(nm[i]));
  Rf_setAttrib(out, R_NamesSymbol, names);
  SET_VECTOR_ELT(out, 0, Rf_ScalarInteger(code));
  SEXP vals = PROTECT(Rf_allocVector(REALSXP, code == 0 ? n : 0));
  if (code == 0) memcpy(REAL(vals), v, (size_t)n * sizeof(double));
  SET_VECTOR_ELT(out, 1, vals);
  SET_VECTOR_ELT(out, 2, Rf_mkString(code == 0 ? "" : d->field));
  SET_VECTOR_ELT(out, 3, Rf_mkString(code == 0 ? "" : d->reason));
  UNPROTECT(3);
  return out;
}

static double arg(SEXP a, int i) {
  if (!Rf_isReal(a) || i >= XLENGTH(a)) Rf_error("missing numeric argument %d", i + 1);
  return REAL(a)[i];
}

SEXP C_version(void) { return Rf_mkString(rm_helmholtz_version()); }
SEXP C_kind(SEXP code) { return Rf_mkString(rm_helmholtz_error_kind_name(Rf_asInteger(code))); }

/* Sums of terms: id 0 alpha0, 1 alphar. args = (delta, tau). */
SEXP C_sum(SEXP id, SEXP subject, SEXP args) {
  rm_helmholtz_derivs d;
  rm_helmholtz_error_detail det;
  int32_t code;
  memset(&det, 0, sizeof det);
  memset(&d, 0, sizeof d);
  if (Rf_asInteger(id) == 0) {
    rm_helmholtz_ideal ideal;
    build_ideal(subject, &ideal);
    code = rm_helmholtz_alpha0(&ideal, arg(args, 0), arg(args, 1), &d, &det);
  } else {
    rm_helmholtz_residual res;
    build_residual(subject, &res);
    code = rm_helmholtz_alphar(&res, arg(args, 0), arg(args, 1), &d, &det);
  }
  return result(code, &d.a, 6, &det);
}

typedef int32_t (*anc3)(const rm_helmholtz_ancillary_term *, size_t, double, double, double, double *,
                        rm_helmholtz_error_detail *);
typedef int32_t (*anc2)(const rm_helmholtz_ancillary_term *, size_t, double, double, double *,
                        rm_helmholtz_error_detail *);

/* Ancillary equations. Ids 0 to 2 value, 3 to 5 slope (t_crit, scale, t); 6 surface tension, 7 its slope. */
SEXP C_ancillary(SEXP id, SEXP terms, SEXP args) {
  static const anc3 f3[6] = {rm_helmholtz_ancillary_pressure, rm_helmholtz_ancillary_liquid_density,
                             rm_helmholtz_ancillary_vapor_density, rm_helmholtz_ancillary_pressure_dt,
                             rm_helmholtz_ancillary_liquid_density_dt, rm_helmholtz_ancillary_vapor_density_dt};
  static const anc2 f2[2] = {rm_helmholtz_surface_tension, rm_helmholtz_surface_tension_dt};
  size_t n;
  rm_helmholtz_ancillary_term *t = pairs(terms, &n, "terms");
  rm_helmholtz_error_detail det;
  double out = 0;
  int k = Rf_asInteger(id);
  int32_t code;
  memset(&det, 0, sizeof det);
  if (k < 6) code = f3[k](t, n, arg(args, 0), arg(args, 1), arg(args, 2), &out, &det);
  else code = f2[k - 6](t, n, arg(args, 0), arg(args, 1), &out, &det);
  return result(code, &out, 1, &det);
}

typedef int32_t (*prop3)(const rm_helmholtz_ancillary_term *, size_t, double, double, const double *,
                         const double *, const double *, rm_measured_out *, double *,
                         rm_helmholtz_error_detail *);
typedef int32_t (*prop2)(const rm_helmholtz_ancillary_term *, size_t, double, const double *,
                         const double *, const double *, rm_measured_out *, double *,
                         rm_helmholtz_error_detail *);

/* Uncertain ancillary call, same ids as C_ancillary. value, std_dev and corr (NULL or n x n) describe
   the measured inputs (only t). Result values: nominal, std_dev, note, gradient. */
SEXP C_propagate(SEXP id, SEXP terms, SEXP args, SEXP value, SEXP std_dev, SEXP corr) {
  static const prop3 f3[6] = {
    rm_helmholtz_ancillary_pressure_propagate, rm_helmholtz_ancillary_liquid_density_propagate,
    rm_helmholtz_ancillary_vapor_density_propagate, rm_helmholtz_ancillary_pressure_dt_propagate,
    rm_helmholtz_ancillary_liquid_density_dt_propagate, rm_helmholtz_ancillary_vapor_density_dt_propagate};
  static const prop2 f2[2] = {rm_helmholtz_surface_tension_propagate, rm_helmholtz_surface_tension_dt_propagate};
  size_t n;
  rm_helmholtz_ancillary_term *t = pairs(terms, &n, "terms");
  rm_helmholtz_error_detail det;
  rm_measured_out out = {0, 0, 0};
  double grad = 0, v[4];
  double x = arg(value, 0), s = arg(std_dev, 0);
  const double *c = corr == R_NilValue ? NULL : REAL(corr);
  int k = Rf_asInteger(id);
  int32_t code;
  memset(&det, 0, sizeof det);
  if (k < 6) code = f3[k](t, n, arg(args, 0), arg(args, 1), &x, &s, c, &out, &grad, &det);
  else code = f2[k - 6](t, n, arg(args, 0), &x, &s, c, &out, &grad, &det);
  v[0] = out.value; v[1] = out.std_dev; v[2] = (double)out.note; v[3] = grad;
  return result(code, v, 4, &det);
}

/* Uncertain water call. Ids as in C_water: 0 water_viscosity, 1 water_viscosity_enhanced, 2 water_conductivity,
   3 water_conductivity_enhanced, 4 melting_pressure (ice in args), 6 sublimation_pressure. value and std_dev
   hold all the inputs of the plain call without the ice form (only t has a standard deviation above 0).
   Result values: nominal, std_dev, note, gradient with respect to t. */
SEXP C_water_propagate(SEXP id, SEXP args, SEXP value, SEXP std_dev) {
  rm_helmholtz_error_detail det;
  rm_measured_out out = {0, 0, 0};
  double grad[8] = {0, 0, 0, 0, 0, 0, 0, 0}, v[4];
  double x[8] = {0, 0, 0, 0, 0, 0, 0, 0}, s[8] = {0, 0, 0, 0, 0, 0, 0, 0};
  int32_t code;
  R_xlen_t n = Rf_isReal(value) ? XLENGTH(value) : 0;
  if (n > 7 || !Rf_isReal(std_dev) || XLENGTH(std_dev) != n) Rf_error("wrong number of inputs");
  for (R_xlen_t i = 0; i < n; i++) {
    x[i] = REAL(value)[i];
    s[i] = REAL(std_dev)[i];
  }
  memset(&det, 0, sizeof det);
  switch (Rf_asInteger(id)) {
    case 0: code = rm_helmholtz_water_viscosity_propagate(x, s, NULL, &out, grad, &det); break;
    case 1: code = rm_helmholtz_water_viscosity_enhanced_propagate(x, s, NULL, &out, grad, &det); break;
    case 2: code = rm_helmholtz_water_conductivity_propagate(x, s, NULL, &out, grad, &det); break;
    case 3: code = rm_helmholtz_water_conductivity_enhanced_propagate(x, s, NULL, &out, grad, &det); break;
    case 4: code = rm_helmholtz_melting_pressure_propagate((int32_t)arg(args, 0), x, s, NULL, &out, grad, &det); break;
    default: code = rm_helmholtz_sublimation_pressure_propagate(x, s, NULL, &out, grad, &det);
  }
  v[0] = out.value; v[1] = out.std_dev; v[2] = (double)out.note; v[3] = grad[0];
  return result(code, v, 4, &det);
}

SEXP C_note_text(SEXP note) {
  const char *s = rm_helmholtz_note_text(Rf_asInteger(note));
  return Rf_mkString(s ? s : "input limit or corner");
}

/* Scalar results: 0 virial_b, 1 virial_c, 2 virial_b_dt, 3 joule_thomson_zero_density,
   4 boyle_temperature (t_lo, t_hi), 5 density_pt (p, t, phase),
   6 joule_thomson_inversion_zero_density (t_lo, t_hi). */
SEXP C_fluid_scalar(SEXP id, SEXP fluid, SEXP args) {
  rm_helmholtz_fluid f;
  rm_helmholtz_error_detail det;
  double out = 0;
  int32_t code;
  build_fluid(fluid, &f);
  memset(&det, 0, sizeof det);
  switch (Rf_asInteger(id)) {
    case 0: code = rm_helmholtz_virial_b(&f, arg(args, 0), &out, &det); break;
    case 1: code = rm_helmholtz_virial_c(&f, arg(args, 0), &out, &det); break;
    case 2: code = rm_helmholtz_virial_b_dt(&f, arg(args, 0), &out, &det); break;
    case 3: code = rm_helmholtz_joule_thomson_zero_density(&f, arg(args, 0), &out, &det); break;
    case 4: code = rm_helmholtz_boyle_temperature(&f, arg(args, 0), arg(args, 1), &out, &det); break;
    case 6: code = rm_helmholtz_joule_thomson_inversion_zero_density(&f, arg(args, 0), arg(args, 1), &out, &det); break;
    default: code = rm_helmholtz_density_pt(&f, arg(args, 0), arg(args, 1), (int32_t)arg(args, 2), &out, &det);
  }
  return result(code, &out, 1, &det);
}

/* Vector results: 0 state, 1 state_derived, 2 flash_pt, 3 saturation_t, 4 saturation_p,
   5 spinodal_densities, 6 critical_point, 7 saturation_t_from_spinodal, 8 vaporization,
   9 saturation_slopes, 10 flash_ph, 11 flash_ps, 12 flash_tq, 13 flash_pq, 14 flash_trho. */
SEXP C_fluid_vector(SEXP id, SEXP fluid, SEXP args) {
  rm_helmholtz_fluid f;
  rm_helmholtz_error_detail det;
  double v[32];
  int n = 0;
  int32_t code;
  build_fluid(fluid, &f);
  memset(&det, 0, sizeof det);
  memset(v, 0, sizeof v);
  switch (Rf_asInteger(id)) {
    case 0: {
      rm_helmholtz_state_values s;
      code = rm_helmholtz_state(&f, arg(args, 0), arg(args, 1), &s, &det);
      memcpy(v, &s, sizeof s);
      n = 13;
      break;
    }
    case 1: {
      rm_helmholtz_state_derived_values s;
      code = rm_helmholtz_state_derived(&f, arg(args, 0), arg(args, 1), &s, &det);
      memcpy(v, &s, sizeof s);
      n = 6;
      break;
    }
    case 2: {
      rm_helmholtz_flash_values s;
      code = rm_helmholtz_flash_pt(&f, arg(args, 0), arg(args, 1), &s, &det);
      v[0] = s.phase;
      v[1] = s.rho;
      memcpy(v + 2, &s.state, sizeof s.state);
      n = 15;
      break;
    }
    case 3: {
      rm_helmholtz_saturation_values s;
      code = rm_helmholtz_saturation_t(&f, arg(args, 0), arg(args, 1), arg(args, 2), &s, &det);
      v[0] = s.p; v[1] = s.rho_l; v[2] = s.rho_v; v[3] = s.iterations;
      n = 4;
      break;
    }
    case 4: {
      rm_helmholtz_saturation_p_values s;
      code = rm_helmholtz_saturation_p(&f, arg(args, 0), arg(args, 1), arg(args, 2), arg(args, 3), &s, &det);
      v[0] = s.t; v[1] = s.rho_l; v[2] = s.rho_v; v[3] = s.iterations;
      n = 4;
      break;
    }
    case 5: {
      rm_helmholtz_spinodal s;
      code = rm_helmholtz_spinodal_densities(&f, arg(args, 0), &s, &det);
      v[0] = s.rho_v; v[1] = s.rho_l;
      n = 2;
      break;
    }
    case 7: {
      rm_helmholtz_saturation_values s;
      code = rm_helmholtz_saturation_t_from_spinodal(&f, arg(args, 0), &s, &det);
      v[0] = s.p; v[1] = s.rho_l; v[2] = s.rho_v; v[3] = s.iterations;
      n = 4;
      break;
    }
    case 8: {
      rm_helmholtz_vaporization_values s;
      code = rm_helmholtz_vaporization(&f, arg(args, 0), arg(args, 1), arg(args, 2), &s, &det);
      v[0] = s.sat.p; v[1] = s.sat.rho_l; v[2] = s.sat.rho_v; v[3] = s.sat.iterations;
      v[4] = s.dh; v[5] = s.ds; v[6] = s.dp_dt;
      n = 7;
      break;
    }
    case 9: {
      rm_helmholtz_saturation_slopes_values s;
      code = rm_helmholtz_saturation_slopes(&f, arg(args, 0), arg(args, 1), arg(args, 2), &s, &det);
      v[0] = s.vap.sat.p; v[1] = s.vap.sat.rho_l; v[2] = s.vap.sat.rho_v; v[3] = s.vap.sat.iterations;
      v[4] = s.vap.dh; v[5] = s.vap.ds; v[6] = s.vap.dp_dt;
      v[7] = s.drho_l_dt; v[8] = s.drho_v_dt; v[9] = s.dh_l_dt; v[10] = s.dh_v_dt;
      v[11] = s.c_sat_l; v[12] = s.c_sat_v;
      n = 13;
      break;
    }
    case 10:
    case 11: {
      rm_helmholtz_px_flash s;
      code = Rf_asInteger(id) == 10
        ? rm_helmholtz_flash_ph(&f, arg(args, 0), arg(args, 1), arg(args, 2), arg(args, 3), &s, &det)
        : rm_helmholtz_flash_ps(&f, arg(args, 0), arg(args, 1), arg(args, 2), arg(args, 3), &s, &det);
      v[0] = s.t; v[1] = s.rho; v[2] = s.quality;
      n = 3;
      break;
    }
    case 12:
    case 13: {
      rm_helmholtz_quality_flash s;
      code = Rf_asInteger(id) == 12
        ? rm_helmholtz_flash_tq(&f, arg(args, 0), arg(args, 1), arg(args, 2), arg(args, 3), &s, &det)
        : rm_helmholtz_flash_pq(&f, arg(args, 0), arg(args, 1), arg(args, 2), arg(args, 3), arg(args, 4), &s, &det);
      memcpy(v, &s, sizeof s);
      n = 8;
      break;
    }
    case 14: {
      rm_helmholtz_density_flash s;
      code = rm_helmholtz_flash_trho(&f, arg(args, 0), arg(args, 1), arg(args, 2), arg(args, 3), &s, &det);
      v[0] = s.phase; v[1] = s.quality;
      memcpy(v + 2, &s.state, sizeof s.state);
      memcpy(v + 15, &s.flash, sizeof s.flash);
      n = 23;
      break;
    }
    default: {
      rm_helmholtz_critical_point_values s;
      code = rm_helmholtz_critical_point(&f, arg(args, 0), arg(args, 1), &s, &det);
      v[0] = s.t; v[1] = s.rho; v[2] = s.p; v[3] = s.iterations;
      n = 4;
    }
  }
  return result(code, v, n, &det);
}

/* Water properties and melting curves. Ids: 0 water_viscosity (t, rho); 1 water_viscosity_enhanced
   (t, rho, drho_dp, drho_dp_ref); 2 water_conductivity (t, rho); 3 water_conductivity_enhanced
   (t, rho, cp, cv, viscosity, drho_dp, drho_dp_ref); 4 melting_pressure (ice, t); 5 melting_range (ice);
   6 sublimation_pressure (t). A failure is returned as an error record, never as a crash. */
SEXP C_water(SEXP id, SEXP args) {
  rm_helmholtz_error_detail det;
  double out[2] = {0, 0};
  int n = 1;
  int32_t code;
  memset(&det, 0, sizeof det);
  switch (Rf_asInteger(id)) {
    case 0: code = rm_helmholtz_water_viscosity(arg(args, 0), arg(args, 1), out, &det); break;
    case 1:
      code = rm_helmholtz_water_viscosity_enhanced(arg(args, 0), arg(args, 1), arg(args, 2), arg(args, 3), out, &det);
      break;
    case 2: code = rm_helmholtz_water_conductivity(arg(args, 0), arg(args, 1), out, &det); break;
    case 3: {
      rm_helmholtz_water_conductivity_critical c = {arg(args, 2), arg(args, 3), arg(args, 4), arg(args, 5),
                                                    arg(args, 6)};
      code = rm_helmholtz_water_conductivity_enhanced(arg(args, 0), arg(args, 1), &c, out, &det);
      break;
    }
    case 4: code = rm_helmholtz_melting_pressure((int32_t)arg(args, 0), arg(args, 1), out, &det); break;
    case 5: {
      rm_helmholtz_melting_range_values r = {0, 0};
      code = rm_helmholtz_melting_range((int32_t)arg(args, 0), &r, &det);
      out[0] = r.lo; out[1] = r.hi; n = 2;
      break;
    }
    default: code = rm_helmholtz_sublimation_pressure(arg(args, 0), out, &det);
  }
  return result(code, out, n, &det);
}

/* Sums of terms. Ids: 0 power_terms, 1 gauss_terms, 2 nonanalytic_terms, 3 double_exp_terms
   (a = term matrix; args = delta, tau); 4 sinh_cosh_terms (a = sinh matrix, b = cosh matrix; args = tau). */
SEXP C_terms(SEXP id, SEXP a, SEXP b, SEXP args) {
  rm_helmholtz_derivs d;
  rm_helmholtz_error_detail det;
  size_t n = 0, m = 0;
  int32_t code;
  memset(&det, 0, sizeof det);
  memset(&d, 0, sizeof d);
  switch (Rf_asInteger(id)) {
    case 0: { rm_helmholtz_power_term *t = powers(a, &n);
      code = rm_helmholtz_power_terms(t, n, arg(args, 0), arg(args, 1), &d, &det); break; }
    case 1: { rm_helmholtz_gauss_term *t = gausses(a, &n);
      code = rm_helmholtz_gauss_terms(t, n, arg(args, 0), arg(args, 1), &d, &det); break; }
    case 2: { rm_helmholtz_nonanalytic_term *t = nonanalytics(a, &n);
      code = rm_helmholtz_nonanalytic_terms(t, n, arg(args, 0), arg(args, 1), &d, &det); break; }
    case 3: { rm_helmholtz_double_exp_term *t = dexps(a, &n);
      code = rm_helmholtz_double_exp_terms(t, n, arg(args, 0), arg(args, 1), &d, &det); break; }
    default: {
      rm_helmholtz_planck_einstein *s = plancks(a, &n, "sinh");
      rm_helmholtz_planck_einstein *c = plancks(b, &m, "cosh");
      code = rm_helmholtz_sinh_cosh_terms(s, n, c, m, arg(args, 0), &d, &det);
    }
  }
  return result(code, &d.a, 6, &det);
}

/* ancillary_temperature(terms; t_crit, p_crit, t_min, p). */
SEXP C_ancillary_temperature(SEXP terms, SEXP args) {
  size_t n;
  rm_helmholtz_ancillary_term *t = pairs(terms, &n, "terms");
  rm_helmholtz_error_detail det;
  double out = 0;
  memset(&det, 0, sizeof det);
  int32_t code = rm_helmholtz_ancillary_temperature(t, n, arg(args, 0), arg(args, 1), arg(args, 2),
                                                    arg(args, 3), &out, &det);
  return result(code, &out, 1, &det);
}

/* Saturation from ancillary starts. Id 0 saturation_p_from_ancillary (pressure a, liquid b, vapor c;
   args t_min, p); id 1 saturation_t_from_ancillary (liquid a, vapor b; args t). */
SEXP C_sat_ancillary(SEXP id, SEXP fluid, SEXP a, SEXP b, SEXP c, SEXP args) {
  rm_helmholtz_fluid f;
  rm_helmholtz_error_detail det;
  size_t na, nb, nc = 0;
  double v[4] = {0, 0, 0, 0};
  int32_t code;
  build_fluid(fluid, &f);
  memset(&det, 0, sizeof det);
  rm_helmholtz_ancillary_term *ta = pairs(a, &na, "terms");
  rm_helmholtz_ancillary_term *tb = pairs(b, &nb, "terms");
  if (Rf_asInteger(id) == 0) {
    rm_helmholtz_ancillary_term *tc = pairs(c, &nc, "terms");
    rm_helmholtz_saturation_p_values s;
    code = rm_helmholtz_saturation_p_from_ancillary(&f, ta, na, tb, nb, tc, nc, arg(args, 0), arg(args, 1), &s, &det);
    v[0] = s.t; v[1] = s.rho_l; v[2] = s.rho_v; v[3] = s.iterations;
  } else {
    rm_helmholtz_saturation_values s;
    code = rm_helmholtz_saturation_t_from_ancillary(&f, ta, na, tb, nb, arg(args, 0), &s, &det);
    v[0] = s.p; v[1] = s.rho_l; v[2] = s.rho_v; v[3] = s.iterations;
  }
  return result(code, v, 4, &det);
}

/* Departure pair list: each element has f, power (5 columns) and gerg (7 columns). */
static rm_helmholtz_departure_pair *build_dpairs(SEXP list, size_t *n) {
  if (list == R_NilValue) { *n = 0; return (rm_helmholtz_departure_pair *)R_alloc(1, sizeof(rm_helmholtz_departure_pair)); }
  if (TYPEOF(list) != VECSXP) Rf_error("'pairs' must be a list");
  *n = (size_t)XLENGTH(list);
  rm_helmholtz_departure_pair *p = (rm_helmholtz_departure_pair *)R_alloc(*n + 1, sizeof *p);
  for (size_t i = 0; i < *n; i++) {
    SEXP e = VECTOR_ELT(list, (R_xlen_t)i);
    memset(&p[i], 0, sizeof p[i]);
    p[i].f = num_field(e, "f");
    p[i].power = powers(list_get(e, "power"), &p[i].power_len);
    p[i].gerg = gergs(list_get(e, "gerg"), &p[i].gerg_len);
  }
  return p;
}

static const double *xvec(SEXP x, size_t *n) {
  if (!Rf_isReal(x)) Rf_error("'x' must be a numeric vector");
  *n = (size_t)XLENGTH(x);
  return REAL(x);
}

/* Mixture functions. Ids: 0 reducing_gerg (a = pure matrix t_c, rho_c; b = pair matrix, 4 columns),
   1 reducing_lj (b has 2 columns), 2 mixture_alpha (a = component list), 3 departure (b = pair list),
   4 mixture_alpha_departure (a = component list, b = pair list). args = (t_r, rho_r, delta, tau).
   Values: id 0/1: t_r, rho_r, dt_dx (n), drho_dx (n); id 2/4: ideal (6), residual (6), ideal_dx (n),
   residual_dx (n); id 3: derivs (6), dx (n). */
SEXP C_mixture(SEXP id, SEXP x, SEXP a, SEXP b, SEXP args) {
  rm_helmholtz_error_detail det;
  size_t n, np = 0, k;
  const double *xs = xvec(x, &n);
  double *v = (double *)R_alloc(2 * n + 16, sizeof(double));
  double *d1 = (double *)R_alloc(n + 1, sizeof(double));
  double *d2 = (double *)R_alloc(n + 1, sizeof(double));
  int32_t code;
  int total;
  int kind = Rf_asInteger(id);
  memset(&det, 0, sizeof det);
  memset(v, 0, (2 * n + 16) * sizeof(double));
  memset(d1, 0, (n + 1) * sizeof(double));
  memset(d2, 0, (n + 1) * sizeof(double));
  if (kind < 2) {
    size_t m = 0;
    const double *pc = mat(a, 2, &m, "pure");
    if (m != n) Rf_error("'pure' must have one row per component");
    rm_helmholtz_pure_critical *pure = (rm_helmholtz_pure_critical *)R_alloc(m + 1, sizeof *pure);
    for (size_t i = 0; i < m; i++) { pure[i].t_c = pc[i]; pure[i].rho_c = pc[m + i]; }
    rm_helmholtz_reducing red = {0, 0};
    if (kind == 0) {
      const double *pv = mat(b, 4, &np, "pairs");
      rm_helmholtz_gerg_pair *pp = (rm_helmholtz_gerg_pair *)R_alloc(np + 1, sizeof *pp);
      for (size_t i = 0; i < np; i++) { pp[i].beta_t = pv[i]; pp[i].gamma_t = pv[np + i]; pp[i].beta_v = pv[2 * np + i]; pp[i].gamma_v = pv[3 * np + i]; }
      code = rm_helmholtz_reducing_gerg(xs, pure, m, pp, np, d1, d2, &red, &det);
    } else {
      const double *pv = mat(b, 2, &np, "pairs");
      rm_helmholtz_lj_pair *pp = (rm_helmholtz_lj_pair *)R_alloc(np + 1, sizeof *pp);
      for (size_t i = 0; i < np; i++) { pp[i].zeta_t = pv[i]; pp[i].zeta_v = pv[np + i]; }
      code = rm_helmholtz_reducing_lj(xs, pure, m, pp, np, d1, d2, &red, &det);
    }
    v[0] = red.t_r; v[1] = red.rho_r;
    for (k = 0; k < n; k++) { v[2 + k] = d1[k]; v[2 + n + k] = d2[k]; }
    total = (int)(2 + 2 * n);
  } else if (kind == 3) {
    rm_helmholtz_departure_pair *pp = build_dpairs(b, &np);
    rm_helmholtz_derivs d;
    memset(&d, 0, sizeof d);
    code = rm_helmholtz_departure(xs, n, pp, np, arg(args, 2), arg(args, 3), d1, &d, &det);
    memcpy(v, &d, sizeof d);
    for (k = 0; k < n; k++) v[6 + k] = d1[k];
    total = (int)(6 + n);
  } else {
    if (TYPEOF(a) != VECSXP || (size_t)XLENGTH(a) != n) Rf_error("'components' must be a list with one element per component");
    rm_helmholtz_component *cs = (rm_helmholtz_component *)R_alloc(n + 1, sizeof *cs);
    for (size_t i = 0; i < n; i++) {
      SEXP e = VECTOR_ELT(a, (R_xlen_t)i);
      SEXP crit = list_get(e, "critical");
      if (!Rf_isReal(crit) || XLENGTH(crit) != 2) Rf_error("'critical' must be c(t_c, rho_c)");
      memset(&cs[i], 0, sizeof cs[i]);
      cs[i].critical.t_c = REAL(crit)[0]; cs[i].critical.rho_c = REAL(crit)[1];
      build_ideal(list_get(e, "ideal"), &cs[i].ideal);
      build_residual(list_get(e, "residual"), &cs[i].residual);
    }
    rm_helmholtz_reducing red = {arg(args, 0), arg(args, 1)};
    rm_helmholtz_mixture_values mv;
    memset(&mv, 0, sizeof mv);
    if (kind == 2) {
      code = rm_helmholtz_mixture_alpha(xs, cs, n, &red, arg(args, 2), arg(args, 3), d1, d2, &mv, &det);
    } else {
      rm_helmholtz_departure_pair *pp = build_dpairs(b, &np);
      code = rm_helmholtz_mixture_alpha_departure(xs, cs, n, &red, arg(args, 2), arg(args, 3), d1, d2, &mv, pp, np, &det);
    }
    memcpy(v, &mv, sizeof mv);
    for (k = 0; k < n; k++) { v[12 + k] = d1[k]; v[12 + n + k] = d2[k]; }
    total = (int)(12 + 2 * n);
  }
  return result(code, v, total, &det);
}

static const R_CallMethodDef calls[] = {
  {"terms", (DL_FUNC)&C_terms, 4},
  {"ancillary_temperature", (DL_FUNC)&C_ancillary_temperature, 2},
  {"sat_ancillary", (DL_FUNC)&C_sat_ancillary, 6},
  {"mixture", (DL_FUNC)&C_mixture, 5},
  {"water", (DL_FUNC)&C_water, 2},
  {"water_propagate", (DL_FUNC)&C_water_propagate, 4},
  {"version", (DL_FUNC)&C_version, 0},
  {"kind", (DL_FUNC)&C_kind, 1},
  {"sum", (DL_FUNC)&C_sum, 3},
  {"ancillary", (DL_FUNC)&C_ancillary, 3},
  {"propagate", (DL_FUNC)&C_propagate, 6},
  {"note_text", (DL_FUNC)&C_note_text, 1},
  {"fluid_scalar", (DL_FUNC)&C_fluid_scalar, 3},
  {"fluid_vector", (DL_FUNC)&C_fluid_vector, 3},
  {NULL, NULL, 0}};

void R_init_ricemathhelmholtz(DllInfo *dll) {
  R_registerRoutines(dll, NULL, calls, NULL, NULL);
  R_useDynamicSymbols(dll, FALSE);
}
