# Runs the ```r example blocks of r/README.md in order, in one new environment.
# Shell install blocks (```sh) and printed output (```text) are not run. A missing page or a
# page with no R example fails. Each block is run in the same environment, so a later block may
# use a name that an earlier block made.
test_that("the R examples of r/README.md run in order", {
  page <- testthat::test_path("..", "..", "README.md")
  expect_true(file.exists(page), info = "r/README.md is missing")
  skip_without_library()
  lines <- readLines(page, warn = FALSE)
  opens <- grep("^```r\\s*$", lines)
  closes <- grep("^```\\s*$", lines)
  expect_gt(length(opens), 0, label = "R examples in r/README.md")
  blocks <- lapply(opens, function(s) {
    e <- closes[closes > s][1]
    expect_false(is.na(e), info = paste("unclosed R block at line", s))
    lines[(s + 1):(e - 1)]
  })
  env <- new.env(parent = globalenv())
  for (i in seq_along(blocks)) {
    err <- tryCatch({
      invisible(capture.output(for (e in parse(text = blocks[[i]])) eval(e, env)))
      NULL
    }, error = function(e) conditionMessage(e))
    expect_null(err, info = paste0("R example block ", i, " of r/README.md stops: ", err))
  }
})
