#' Check a C result and return its values, or stop with an R error.
#' @noRd
rm_unwrap <- function(res) {
  if (res$code != 0L) {
    kind <- .Call(C_kind, res$code)
    # The uncertainty kinds of the C library: 7 and 8 reject an input, 9 is a lost value.
    low <- bitwAnd(res$code, 255L)
    if (low %in% c(7L, 8L)) kind <- "invalid_input"
    if (low == 9L) kind <- "no_value"
    msg <- paste0("ricemathhelmholtz: ", kind)
    if (nzchar(res$field)) msg <- paste0(msg, " in ", res$field)
    if (nzchar(res$reason)) msg <- paste0(msg, ": ", res$reason)
    stop(structure(
      class = c(paste0("ricemath_", kind), "ricemath_error", "error", "condition"),
      list(message = msg, call = NULL, code = res$code, field = res$field, reason = res$reason)
    ))
  }
  res$values
}

rm_nums <- function(...) {
  x <- c(...)
  if (!is.numeric(x) || anyNA(x)) stop("inputs must be numbers", call. = FALSE)
  as.double(x)
}

rm_pairs <- function(terms) {
  if (is.null(terms) || length(terms) == 0L) return(NULL)
  m <- as.matrix(terms)
  storage.mode(m) <- "double"
  m
}

rm_cols <- c("a", "a_d", "a_t", "a_dd", "a_dt", "a_tt")

rm_derivs <- function(values) stats::setNames(values, rm_cols)

#' @export
rm_version <- function() .Call(C_version)

#' @export
rm_alpha0 <- function(ideal, delta, tau) {
  ideal$power <- rm_pairs(ideal$power)
  ideal$planck <- rm_pairs(ideal$planck)
  rm_derivs(rm_unwrap(.Call(C_sum, 0L, ideal, rm_nums(delta, tau))))
}

#' @export
rm_alphar <- function(residual, delta, tau) {
  for (k in c("power", "gauss", "nonanalytic")) {
    if (!is.null(residual[[k]]) && length(residual[[k]]) > 0L) {
      residual[[k]] <- as.matrix(residual[[k]])
      storage.mode(residual[[k]]) <- "double"
    } else {
      residual[k] <- list(NULL)
    }
  }
  rm_derivs(rm_unwrap(.Call(C_sum, 1L, residual, rm_nums(delta, tau))))
}

rm_anc <- function(id, terms, ...) {
  # Plain fast path: no object and no list among the arguments, so the call is exactly as before.
  for (x in list(...)) {
    if (is.object(x) || is.list(x)) return(rm_anc_uncertain(id, terms, list(...), parent.frame(2L)))
  }
  rm_unwrap(.Call(C_ancillary, id, rm_pairs(terms), rm_nums(...)))
}

#' @export
rm_ancillary_pressure <- function(terms, t_crit, p_crit, t) rm_anc(0L, terms, t_crit, p_crit, t)
#' @export
rm_ancillary_liquid_density <- function(terms, t_crit, rho_crit, t) rm_anc(1L, terms, t_crit, rho_crit, t)
#' @export
rm_ancillary_vapor_density <- function(terms, t_crit, rho_crit, t) rm_anc(2L, terms, t_crit, rho_crit, t)
#' @export
rm_ancillary_pressure_dt <- function(terms, t_crit, p_crit, t) rm_anc(3L, terms, t_crit, p_crit, t)
#' @export
rm_ancillary_liquid_density_dt <- function(terms, t_crit, rho_crit, t) rm_anc(4L, terms, t_crit, rho_crit, t)
#' @export
rm_ancillary_vapor_density_dt <- function(terms, t_crit, rho_crit, t) rm_anc(5L, terms, t_crit, rho_crit, t)
#' @export
rm_surface_tension <- function(terms, t_crit, t) rm_anc(6L, terms, t_crit, t)
#' @export
rm_surface_tension_dt <- function(terms, t_crit, t) rm_anc(7L, terms, t_crit, t)

