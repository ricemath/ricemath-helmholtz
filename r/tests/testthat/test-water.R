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
