# Reference replays (read in place from tests/fixtures and tests/data) and invalid-input checks
# for the 13 term, ancillary-saturation and mixture functions in R.
data_dir <- normalizePath(file.path("..", "..", "..", "tests", "data"), mustWork = TRUE)
fix_dir <- normalizePath(file.path("..", "..", "..", "tests", "fixtures"), mustWork = TRUE)

read_tsv <- function(dir, name) {
  lines <- readLines(file.path(dir, name))
  lines <- lines[nzchar(lines) & !startsWith(lines, "#")]
  utils::read.delim(text = lines, sep = "\t", stringsAsFactors = FALSE, colClasses = "character")
}

cases <- read_tsv(fix_dir, "cases.tsv")
case_field <- function(kind, code, name) {
  cases[[4]][cases[[1]] == kind & as.numeric(cases[[2]]) == code & cases[[3]] == name]
}
parse_set <- function(text) {
  if (text == "-") return(NULL)
  parts <- strsplit(text, ";", fixed = TRUE)[[1]]
  do.call(rbind, lapply(parts, function(p) as.numeric(strsplit(p, ",", fixed = TRUE)[[1]])))
}
fluid_of <- function(code) {
  num <- function(n) as.numeric(case_field("fluid", code, n))
  const <- as.numeric(strsplit(case_field("ideal", num("ideal"), "const"), ",", fixed = TRUE)[[1]])
  gauss <- num("gauss")
  nonan <- num("nonanalytic")
  list(
    t_red = num("t_red"), rho_red = num("rho_red"), r = num("r"), molar_mass = num("molar_mass"),
    t_crit = num("t_crit"), p_crit = num("p_crit"), rho_crit = num("rho_crit"), rho_max = num("rho_max"),
    ideal = list(
      a1 = const[1], a2 = const[2], c = const[3],
      power = parse_set(case_field("ideal", num("ideal"), "power")),
      planck = parse_set(case_field("ideal", num("ideal"), "planck"))
    ),
    residual = list(
      power = parse_set(case_field("power", num("power"), "terms")),
      gauss = if (gauss > 0) parse_set(case_field("gauss", gauss, "terms")),
      nonanalytic = if (nonan > 0) parse_set(case_field("nonanalytic", nonan, "terms"))
    )
  )
}
ancillary_of <- function(code) parse_set(case_field("ancillary", code, "terms"))

eps <- .Machine$double.eps

test_that("power_terms, gauss_terms and nonanalytic_terms match tests/fixtures/values.tsv", {
  v <- read_tsv(fix_dir, "values.tsv")
  kinds <- list(
    list(fn = "power_terms", kind = "power", call = rm_power_terms, min_ok = 400L),
    list(fn = "gauss_terms", kind = "gauss", call = rm_gauss_terms, min_ok = 250L),
    list(fn = "nonanalytic_terms", kind = "nonanalytic", call = rm_nonanalytic_terms, min_ok = 350L)
  )
  for (spec in kinds) {
    d <- v[v$function. == spec$fn, , drop = FALSE]
    n_ok <- 0L
    n_err <- 0L
    for (i in seq_len(nrow(d))) {
      r <- d[i, ]
      terms <- parse_set(case_field(spec$kind, as.numeric(r$a1), "terms"))
      delta <- as.numeric(r$a2)
      tau <- as.numeric(r$a3)
      if (r$error == "-") {
        out <- as.integer(as.numeric(r$a4)) + 1L
        got <- unname(spec$call(terms, delta, tau)[[out]])
        o <- as.numeric(r$o)
        bound <- as.numeric(r$k) * eps * as.numeric(r$scale)
        expect_lte(abs(got - o), bound)
        n_ok <- n_ok + 1L
      } else {
        expect_error(spec$call(terms, delta, tau))
        n_err <- n_err + 1L
      }
    }
    expect_gt(n_ok, spec$min_ok)
    expect_gt(n_err, 0L)
  }
})