rm_fluid <- function(fluid) {
  fluid$ideal$power <- rm_pairs(fluid$ideal$power)
  fluid$ideal$planck <- rm_pairs(fluid$ideal$planck)
  for (k in c("power", "gauss", "nonanalytic")) {
    if (!is.null(fluid$residual[[k]]) && length(fluid$residual[[k]]) > 0L) {
      fluid$residual[[k]] <- as.matrix(fluid$residual[[k]])
      storage.mode(fluid$residual[[k]]) <- "double"
    } else {
      fluid$residual[k] <- list(NULL)
    }
  }
  fluid
}

rm_fs <- function(id, fluid, ...) rm_unwrap(.Call(C_fluid_scalar, id, rm_fluid(fluid), rm_nums(...)))
rm_fv <- function(id, fluid, ...) rm_unwrap(.Call(C_fluid_vector, id, rm_fluid(fluid), rm_nums(...)))

state_names <- c("p", "z", "u", "h", "s", "a", "g", "cv", "cp", "w", "dp_drho", "dp_dt", "ln_phi")

#' @export
rm_state <- function(fluid, t, rho) stats::setNames(rm_fv(0L, fluid, t, rho), state_names)

#' @export
rm_state_derived <- function(fluid, t, rho) {
  stats::setNames(rm_fv(1L, fluid, t, rho),
                  c("kappa_t", "alpha_p", "mu_jt", "kappa_s", "gamma", "kappa_isentropic"))
}

#' @export
rm_density_pt <- function(fluid, p, t, phase = 2L) rm_fs(5L, fluid, p, t, phase)

#' @export
rm_flash_pt <- function(fluid, p, t) {
  v <- rm_fv(2L, fluid, p, t)
  c(list(phase = c("liquid", "vapor", "supercritical")[v[1] + 1], rho = v[2]),
    as.list(stats::setNames(v[3:15], state_names)))
}

#' @export
rm_saturation_t <- function(fluid, t, rho_l0, vapor_start) {
  stats::setNames(rm_fv(3L, fluid, t, rho_l0, vapor_start), c("p", "rho_l", "rho_v", "iterations"))
}

#' @export
rm_saturation_p <- function(fluid, p, t0, rho_l0, vapor_start) {
  stats::setNames(rm_fv(4L, fluid, p, t0, rho_l0, vapor_start), c("t", "rho_l", "rho_v", "iterations"))
}

#' @export
rm_spinodal_densities <- function(fluid, t) stats::setNames(rm_fv(5L, fluid, t), c("rho_v", "rho_l"))

#' @export
rm_critical_point <- function(fluid, t0, rho0) {
  stats::setNames(rm_fv(6L, fluid, t0, rho0), c("t", "rho", "p", "iterations"))
}

#' @export
rm_virial_b <- function(fluid, t) rm_fs(0L, fluid, t)
#' @export
rm_virial_c <- function(fluid, t) rm_fs(1L, fluid, t)
#' @export
rm_virial_b_dt <- function(fluid, t) rm_fs(2L, fluid, t)
#' @export
rm_joule_thomson_zero_density <- function(fluid, t) rm_fs(3L, fluid, t)
#' @export
rm_boyle_temperature <- function(fluid, t_lo, t_hi) rm_fs(4L, fluid, t_lo, t_hi)

#' @export
rm_joule_thomson_inversion_zero_density <- function(fluid, t_lo, t_hi) rm_fs(6L, fluid, t_lo, t_hi)

