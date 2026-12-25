# Uncertain scalar input for the ancillary and surface tension functions.
# An object of S3 class "uncertain" is recognized by its class name and by the accessors
# nominal(x), std_dev(x) and, when the class has it, covariance(x, y). The result is built with the
# arithmetic operators of the class: value + gradient * (x - nominal(x)). The propagation
# decisions (correlation check, near limit, unavailable, gradient) come from the C _propagate export.

rm_is_uncertain <- function(x) inherits(x, "uncertain")

#' Find an accessor function of the class by name, from the calling environment of the user.
#' @noRd
rm_accessor <- function(name, env, required = TRUE) {
  f <- get0(name, envir = env, mode = "function", inherits = TRUE)
  if (is.null(f) && required) {
    stop(sprintf("class uncertain needs the accessor %s()", name), call. = FALSE)
  }
  f
}

rm_fail <- function(code, field, reason) {
  rm_unwrap(list(code = code, field = field, reason = reason, values = numeric()))
}

#' Build the correlation table (row-major, n x n) of the measured inputs from the class covariance.
#' @noRd
rm_correlation <- function(items, sigma, covariance) {
  n <- length(items)
  table <- diag(1, n)
  if (!is.null(covariance)) {
    for (i in seq_len(n)) for (j in seq_len(n)) {
      if (i != j && sigma[i] != 0 && sigma[j] != 0) {
        table[i, j] <- covariance(items[[i]], items[[j]]) / (sigma[i] * sigma[j])
      }
    }
  }
  as.double(t(table))
}

#' Turn the C output (nominal, std_dev, note, gradient) into the result, a warning or an error.
#' @noRd
rm_finish <- function(vals, item, nominal) {
  note <- as.integer(vals[3L])
  kind <- bitwAnd(note, 255L)
  if (kind == 2L || is.nan(vals[1L])) {
    rm_fail(9L, "t", .Call(C_note_text, note))
  }
  if (kind == 1L) {
    text <- .Call(C_note_text, note)
    warning(structure(
      class = c("ricemath_near_limit", "ricemath_warning", "warning", "condition"),
      list(message = paste0("ricemathhelmholtz: near_limit in t: ", text), call = NULL,
           field = "t", reason = text)
    ))
  }
  vals[1L] + vals[4L] * (item - nominal)
}

rm_anc_uncertain <- function(id, terms, args, env) {
  names_ <- if (id == 6L || id == 7L) c("t_crit", "t") else c("t_crit", "scale", "t")
  if (length(args) != length(names_)) stop("wrong number of arguments", call. = FALSE)
  for (k in seq_along(args)) {
    x <- args[[k]]
    if (is.list(x) && !rm_is_uncertain(x) && any(vapply(x, rm_is_uncertain, NA))) {
      stop(sprintf("%s: an uncertain sample is not allowed in a batch array", names_[k]),
           call. = FALSE)
    }
    if (k < length(args) && rm_is_uncertain(x)) {
      stop(sprintf("%s takes no uncertainty here; only t does", names_[k]), call. = FALSE)
    }
  }
  item <- args[[length(args)]]
  if (!rm_is_uncertain(item)) stop("inputs must be numbers", call. = FALSE)
  nominal_f <- rm_accessor("nominal", env)
  std_f <- rm_accessor("std_dev", env)
  cov_f <- rm_accessor("covariance", env, required = FALSE)
  nominal <- as.double(nominal_f(item))
  sigma <- as.double(std_f(item))
  if (length(nominal) != 1L || length(sigma) != 1L) {
    stop("t must be one uncertain scalar", call. = FALSE)
  }
  if (is.na(sigma) || sigma < 0 || is.infinite(sigma)) rm_fail(7L, "std_dev", "std_dev must be finite and not negative")
  if (is.na(nominal)) rm_fail(1L, "t", "t.nominal must be a number")
  exact <- do.call(rm_nums, unname(args[-length(args)]))
  corr <- rm_correlation(list(item), sigma, cov_f)
  vals <- rm_unwrap(.Call(C_propagate, id, rm_pairs(terms), exact, nominal, sigma, corr))
  rm_finish(vals, item, nominal)
}

#' Uncertain t for the water, melting and sublimation functions. Only t has an uncertainty; the
#' other inputs are exact numbers. The result is built as in rm_anc_uncertain.
#' @noRd
rm_water_uncertain <- function(id, item, rest, ice, env) {
  if (!rm_is_uncertain(item)) stop("inputs must be numbers", call. = FALSE)
  for (x in rest) {
    if (is.object(x) || is.list(x)) {
      stop("only t takes an uncertainty here", call. = FALSE)
    }
  }
  nominal_f <- rm_accessor("nominal", env)
  std_f <- rm_accessor("std_dev", env)
  cov_f <- rm_accessor("covariance", env, required = FALSE)
  nominal <- as.double(nominal_f(item))
  sigma <- as.double(std_f(item))
  if (length(nominal) != 1L || length(sigma) != 1L) {
    stop("t must be one uncertain scalar", call. = FALSE)
  }
  if (is.na(sigma) || sigma < 0 || is.infinite(sigma)) rm_fail(7L, "std_dev", "std_dev must be finite and not negative")
  if (is.na(nominal)) rm_fail(1L, "t", "t.nominal must be a number")
  exact <- if (length(rest) == 0L) numeric() else do.call(rm_nums, unname(rest))
  values <- c(nominal, exact)
  vals <- rm_unwrap(.Call(C_water_propagate, id, rm_nums(if (is.null(ice)) 0 else ice), values,
                          c(sigma, numeric(length(values) - 1L))))
  rm_finish(vals, item, nominal)
}