test_that("double_exp_terms matches tests/data/double_exp.tsv", {
  d <- read_tsv(data_dir, "double_exp.tsv")
  base_terms <- rbind(
    c(0.75, 1, -0.5, 1, 0.5, 1, 0.25),
    c(-0.25, 2, 1.25, 2, 0.25, 3, 0.5)
  )
  n_ok <- 0L
  n_err <- 0L
  for (i in seq_len(nrow(d))) {
    r <- d[i, ]
    ts <- base_terms
    if (r$t_ratio == "n") ts[1, 1] <- NaN
    else if (r$t_ratio == "d") ts[1, 2] <- 0
    else if (r$t_ratio == "ld") ts[1, 4] <- 65
    else if (r$t_ratio == "gd") ts[1, 5] <- 0
    else if (r$t_ratio == "lt") ts[1, 6] <- 0
    else if (r$t_ratio == "gt") ts[1, 7] <- 0
    sel <- switch(r$fluid,
      "1" = ts[1, , drop = FALSE],
      "2" = ts[2, , drop = FALSE],
      "3" = ts
    )
    delta <- as.numeric(r$t)
    tau <- as.numeric(r$rho_l0)
    if (r$error == "-") {
      out <- as.integer(r$out) + 1L
      got <- unname(rm_double_exp_terms(sel, delta, tau)[[out]])
      o <- as.numeric(r$o)
      bound <- as.numeric(r$k) * eps * as.numeric(r$scale)
      expect_lte(abs(got - o), bound)
      n_ok <- n_ok + 1L
    } else {
      expect_error(rm_double_exp_terms(sel, delta, tau), class = "ricemath_invalid_input")
      n_err <- n_err + 1L
    }
  }
  expect_identical(n_ok, 72L)
  expect_identical(n_err, 6L)
})

test_that("sinh_cosh_terms matches tests/data/sinh_cosh.tsv", {
  d <- read_tsv(data_dir, "sinh_cosh.tsv")
  n_ok <- 0L
  n_err <- 0L
  for (i in seq_len(nrow(d))) {
    r <- d[i, ]
    code <- r$fluid
    if (code == "2") {
      s <- rbind(c(0.5, 40.0), c(2.0, 0.25))
      cc <- rbind(c(-0.5, 0.01), c(1.25, 2.0))
    } else {
      s <- rbind(c(1.5, 0.01), c(-0.25, 2.0))
      cc <- rbind(c(0.75, 0.5), c(0.125, 40.0))
    }
    if (code == "3") s[1, 1] <- NaN
    else if (code == "4") s[1, 2] <- 0
    else if (code == "5") cc[1, 1] <- Inf
    else if (code == "6") cc[1, 2] <- -1
    else if (code == "7") s[1, 2] <- 40.0
    tau <- as.numeric(r$t)
    if (r$error == "-") {
      got <- rm_sinh_cosh_terms(s, cc, tau)
      expect_identical(unname(got[c("a_d", "a_dd", "a_dt")]), c(0, 0, 0))
      pick <- switch(r$out, "0" = "a", "1" = "a_t", "2" = "a_tt")
      o <- as.numeric(r$o)
      bound <- as.numeric(r$k) * eps * as.numeric(r$scale)
      expect_lte(abs(unname(got[[pick]]) - o), bound)
      n_ok <- n_ok + 1L
    } else {
      expect_error(rm_sinh_cosh_terms(s, cc, tau), class = "ricemath_error")
      n_err <- n_err + 1L
    }
  }
  expect_identical(n_ok, 30L)
  expect_identical(n_err, 6L)
})

