gas_const <- 8.314462618

# A made-up ideal-gas fluid: no residual terms, so every result has a closed form.
ideal_gas <- function() {
  list(t_red = 1, rho_red = 1, r = gas_const, molar_mass = 0.028, t_crit = 150,
       p_crit = 5e6, rho_crit = 10000, rho_max = 40000,
       ideal = list(a1 = 0, a2 = 0, c = 2.5, power = NULL, planck = NULL),
       residual = list(power = NULL, gauss = NULL, nonanalytic = NULL))
}

test_that("version is the C library version", {
  expect_match(rm_version(), "^[0-9]+\\.[0-9]+\\.[0-9]+")
})

test_that("state, density and flash agree with the ideal gas law", {
  f <- ideal_gas()
  s <- rm_state(f, 300, 100)
  expect_equal(s[["p"]], 100 * gas_const * 300, tolerance = 1e-12)
  expect_equal(s[["z"]], 1, tolerance = 1e-12)
  expect_equal(s[["cp"]] - s[["cv"]], gas_const, tolerance = 1e-9)
  expect_equal(rm_density_pt(f, 1e5, 300), 1e5 / (gas_const * 300), tolerance = 1e-9)
  fl <- rm_flash_pt(f, 1e5, 300)
  expect_equal(fl$rho, 1e5 / (gas_const * 300), tolerance = 1e-9)
  expect_equal(fl$p, 1e5, tolerance = 1e-9)
  d <- rm_state_derived(f, 300, 100)
  expect_equal(d[["alpha_p"]], 1 / 300, tolerance = 1e-9)
})

test_that("the sums of terms of an empty residual are zero", {
  expect_equal(unname(rm_alphar(list(), 0.5, 0.8)), rep(0, 6))
  a <- rm_alpha0(ideal_gas()$ideal, 0.5, 0.8)
  expect_named(a, c("a", "a_d", "a_t", "a_dd", "a_dt", "a_tt"))
  expect_equal(a[["a_d"]], 1 / 0.5, tolerance = 1e-12)
})

test_that("one power term of the residual matches its formula", {
  term <- matrix(c(0.5, 1, 0.25, 0, 0), nrow = 1)
  a <- rm_alphar(list(power = term), 0.5, 2)
  expect_equal(a[["a"]], 0.5 * 0.5^1 * 2^0.25, tolerance = 1e-12)
  expect_equal(a[["a_d"]], 0.5 * 2^0.25, tolerance = 1e-12)
})

test_that("ancillary equations with no terms give the critical values", {
  expect_equal(rm_ancillary_pressure(NULL, 300, 1e6, 300), 1e6)
  expect_equal(rm_ancillary_liquid_density(NULL, 300, 5000, 300), 5000)
  expect_equal(rm_ancillary_vapor_density(NULL, 300, 5000, 300), 5000)
  expect_equal(rm_ancillary_pressure_dt(NULL, 300, 1e6, 280), 0)
  expect_equal(rm_ancillary_liquid_density_dt(NULL, 300, 5000, 280), 0)
  expect_equal(rm_ancillary_vapor_density_dt(NULL, 300, 5000, 280), 0)
  expect_equal(rm_surface_tension_dt(NULL, 300, 280), 0)
  expect_equal(rm_surface_tension(NULL, 300, 280), 0)
})

test_that("an ancillary term follows the sum formula", {
  terms <- cbind(n = -6, t = 1)
  value <- rm_ancillary_pressure(terms, 300, 1e6, 270)
  expect_equal(value, 1e6 * exp((300 / 270) * (-6 * (1 - 270 / 300))), tolerance = 1e-12)
})

test_that("virial and thermal functions of an ideal gas", {
  f <- ideal_gas()
  expect_equal(rm_virial_b(f, 300), 0, tolerance = 1e-12)
  expect_equal(rm_virial_c(f, 300), 0, tolerance = 1e-12)
  expect_equal(rm_virial_b_dt(f, 300), 0, tolerance = 1e-12)
  expect_true(is.finite(rm_joule_thomson_zero_density(f, 300)))
})

test_that("the vector functions return named results or R errors", {
  f <- ideal_gas()
  expect_length(rm_spinodal_densities, 2L)
  expect_error(rm_saturation_t(f, 300, 1000, 1), class = "ricemath_error")
  expect_error(rm_saturation_p(f, 1e5, 300, 1000, 1), class = "ricemath_error")
  expect_error(rm_critical_point(f, 150, 10000), class = "ricemath_error")
  expect_error(rm_boyle_temperature(f, 100, 200), class = "ricemath_error")
  expect_error(rm_spinodal_densities(f, 300), class = "ricemath_error")
})

test_that("input the C library rejects raises an R error and the process goes on", {
  f <- ideal_gas()
  err <- tryCatch(rm_state(f, -1, 100), error = function(e) e)
  expect_s3_class(err, "ricemath_error")
  expect_match(conditionMessage(err), "ricemathhelmholtz")
  expect_true(err$code > 0L)
  expect_error(rm_density_pt(f, -1, 300), class = "ricemath_error")
  expect_error(rm_alpha0(f$ideal, -1, 1), class = "ricemath_error")
  expect_error(rm_ancillary_pressure(NULL, -1, 1e6, 300), class = "ricemath_error")
  expect_error(rm_state(f, NA_real_, 1), "numbers")
  expect_error(rm_state(list(), 300, 1), "missing")
  expect_equal(rm_state(f, 300, 100)[["z"]], 1, tolerance = 1e-12)
})