#' @export
rm_saturation_t_from_spinodal <- function(fluid, t) {
  stats::setNames(rm_fv(7L, fluid, t), c("p", "rho_l", "rho_v", "iterations"))
}
sat_names <- c("p", "rho_l", "rho_v", "iterations")
vap_names <- c(sat_names, "dh", "ds", "dp_dt")
#' @export
rm_vaporization <- function(fluid, t, rho_l0, rho_v0) stats::setNames(rm_fv(8L, fluid, t, rho_l0, rho_v0), vap_names)
#' @export
rm_saturation_slopes <- function(fluid, t, liquid0, vapor0) {
  stats::setNames(rm_fv(9L, fluid, t, liquid0, vapor0),
    c(paste0("vap_", c("sat_p", "sat_rho_l", "sat_rho_v", "sat_iterations", "dh", "ds", "dp_dt")),
      "drho_l_dt", "drho_v_dt", "dh_l_dt", "dh_v_dt", "c_sat_l", "c_sat_v"))
}
#' @export
rm_flash_ph <- function(fluid, p, h, t_lo, t_hi) stats::setNames(rm_fv(10L, fluid, p, h, t_lo, t_hi), c("t", "rho", "quality"))
#' @export
rm_flash_ps <- function(fluid, p, s, t_lo, t_hi) stats::setNames(rm_fv(11L, fluid, p, s, t_lo, t_hi), c("t", "rho", "quality"))
qf_names <- c("t", "p", "rho_l", "rho_v", "rho", "u", "h", "s")
#' @export
rm_flash_tq <- function(fluid, t, quality, rho_l0, vapor_start) {
  stats::setNames(rm_fv(12L, fluid, t, quality, rho_l0, vapor_start), qf_names)
}
#' @export
rm_flash_pq <- function(fluid, p, quality, t0, rho_l0, vapor_start) {
  stats::setNames(rm_fv(13L, fluid, p, quality, t0, rho_l0, vapor_start), qf_names)
}
#' @export
rm_flash_trho <- function(fluid, t, rho, rho_l0, vapor_start) {
  v <- rm_fv(14L, fluid, t, rho, rho_l0, vapor_start)
  c(list(phase = if (v[1] == 0) "single" else "two_phase", quality = if (v[1] == 0) NaN else v[2]),
    as.list(stats::setNames(v[3:15], paste0("state_", state_names))),
    as.list(stats::setNames(v[16:23], paste0("flash_", qf_names))))
}

rm_water <- function(id, ...) rm_unwrap(.Call(C_water, id, rm_nums(...)))
rm_ice <- c(Ih = 0L, III = 1L, V = 2L, VI = 3L, VII = 4L)
rm_ice_code <- function(ice) {
  code <- if (is.character(ice) && length(ice) == 1L) unname(rm_ice[ice]) else ice
  if (length(code) != 1L || is.na(code)) stop("ice must be one of Ih, III, V, VI, VII", call. = FALSE)
  code
}

#' Water viscosity in Pa s (IAPWS R12-08); t in K, rho in kg/m^3.
#' @export
rm_water_viscosity <- function(t, rho) rm_water(0L, t, rho)
#' @export
rm_water_viscosity_enhanced <- function(t, rho, drho_dp, drho_dp_ref) rm_water(1L, t, rho, drho_dp, drho_dp_ref)
#' @export
rm_water_conductivity <- function(t, rho) rm_water(2L, t, rho)
#' @param critical a named list: cp, cv, viscosity, drho_dp, drho_dp_ref
#' @export
rm_water_conductivity_enhanced <- function(t, rho, critical) {
  rm_water(3L, t, rho, critical$cp, critical$cv, critical$viscosity, critical$drho_dp, critical$drho_dp_ref)
}
#' Melting pressure in Pa of an ice form (Ih, III, V, VI, VII) at t in K.
#' @export
rm_melting_pressure <- function(ice, t) rm_water(4L, rm_ice_code(ice), t)
#' @export
rm_melting_range <- function(ice) stats::setNames(rm_water(5L, rm_ice_code(ice)), c("lo", "hi"))
#' @export
rm_sublimation_pressure <- function(t) rm_water(6L, t)