test_that("ancillary_temperature and saturation_p_from_ancillary match tests/data/saturation_auto.tsv", {
  d <- read_tsv(data_dir, "saturation_auto.tsv")
  p_terms <- ancillary_of(1)
  v_terms <- ancillary_of(3)
  n_ok <- 0L
  n_err <- 0L
  for (i in seq_len(nrow(d))) {
    r <- d[i, ]
    l_terms <- ancillary_of(2)
    l_terms[, 1] <- l_terms[, 1] * as.numeric(r$liquid_factor)
    f <- fluid_of(as.numeric(r$fluid))
    p <- as.numeric(r$p)
    t_min <- as.numeric(r$t_min)
    if (r$error == "-") {
      if (r$function. == "ancillary_temperature") {
        got <- rm_ancillary_temperature(p_terms, f$t_crit, f$p_crit, t_min, p)
      } else {
        s <- rm_saturation_p_from_ancillary(f, p_terms, l_terms, v_terms, t_min, p)
        got <- unname(s[[as.integer(r$out) + 1L]])
      }
      o <- as.numeric(r$o)
      bound <- as.numeric(r$k) * eps * as.numeric(r$scale)
      expect_lte(abs(got - o), bound)
      n_ok <- n_ok + 1L
    } else {
      if (r$function. == "ancillary_temperature") {
        expect_error(rm_ancillary_temperature(p_terms, f$t_crit, f$p_crit, t_min, p), class = "ricemath_error")
      } else {
        expect_error(rm_saturation_p_from_ancillary(f, p_terms, l_terms, v_terms, t_min, p), class = "ricemath_error")
      }
      n_err <- n_err + 1L
    }
  }
  expect_identical(n_ok, 56L)
  expect_identical(n_err, 16L)
})

test_that("saturation_t_from_ancillary matches tests/data/critical_point.tsv", {
  d <- read_tsv(data_dir, "critical_point.tsv")
  d <- d[d$function. == "saturation_t_from_ancillary", , drop = FALSE]
  expect_identical(nrow(d), 18L)
  l_terms <- ancillary_of(2)
  v_terms <- ancillary_of(3)
  for (i in seq_len(nrow(d))) {
    r <- d[i, ]
    f <- fluid_of(as.numeric(r$fluid))
    got <- rm_saturation_t_from_ancillary(f, l_terms, v_terms, as.numeric(r$t))
    val <- unname(got[[as.integer(r$out) + 1L]])
    want <- as.numeric(r$o)
    expect_lt(abs(val / want - 1), 1e-9)
  }
})

# Synthetic mixture data from tests/mixture.rs
mix_cases <- list(
  binary = c(0.25, 0.75),
  ternary = c(0.25, 0.375, 0.375),
  pure = c(1.0, 0.0)
)
mix_pure <- function(n) {
  all <- rbind(c(200.0, 8000.0), c(300.0, 5000.0), c(400.0, 3000.0))
  all[seq_len(n), , drop = FALSE]
}
mix_gerg <- function(n) {
  all <- rbind(
    c(1.25, 0.875, 0.75, 1.125),
    c(0.875, 1.25, 1.5, 0.75),
    c(1.0625, 0.9375, 0.9375, 1.0625)
  )
  all[seq_len(n * (n - 1L) / 2L), , drop = FALSE]
}
mix_lj <- function(n) {
  all <- rbind(
    c(-12.5, 2^-16),
    c(8.0, -(2^-17)),
    c(4.0, 2^-18)
  )
  all[seq_len(n * (n - 1L) / 2L), , drop = FALSE]
}
mix_components <- function(n) {
  ideals <- list(
    c(0.5, -0.25, 2.5, 0.75, -0.5, 1.5, 2.0),
    c(-1.0, 0.5, 3.0, -0.25, 1.5, 0.5, 1.0),
    c(0.25, 1.0, 3.5, 0.125, 2.0, 2.0, 0.5)
  )
  res_n <- list(c(0.5, -1.25), c(-0.75, -0.5), c(0.25, -1.75))
  pc <- mix_pure(3L)
  lapply(seq_len(n), function(i) {
    a <- ideals[[i]]
    rn <- res_n[[i]]
    list(
      critical = c(pc[i, 1], pc[i, 2]),
      ideal = list(
        a1 = a[1], a2 = a[2], c = a[3],
        power = matrix(c(a[4], a[5]), nrow = 1),
        planck = matrix(c(a[6], a[7]), nrow = 1)
      ),
      residual = list(
        power = rbind(
          c(rn[1], 1, 0.5, 0, 0),
          c(rn[2], 2, 1.5, 1, 1)
        ),
        gauss = NULL,
        nonanalytic = NULL
      )
    )
  })
}
mix_dpairs <- function(n) {
  power <- rbind(
    c(0.5, 1, 0.5, 0, 0),
    c(-0.25, 2, 1.5, 1, 1),
    c(-0.125, 3, 0.75, 0, 0)
  )
  gerg <- rbind(
    c(0.375, 2, 1.25, 1.0, 0.5, 0.75, 0.5),
    c(0.625, 1, 2.0, 0.5, 0.25, 0.25, 0.75),
    c(-0.5, 3, 1.0, 1.25, 0.5, 0.5, 0.25)
  )
  all <- list(
    list(f = 0.75, power = power[1:2, , drop = FALSE], gerg = gerg[1, , drop = FALSE]),
    list(f = 1.25, power = power[1:2, , drop = FALSE], gerg = gerg[1, , drop = FALSE]),
    list(f = 1.0, power = power[3, , drop = FALSE], gerg = gerg[2:3, , drop = FALSE])
  )
  all[seq_len(n * (n - 1L) / 2L)]
}

