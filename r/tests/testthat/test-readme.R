# The example of r/README.md prints the output that the page shows.
test_that("the README example prints its output", {
  gate <- rz(pi / 2)
  cnot <- controlled(matrix(c(0, 1, 1, 0), 2, 2))
  out <- capture.output({
    print(round(gate, 4))
    print(cnot_count(cnot))
  })
  expect_equal(out, c(
    "               [,1]           [,2]",
    "[1,] 0.7071-0.7071i 0.0000+0.0000i",
    "[2,] 0.0000+0.0000i 0.7071+0.7071i",
    "[1] 1"
  ))
})
