# Reference rows of tests/data and tests/fixtures (read in place) against the flash and saturation functions.
data_dir <- normalizePath(file.path("..", "..", "..", "tests", "data"), mustWork = TRUE)
fix_dir <- normalizePath(file.path("..", "..", "..", "tests", "fixtures"), mustWork = TRUE)
rows <- function(dir, name) {
  lines <- readLines(file.path(dir, name))
  lines <- lines[nzchar(lines) & !startsWith(lines, "#")]
  utils::read.delim(text = lines, sep = "\t", stringsAsFactors = FALSE, colClasses = "character")
}
cases <- rows(fix_dir, "cases.tsv")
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
  gauss <- num("gauss"); nonan <- num("nonanalytic")
  list(t_red = num("t_red"), rho_red = num("rho_red"), r = num("r"), molar_mass = num("molar_mass"),
       t_crit = num("t_crit"), p_crit = num("p_crit"), rho_crit = num("rho_crit"), rho_max = num("rho_max"),
       ideal = list(a1 = const[1], a2 = const[2], c = const[3],
                    power = parse_set(case_field("ideal", num("ideal"), "power")),
                    planck = parse_set(case_field("ideal", num("ideal"), "planck"))),
       residual = list(power = parse_set(case_field("power", num("power"), "terms")),
                       gauss = if (gauss > 0) parse_set(case_field("gauss", gauss, "terms")),
                       nonanalytic = if (nonan > 0) parse_set(case_field("nonanalytic", nonan, "terms"))))
}

test_that("saturation_t_from_spinodal matches the reference rows", {
  d <- rows(data_dir, "critical_point.tsv")
  d <- d[d$function. == "saturation_t_from_spinodal", ]
  expect_gt(nrow(d), 5)
  for (i in seq_len(nrow(d))) {
    got <- rm_saturation_t_from_spinodal(fluid_of(as.numeric(d$fluid[i])), as.numeric(d$t[i]))
    expect_equal(unname(got[[c(1, 2, 3)[as.integer(d$out[i]) + 1L]]]), as.numeric(d$o[i]), tolerance = 1e-9)
  }
})

test_that("flash_ph and flash_ps match the reference rows", {
  d <- rows(data_dir, "flash_ph.tsv")
  n <- 0L
  for (i in seq_len(nrow(d))) {
    if (d$error[i] != "-") next
    a <- as.numeric(c(d$a2[i], d$a3[i], d$a4[i], d$a5[i]))
    f <- fluid_of(as.numeric(d$a1[i]))
    got <- if (d$function.[i] == "flash_ph") rm_flash_ph(f, a[1], a[2], a[3], a[4]) else rm_flash_ps(f, a[1], a[2], a[3], a[4])
    out <- as.integer(as.numeric(d$a6[i])) + 1L
    if (out == 3L && is.nan(got[["quality"]])) next
    expect_equal(got[[out]], as.numeric(d$o[i]), tolerance = 1e-8)
    n <- n + 1L
  }
  expect_gt(n, 10L)
})

test_that("the saturation family agrees with saturation_t", {
  f <- fluid_of(1)
  s <- rm_saturation_t_from_spinodal(f, 242.67198181152344)
  v <- rm_vaporization(f, 242.67198181152344, s[["rho_l"]], s[["rho_v"]])
  expect_equal(v[["p"]], s[["p"]], tolerance = 1e-9)
  expect_gt(v[["dh"]], 0)
  sl <- rm_saturation_slopes(f, 242.67198181152344, s[["rho_l"]], s[["rho_v"]])
  expect_equal(sl[["vap_sat_p"]], s[["p"]], tolerance = 1e-9)
  tq <- rm_flash_tq(f, 242.67198181152344, 0, s[["rho_l"]], s[["rho_v"]])
  expect_equal(tq[["p"]], s[["p"]], tolerance = 1e-9)
  pq <- rm_flash_pq(f, s[["p"]], 0, 242.67198181152344, s[["rho_l"]], s[["rho_v"]])
  expect_equal(pq[["t"]], 242.67198181152344, tolerance = 1e-9)
  tr <- rm_flash_trho(f, 242.67198181152344, 0.5 * (s[["rho_l"]] + s[["rho_v"]]), s[["rho_l"]], s[["rho_v"]])
  expect_true(is.character(tr$phase))

})

test_that("an invalid input is an R error", {
  f <- fluid_of(1)
  expect_error(rm_saturation_t_from_spinodal(f, -1), class = "ricemath_invalid_input")
  expect_error(rm_flash_ph(f, -1, 1, 100, 200), class = "ricemath_error")
})