test_that("reducing_gerg, reducing_lj and mixture_alpha match tests/data/mixture.tsv", {
  d <- read_tsv(data_dir, "mixture.tsv")
  for (cname in names(mix_cases)) {
    x <- mix_cases[[cname]]
    n <- length(x)
    # reducing_gerg and reducing_lj
    for (fn in c("reducing_gerg", "reducing_lj")) {
      got <- if (fn == "reducing_gerg") rm_reducing_gerg(x, mix_pure(n), mix_gerg(n))
             else rm_reducing_lj(x, mix_pure(n), mix_lj(n))
      sub <- d[d$function. == fn & d$case == cname, , drop = FALSE]
      expect_identical(nrow(sub), 2L + 2L * n)
      for (i in seq_len(nrow(sub))) {
        r <- sub[i, ]
        idx <- as.integer(r$index) + 1L
        val <- switch(r$out,
          t_r = got$t_r,
          rho_r = got$rho_r,
          dt_r = got$dt_dx[[idx]],
          drho_r = got$drho_dx[[idx]]
        )
        want <- as.numeric(r$o)
        expect_lte(abs(val - want), 64 * eps * max(abs(want), 1))
      }
    }
    # mixture_alpha
    red <- c(t_r = 320.0, rho_r = 5120.0)
    m <- rm_mixture_alpha(x, mix_components(n), red, 0.5, 1.25)
    sub <- d[d$function. == "mixture_alpha" & d$case == cname, , drop = FALSE]
    present <- sum(x > 0)
    expect_identical(nrow(sub), 12L + n + present)
    for (i in seq_len(nrow(sub))) {
      r <- sub[i, ]
      idx <- as.integer(r$index) + 1L
      val <- switch(r$out,
        ideal = unname(m$ideal[[idx]]),
        residual = unname(m$residual[[idx]]),
        da0 = m$ideal_dx[[idx]],
        dar = m$residual_dx[[idx]]
      )
      want <- as.numeric(r$o)
      expect_lte(abs(val - want), 64 * eps * max(abs(want), 1))
    }
    if (cname == "pure") expect_true(is.infinite(m$ideal_dx[2]) && m$ideal_dx[2] < 0)
  }
})

test_that("departure and mixture_alpha_departure match tests/data/departure.tsv", {
  lines <- readLines(file.path(data_dir, "departure.tsv"))
  lines <- lines[nzchar(lines) & !startsWith(lines, "#")]
  lines <- lines[-1L]
  expect_identical(length(lines), 6L)
  for (line in lines) {
    fields <- strsplit(line, "\t", fixed = TRUE)[[1]]
    fn <- fields[1]
    cname <- fields[2]
    want <- as.numeric(fields[-(1:2)])
    x <- mix_cases[[cname]]
    n <- length(x)
    pairs <- mix_dpairs(n)
    if (fn == "departure") {
      res <- rm_departure(x, pairs, 1.25, 0.875)
      got <- c(unname(res$departure), res$dx)
    } else {
      red <- c(t_r = 320.0, rho_r = 5120.0)
      res <- rm_mixture_alpha_departure(x, mix_components(n), red, 0.5, 1.25, pairs)
      got <- c(unname(res$residual), res$residual_dx)
    }
    expect_identical(length(got), length(want))
    for (k in seq_along(want)) {
      expect_lte(abs(got[k] - want[k]), 64 * eps * max(abs(want[k]), 1))
    }
  }
})

