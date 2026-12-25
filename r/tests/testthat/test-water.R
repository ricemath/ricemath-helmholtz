# Reference rows of tests/data (read in place) against the water and melting functions.
data_dir <- normalizePath(file.path("..", "..", "..", "tests", "data"), mustWork = TRUE)
rows <- function(name) {
  lines <- readLines(file.path(data_dir, name))
  lines <- lines[nzchar(lines) & !startsWith(lines, "#")]
  utils::read.delim(text = lines, sep = "\t", stringsAsFactors = FALSE, colClasses = "character")
}

test_that("viscosity rows match the reference", {
  for (r in split(rows("water_viscosity.tsv"), seq_len(nrow(rows("water_viscosity.tsv"))))) {
    t <- as.numeric(r$t); rho <- as.numeric(r$rho)
    got <- if (r$function. == "water_viscosity") rm_water_viscosity(t, rho)
           else rm_water_viscosity_enhanced(t, rho, as.numeric(r$drho_dp), as.numeric(r$drho_dp_ref))
    expect_equal(got, as.numeric(r$o), tolerance = as.numeric(r$rel64))
  }
})

test_that("conductivity rows match the reference", {
  d <- rows("water_conductivity.tsv")
  for (i in seq_len(nrow(d))) {
    r <- d[i, ]
    t <- as.numeric(r$t); rho <- as.numeric(r$rho)
    crit <- lapply(r[c("cp", "cv", "viscosity", "drho_dp", "drho_dp_ref")], as.numeric)
    got <- if (r$function. == "water_conductivity") rm_water_conductivity(t, rho)
           else rm_water_conductivity_enhanced(t, rho, crit)
    expect_equal(got, as.numeric(r$o), tolerance = as.numeric(r$rel64))
  }
})

test_that("melting and sublimation rows match the reference", {
  d <- rows("water_melting.tsv")
  for (i in seq_len(nrow(d))) {
    r <- d[i, ]
    if (r$error != "-") next
    want <- as.numeric(r$o)
    got <- switch(r$function.,
      melting_range = rm_melting_range(r$ice)[[as.integer(r$t) + 1L]],
      melting_pressure = rm_melting_pressure(r$ice, as.numeric(r$t)),
      rm_sublimation_pressure(as.numeric(r$t)))
    expect_equal(got, want, tolerance = 1e-9)
  }
})

test_that("an invalid input is an R error", {
  expect_error(rm_melting_pressure("Ih", 250.165), class = "ricemath_invalid_input")
  expect_error(rm_melting_pressure("IX", 250), "ice must be")
  expect_error(rm_water_viscosity(-1, 998), class = "ricemath_error")
})

# Uncertain t for the water, melting and sublimation functions. The class is the small S3 class of
# test-uncertain.R (nominal, std_dev, covariance accessors), defined here again so the file runs alone.
if (!exists("unc", mode = "function")) {
  unc <- function(nominal, sens) structure(list(nom = nominal, sens = sens), class = "uncertain")
  nominal <- function(x) x$nom
  std_dev <- function(x) sqrt(sum(x$sens^2))
  Ops.uncertain <- function(e1, e2) {
    num <- function(x) if (inherits(x, "uncertain")) x$nom else x
    sen <- function(x) if (inherits(x, "uncertain")) x$sens else c()
    v <- get(.Generic)(num(e1), num(e2))
    s <- switch(.Generic, "+" = c(sen(e1), sen(e2)), "*" = if (inherits(e1, "uncertain")) sen(e1) * num(e2) else sen(e2) * num(e1), stop("operator not needed"))
    unc(v, s)
  }
  registerS3method("Ops", "uncertain", Ops.uncertain)
}

test_that("R uncertain water calls: plain bits, slope against a central difference, reference rows", {
  cases <- list(
    list(function(t) rm_water_viscosity(t, 998), 298.15),
    list(function(t) rm_water_viscosity_enhanced(t, 322, 0.001, 0.00001), 647.35),
    list(function(t) rm_water_conductivity(t, 998), 298.15),
    list(function(t) rm_water_conductivity_enhanced(t, 998, list(cp = 4200, cv = 4000, viscosity = 0.001,
                                                                  drho_dp = 0, drho_dp_ref = 0)), 298.15))
  for (case in cases) {
    f <- case[[1]]
    t0 <- case[[2]]
    r <- f(unc(t0, c(a = 0.5)))
    expect_s3_class(r, "uncertain")
    expect_identical(nominal(r), f(t0))
    h <- 1e-4
    slope <- (f(t0 + h) - f(t0 - h)) / (2 * h)
    expect_equal(std_dev(r), abs(slope) * 0.5, tolerance = 1e-5)
    expect_identical(std_dev(f(unc(t0, c(a = 0)))), 0)
  }
  d <- utils::read.delim(test_path("..", "..", "..", "tests", "data", "uncertain_reference.tsv"),
                         header = FALSE, sep = "\t", stringsAsFactors = FALSE, colClasses = "character")
  d <- d[d[[1]] == "wat", , drop = FALSE]
  expect_equal(nrow(d), 36)
  for (i in seq_len(nrow(d))) {
    name <- d[i, 2]
    t <- as.double(d[i, 3])
    u <- as.double(d[i, 4])
    f <- if (startsWith(name, "melting_pressure_")) {
      ice <- sub("melting_pressure_", "", name)
      function(x) rm_melting_pressure(ice, x)
    } else rm_sublimation_pressure
    r <- f(unc(t, c(a = u)))
    expect_identical(nominal(r), f(t))
    expect_equal(std_dev(r), abs(as.double(d[i, 5])) * u, tolerance = 1e-9)
  }
})

test_that("an invalid input to an uncertain water call is an R error", {
  expect_error(rm_water_viscosity(unc(298.15, c(a = 0.5)), -1), class = "ricemath_invalid_input")
  expect_error(rm_sublimation_pressure(unc(300, c(a = 0.5))), class = "ricemath_invalid_input")
  expect_error(rm_melting_pressure("Ih", unc(260, c(a = -1))), class = "ricemath_error")
  expect_error(rm_water_viscosity(unc(298.15, c(a = 0.5)), unc(998, c(a = 1))), "only t")
})

test_that("coverage: every function of the C header is exported by the R package", {
  header <- readLines(file.path(data_dir, "..", "..", "capi", "include", "ricemath_helmholtz.h"))
  hits <- regmatches(header, regexpr("rm_helmholtz_[a-z0-9_]+\\(", header))
  names <- sub("\\($", "", sub("^rm_helmholtz_", "", hits))
  names <- unique(names[!endsWith(names, "_f32")])
  # error_kind and error_kind_name: errors are R conditions with a class; version: rm_version.
  names[names == "version"] <- "version"
  skip <- c("error_kind", "error_kind_name")
  missing <- setdiff(names, skip)
  missing <- missing[!vapply(paste0("rm_", missing), function(n) n %in% getNamespaceExports("ricemathhelmholtz"), NA)]
  expect_identical(missing, character(), info = paste("not exported:", paste(missing, collapse = ", ")))
})
