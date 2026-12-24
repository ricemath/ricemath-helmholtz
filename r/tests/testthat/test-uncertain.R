# Offline tests of the uncertain scalar call. The class below is a small compatible S3 class
# "uncertain": a nominal value and one sensitivity per independent source.

unc <- function(nominal, sens) structure(list(nom = nominal, sens = sens), class = "uncertain")
nominal <- function(x) x$nom
std_dev <- function(x) if (is.null(x$sd)) sqrt(sum(x$sens^2)) else x$sd
with_sd <- function(sd) {
  x <- unc(200, c(a = 1))
  x$sd <- sd
  x
}
covariance <- function(x, y) {
  keys <- intersect(names(x$sens), names(y$sens))
  sum(x$sens[keys] * y$sens[keys])
}
Ops.uncertain <- function(e1, e2) {
  num <- function(x) if (inherits(x, "uncertain")) x$nom else x
  sen <- function(x) if (inherits(x, "uncertain")) x$sens else c()
  a <- sen(e1)
  b <- sen(e2)
  keys <- union(names(a), names(b))
  get <- function(v, k) if (k %in% names(v)) v[[k]] else 0
  ga <- vapply(keys, function(k) get(a, k), 0)
  gb <- vapply(keys, function(k) get(b, k), 0)
  switch(.Generic,
    "+" = unc(num(e1) + num(e2), ga + gb),
    "-" = unc(num(e1) - num(e2), ga - gb),
    "*" = {
      if (inherits(e1, "uncertain") && inherits(e2, "uncertain")) stop("product not needed")
      unc(num(e1) * num(e2), if (inherits(e1, "uncertain")) ga * num(e2) else gb * num(e1))
    },
    stop("operator not needed"))
}

registerS3method("Ops", "uncertain", Ops.uncertain)

terms <- cbind(n = c(-4, 1.25, 0.75), t = c(1.5, 2.5, 1.75))
tc <- 250
xc <- 2e6

# name, function, arguments before t, plain function through the same call
cases <- list(
  ancillary_pressure = function(t) rm_ancillary_pressure(terms, tc, xc, t),
  ancillary_pressure_dt = function(t) rm_ancillary_pressure_dt(terms, tc, xc, t),
  ancillary_liquid_density = function(t) rm_ancillary_liquid_density(terms, tc, xc, t),
  ancillary_liquid_density_dt = function(t) rm_ancillary_liquid_density_dt(terms, tc, xc, t),
  ancillary_vapor_density = function(t) rm_ancillary_vapor_density(terms, tc, xc, t),
  ancillary_vapor_density_dt = function(t) rm_ancillary_vapor_density_dt(terms, tc, xc, t),
  surface_tension = function(t) rm_surface_tension(terms, tc, t),
  surface_tension_dt = function(t) rm_surface_tension_dt(terms, tc, t)
)

reference <- function() {
  rows <- utils::read.delim(test_path("..", "..", "..", "tests", "data", "uncertain_reference.tsv"),
                            header = FALSE, sep = "\t", stringsAsFactors = FALSE,
                            colClasses = "character")
  rows[rows[[1]] == "anc", , drop = FALSE]
}

test_that("R uncertain scalar calls match the reference data and plain bits", {
  ref <- reference()
  expect_equal(nrow(ref), 48)
  for (i in seq_len(nrow(ref))) {
    f <- cases[[ref[i, 2]]]
    expect_false(is.null(f))
    t <- as.double(ref[i, 3])
    u <- as.double(ref[i, 4])
    grad <- as.double(ref[i, 5])
    r <- f(unc(t, c(a = u)))
    expect_s3_class(r, "uncertain")
    expect_identical(nominal(r), f(t))
    expect_equal(std_dev(r), abs(grad) * u, tolerance = 1e-9)
  }
  exact <- cases$ancillary_pressure(unc(200, c(a = 0)))
  expect_identical(std_dev(exact), 0)
  expect_identical(nominal(exact), cases$ancillary_pressure(200))
})

test_that("R shared input correlation gives the combined derivative", {
  x <- unc(200, c(a = 0.5))
  p <- cases$ancillary_pressure(x)
  q <- cases$ancillary_pressure_dt(x)
  same <- p - cases$ancillary_pressure(x)
  expect_identical(std_dev(same), 0)
  g <- std_dev(p) / 0.5
  h <- std_dev(q) / 0.5
  d <- p - q
  expect_equal(std_dev(d), 0.5 * abs(sign(p$sens[[1]]) * g - sign(q$sens[[1]]) * h), tolerance = 1e-9)
  other <- cases$ancillary_pressure(unc(200, c(b = 0.5)))
  expect_equal(std_dev(p - other), sqrt(2) * std_dev(p), tolerance = 1e-12)
  # Through surrounding arithmetic
  expect_identical(std_dev((p + 1) * 2 - 2 * p), 0)
})

test_that("R rejected inputs name the input", {
  e <- tryCatch(cases$ancillary_pressure(with_sd(-1)), error = function(e) e)
  expect_s3_class(e, "ricemath_error")
  expect_match(conditionMessage(e), "std_dev")
  for (bad in c(Inf, NaN)) {
    e <- tryCatch(cases$ancillary_pressure(with_sd(bad)), error = function(e) e)
    expect_s3_class(e, "ricemath_error")
    expect_match(conditionMessage(e), "std_dev")
  }
  e <- tryCatch(cases$ancillary_pressure(unc(-5, c(a = 1))), error = function(e) e)
  expect_s3_class(e, "ricemath_error")
  expect_error(cases$ancillary_pressure(unc(NaN, c(a = 1))), class = "ricemath_error")
  expect_error(rm_ancillary_pressure(terms, tc, xc, list(unc(200, c(a = 1)))), "batch array")
  expect_error(rm_ancillary_pressure(terms, unc(tc, c(a = 1)), xc, 200), "only t")
  expect_error(rm_ancillary_pressure(terms, tc, xc, list(1, 2)), "numbers")
})

test_that("R limit and corner warnings keep the complete result", {
  w <- NULL
  r <- withCallingHandlers(
    cases$ancillary_pressure(unc(249.5, c(a = 0.5))),
    warning = function(cond) {
      w <<- cond
      invokeRestart("muffleWarning")
    })
  expect_s3_class(w, "ricemath_near_limit")
  expect_match(conditionMessage(w), "near_limit in t")
  expect_gt(std_dev(r), 0)
  expect_identical(nominal(r), cases$ancillary_pressure(249.5))
  expect_no_warning(cases$ancillary_pressure(unc(200, c(a = 0.5))))
})

test_that("R unavailable outputs raise the binding error", {
  finish <- get("rm_finish", asNamespace("ricemathhelmholtz"))
  e <- tryCatch(finish(c(NaN, NaN, 2, 0), unc(1, c(a = 1)), 1), error = function(e) e)
  expect_s3_class(e, "ricemath_no_value")
  expect_s3_class(e, "ricemath_error")
  expect_match(conditionMessage(e), " in t")
})

test_that("R plain calls keep their result type and errors", {
  for (f in cases) {
    v <- f(200)
    expect_type(v, "double")
    expect_length(v, 1L)
    expect_null(attributes(v))
  }
  expect_error(cases$ancillary_pressure(NA_real_), "numbers")
  expect_error(cases$ancillary_pressure("x"), "numbers")
  expect_false("pyrmathuncertain" %in% loadedNamespaces())
})
