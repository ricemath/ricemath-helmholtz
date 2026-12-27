# Run every ```r example in r/README.md that is immediately followed by an output block
# and check that the printed output matches the documented output.
# All examples run in order in one new environment, as a user session would.
test_that("r/README.md examples match their documented output", {
  env <- new.env(parent = globalenv())
  readme <- normalizePath(file.path("..", "..", "README.md"), mustWork = TRUE)
  lines <- readLines(readme, warn = FALSE)
  n <- length(lines)
  i <- 1L
  checked <- 0L
  while (i <= n) {
    if (lines[i] == "```r") {
      code_start <- i + 1L
      j <- code_start
      while (j <= n && lines[j] != "```") j <- j + 1L
      code <- lines[code_start:(j - 1L)]
      k <- j + 1L
      while (k <= n && !nzchar(trimws(lines[k]))) k <- k + 1L
      if (k <= n && lines[k] == "```") {
        out_start <- k + 1L
        m <- out_start
        while (m <= n && lines[m] != "```") m <- m + 1L
        expected <- lines[out_start:(m - 1L)]
        actual <- utils::capture.output(eval(parse(text = code), envir = env))
        expect_identical(trimws(actual, which = "right"), trimws(expected, which = "right"))
        checked <- checked + 1L
        i <- m + 1L
        next
      }
      i <- j + 1L
      next
    }
    i <- i + 1L
  }
  expect_gte(checked, 29L)
})