test_that("integer matrices and vectors work in saturation-from-ancillary and mixture calls", {
  f <- fluid_of(1)
  f$ideal$power <- matrix(c(0L, 1L), nrow = 1)
  p_terms <- ancillary_of(1)
  l_terms <- ancillary_of(2)
  v_terms <- ancillary_of(3)
  expect_true(is.numeric(rm_saturation_t_from_ancillary(f, l_terms, v_terms, 242.67198181152344)))
  l_scaled <- l_terms
  l_scaled[, 1] <- l_scaled[, 1] * 0.55506914854049683
  expect_true(is.numeric(rm_saturation_p_from_ancillary(f, p_terms, l_scaled, v_terms, 121.33599090576172, 150249.86991505206)))
  comps <- mix_components(2L)
  comps[[1]]$critical <- c(200L, 8000L)
  expect_true(is.list(rm_mixture_alpha(c(0.25, 0.75), comps, c(t_r = 320, rho_r = 5120), 0.5, 1.25)))
})

test_that("each of the 13 functions rejects an invalid input", {
  f <- fluid_of(1)
  p_terms <- ancillary_of(1)
  l_terms <- ancillary_of(2)
  v_terms <- ancillary_of(3)
  comps <- mix_components(2L)
  pairs <- mix_dpairs(2L)
  red <- c(t_r = 320.0, rho_r = 5120.0)

  expect_error(rm_power_terms(matrix(c(0.5, 0, 1, 0, 0), nrow = 1), 0.5, 1.0), class = "ricemath_invalid_input")
  expect_error(rm_gauss_terms(matrix(c(0.5, 1, 1, -1, 1, 1, 1), nrow = 1), 0.5, 1.0), class = "ricemath_invalid_input")
  expect_error(rm_nonanalytic_terms(matrix(c(0.5, 0.5, 1, 0.3, 0.3, 0.2, 30, 600), nrow = 1), 0.5, 1.0), class = "ricemath_invalid_input")
  expect_error(rm_double_exp_terms(matrix(c(0.5, 0, 1, 1, 0.5, 1, 0.25), nrow = 1), 0.5, 1.0), class = "ricemath_invalid_input")
  expect_error(rm_sinh_cosh_terms(matrix(c(1.0, 0.0), nrow = 1), NULL, 1.0), class = "ricemath_invalid_input")
  expect_error(rm_ancillary_temperature(p_terms, 400, 1e6, 500, 1e5), class = "ricemath_invalid_input")
  expect_error(rm_saturation_p_from_ancillary(f, p_terms, l_terms, v_terms, -1, 1e5), class = "ricemath_invalid_input")
  expect_error(rm_saturation_t_from_ancillary(f, l_terms, v_terms, -1), class = "ricemath_invalid_input")
  expect_error(rm_reducing_gerg(c(0.5, 0.25), mix_pure(2L), mix_gerg(2L)), class = "ricemath_invalid_input")
  expect_error(rm_reducing_gerg(c(0.5, 0.5), mix_pure(3L), mix_gerg(2L)), "pure")
  expect_error(rm_reducing_lj(c(0.5, 0.25), mix_pure(2L), mix_lj(2L)), class = "ricemath_invalid_input")
  expect_error(rm_reducing_lj(c(0.5, 0.5), mix_pure(3L), mix_lj(2L)), "pure")
  expect_error(rm_mixture_alpha(c(0.5, 0.25), comps, red, 0.5, 1.25), class = "ricemath_invalid_input")
  expect_error(rm_departure(c(0.5, 0.25), pairs, 1.25, 0.875), class = "ricemath_invalid_input")
  expect_error(rm_mixture_alpha_departure(c(0.5, 0.25), comps, red, 0.5, 1.25, pairs), class = "ricemath_invalid_input")
})
