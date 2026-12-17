# Given the C library, each group of functions gives results that the maths fixes.
near <- function(a, b, tol = 1e-12) expect_true(max(Mod(a - b)) < tol)
id2 <- diag(2) + 0i
id4 <- diag(4) + 0i

test_that("gates agree with their definitions", {
  skip_without_library()
  near(rx(0), id2)
  near(ry(0, single = TRUE), id2, 1e-6)
  near(rz(pi) %*% Conj(t(rz(pi))), id2)
  near(u3(0, 0, 0), id2)
  near(canonical_gate(0, 0, 0), id4)
  near(kron(id2, id2), id4)
  near(rzz(0), id4)
  expect_equal(dim(controlled(rx(0.3))), c(4L, 4L))
})

test_that("Euler angles rebuild the gate", {
  skip_without_library()
  u <- u3(0.7, 0.3, -0.4)
  a <- zyz_angles(u)
  expect_named(a, c("theta", "phi", "lambda", "phase"))
  back <- exp(1i * a[["phase"]]) * rz(a[["phi"]]) %*% ry(a[["theta"]]) %*% rz(a[["lambda"]])
  near(back, u, 1e-9)
})

test_that("fidelity and distance of equal gates", {
  skip_without_library()
  u <- kron(rx(0.4), ry(0.9))
  expect_lt(abs(process_fidelity(4, u, u) - 1), 1e-12)
  expect_lt(abs(average_gate_infidelity(4, u, u)), 1e-12)
  expect_lt(abs(frobenius_distance(4, u, u)), 1e-12)
  expect_lt(abs(phase_invariant_distance(4, u, exp(1i * 0.3) * u)), 1e-9)
  expect_lt(abs(unitarity_defect(4, u)), 1e-12)
  expect_lt(Mod(trace_overlap(4, u, u) - 4), 1e-12)
})

test_that("two-qubit functions work together", {
  skip_without_library()
  u <- canonical_gate(0.3, 0.2, 0.1)
  expect_length(weyl_coordinates(u), 3L)
  expect_length(makhlin_invariants(u), 3L)
  k <- kak_decompose(u)
  expect_named(k, c("phase", "a0", "a1", "c", "b0", "b1"))
  ch <- weyl_chamber(c(0.1, 0.2, 0.3, -0.6))
  expect_equal(dim(ch$moves), c(10L, 3L))
  expect_named(special_unitary(u), c("x", "g"))
  near(from_magic_basis(magic_basis(u)), u, 1e-9)
})

# Given input that the C library rejects, a call raises an error that the caller can catch.
test_that("rejected input gives an error and R keeps running", {
  skip_without_library()
  err <- tryCatch(rx(NaN), error = function(e) e)
  expect_s3_class(err, "ricemath_unitary_error")
  expect_gt(err$status, 0L)
  err <- tryCatch(unitarity_defect(3, c(1, 2, 3)), error = function(e) e)
  expect_s3_class(err, "ricemath_unitary_error")
  err <- tryCatch(zyz_angles(matrix(0i, 2, 2)), error = function(e) e)
  expect_s3_class(err, "ricemath_unitary_error")
  expect_true(nzchar(conditionMessage(err)))
  expect_equal(dim(rx(0.1)), c(2L, 2L))
})

test_that("a wrong shape is an error before the library runs", {
  skip_without_library()
  expect_error(rx("a"), class = "ricemath_unitary_input_error")
  expect_error(zyz_angles(diag(3)), class = "ricemath_unitary_input_error")
  expect_error(weyl_chamber(c(1, 2)), class = "ricemath_unitary_input_error")
})

# The example of r/README.md prints the output that the page shows.
test_that("the README example prints its output", {
  skip_without_library()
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
