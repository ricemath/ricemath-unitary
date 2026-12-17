# One function for each function of the C library. Each takes `single = TRUE` to use the
# single precision C functions. Written by hand from the header; see the README.

#' @export
rx <- function(theta, single = FALSE) {
  .to_matrix(.call("rx", single, list(.number(theta, "theta"))), 2L)
}

#' @export
ry <- function(theta, single = FALSE) {
  .to_matrix(.call("ry", single, list(.number(theta, "theta"))), 2L)
}

#' @export
rz <- function(theta, single = FALSE) {
  .to_matrix(.call("rz", single, list(.number(theta, "theta"))), 2L)
}

#' @export
rxx <- function(theta, single = FALSE) {
  .to_matrix(.call("rxx", single, list(.number(theta, "theta"))), 4L)
}

#' @export
ryy <- function(theta, single = FALSE) {
  .to_matrix(.call("ryy", single, list(.number(theta, "theta"))), 4L)
}

#' @export
rzz <- function(theta, single = FALSE) {
  .to_matrix(.call("rzz", single, list(.number(theta, "theta"))), 4L)
}

#' @export
cphase <- function(phi, single = FALSE) {
  .to_matrix(.call("cphase", single, list(.number(phi, "phi"))), 4L)
}

#' @export
fsim <- function(theta, phi, single = FALSE) {
  .to_matrix(.call("fsim", single, list(.number(theta, "theta"), .number(phi, "phi"))), 4L)
}

#' @export
u3 <- function(theta, phi, lambda, single = FALSE) {
  .to_matrix(.call("u3", single, list(.number(theta, "theta"), .number(phi, "phi"), .number(lambda, "lambda"))), 2L)
}

#' @export
canonical_gate <- function(a, b, c, single = FALSE) {
  .to_matrix(.call("canonical_gate", single, list(.number(a, "a"), .number(b, "b"), .number(c, "c"))), 4L)
}

#' @export
kron <- function(a, b, single = FALSE) {
  .to_matrix(.call("kron", single, list(.flat_matrix(a, 2L, "a"), .flat_matrix(b, 2L, "b"))), 4L)
}

#' @export
controlled <- function(u, single = FALSE) {
  .to_matrix(.call("controlled", single, list(.flat_matrix(u, 2L, "u"))), 4L)
}

#' @export
zyz_angles <- function(u, single = FALSE) {
  .euler(.call("zyz_angles", single, list(.flat_matrix(u, 2L, "u"))))
}

#' @export
u3_angles <- function(u, single = FALSE) {
  .euler(.call("u3_angles", single, list(.flat_matrix(u, 2L, "u"))))
}

#' @export
zxz_angles <- function(u, single = FALSE) {
  .euler(.call("zxz_angles", single, list(.flat_matrix(u, 2L, "u"))))
}

#' @export
xyx_angles <- function(u, single = FALSE) {
  .euler(.call("xyx_angles", single, list(.flat_matrix(u, 2L, "u"))))
}

#' @export
xzx_angles <- function(u, single = FALSE) {
  .euler(.call("xzx_angles", single, list(.flat_matrix(u, 2L, "u"))))
}

#' @export
yzy_angles <- function(u, single = FALSE) {
  .euler(.call("yzy_angles", single, list(.flat_matrix(u, 2L, "u"))))
}

#' @export
zsx_angles <- function(u, single = FALSE) {
  .euler(.call("zsx_angles", single, list(.flat_matrix(u, 2L, "u"))))
}

#' @export
psx_angles <- function(u, single = FALSE) {
  .euler(.call("psx_angles", single, list(.flat_matrix(u, 2L, "u"))))
}

#' @export
magic_basis <- function(u, single = FALSE) {
  .to_matrix(.call("magic_basis", single, list(.flat_matrix(u, 4L, "u"))), 4L)
}

#' @export
from_magic_basis <- function(u, single = FALSE) {
  .to_matrix(.call("from_magic_basis", single, list(.flat_matrix(u, 4L, "u"))), 4L)
}

#' @export
synthesize <- function(u, single = FALSE) {
  .to_matrix(.call("synthesize", single, list(.flat_matrix(u, 4L, "u"))), 4L)
}

#' @export
three_cnot_circuit <- function(angles, single = FALSE) {
  .to_matrix(.call("three_cnot_circuit", single, list(.reals(angles, 3L, "angles"))), 4L)
}

#' @export
weyl_coordinates <- function(u, single = FALSE) {
  .call("weyl_coordinates", single, list(.flat_matrix(u, 4L, "u")))
}

#' @export
makhlin_invariants <- function(u, single = FALSE) {
  .call("makhlin_invariants", single, list(.flat_matrix(u, 4L, "u")))
}

#' @export
mirror_weyl_coordinates <- function(u, single = FALSE) {
  .call("mirror_weyl_coordinates", single, list(.flat_matrix(u, 4L, "u")))
}

#' @export
makhlin_from_weyl <- function(c, single = FALSE) {
  .call("makhlin_from_weyl", single, list(.reals(c, 3L, "c")))
}

#' @export
three_cnot_angles <- function(c, single = FALSE) {
  .call("three_cnot_angles", single, list(.reals(c, 3L, "c")))
}

#' @export
mirror_from_weyl <- function(c, single = FALSE) {
  .call("mirror_from_weyl", single, list(.reals(c, 3L, "c")))
}

#' @export
operator_schmidt_from_weyl <- function(c, single = FALSE) {
  .call("operator_schmidt_from_weyl", single, list(.reals(c, 3L, "c")))
}

#' @export
entangling_power <- function(u, single = FALSE) {
  .call("entangling_power", single, list(.flat_matrix(u, 4L, "u")))
}

#' @export
operator_entanglement <- function(u, single = FALSE) {
  .call("operator_entanglement", single, list(.flat_matrix(u, 4L, "u")))
}

#' @export
entangling_power_from_weyl <- function(c, single = FALSE) {
  .call("entangling_power_from_weyl", single, list(.reals(c, 3L, "c")))
}

#' @export
operator_entanglement_from_weyl <- function(c, single = FALSE) {
  .call("operator_entanglement_from_weyl", single, list(.reals(c, 3L, "c")))
}

#' @export
is_perfect_entangler <- function(c, single = FALSE) {
  .call("is_perfect_entangler", single, list(.reals(c, 3L, "c"))) != 0
}

#' @export
diamond_distance_one_qubit <- function(u, v, single = FALSE) {
  .call("diamond_distance_one_qubit", single, list(.flat_matrix(u, 2L, "u"), .flat_matrix(v, 2L, "v")))
}

#' @export
canonical_overlap <- function(c, e, single = FALSE) {
  {
    v <- .call("canonical_overlap", single, list(.reals(c, 3L, "c"), .reals(e, 3L, "e")))
    complex(real = v[1], imaginary = v[2])
  }
}

#' @export
canonical_process_fidelity <- function(c, e, single = FALSE) {
  .call("canonical_process_fidelity", single, list(.reals(c, 3L, "c"), .reals(e, 3L, "e")))
}

#' @export
canonical_average_gate_infidelity <- function(c, e, single = FALSE) {
  .call("canonical_average_gate_infidelity", single, list(.reals(c, 3L, "c"), .reals(e, 3L, "e")))
}

#' @export
locally_equivalent <- function(u, v, tol = 1e-9, single = FALSE) {
  .call("locally_equivalent", single, list(.flat_matrix(u, 4L, "u"), .flat_matrix(v, 4L, "v"), .number(tol, "tol"))) != 0
}

#' @export
cnot_count_from_weyl <- function(c, tol = 1e-9, single = FALSE) {
  as.integer(.call("cnot_count_from_weyl", single, list(.reals(c, 3L, "c"), .number(tol, "tol"))))
}

#' @export
cnot_count <- function(u, tol = 1e-9, single = FALSE) {
  as.integer(.call("cnot_count", single, list(.flat_matrix(u, 4L, "u"), .number(tol, "tol"))))
}

#' @export
symmetric_unitary_eigen <- function(m, single = FALSE) {
  {
    v <- .call("symmetric_unitary_eigen", single, list(.flat_matrix(m, 4L, "m")))
    list(phases = v[1:4], o = matrix(v[5:20], 4L, 4L, byrow = TRUE))
  }
}

#' @export
weyl_chamber <- function(phases, single = FALSE) {
  {
    v <- .call("weyl_chamber", single, list(.reals(phases, 4L, "phases")))
    moves <- matrix(as.integer(v[11:40]), 10L, 3L, byrow = TRUE, dimnames = list(NULL, c("kind", "a", "b")))
    list(theta = v[1:4], raw = v[5:7], c = v[8:10], moves = moves, count = as.integer(v[41]))
  }
}

#' @export
kak_decompose <- function(u, single = FALSE) {
  {
    v <- .call("kak_decompose", single, list(.flat_matrix(u, 4L, "u")))
    list(phase = v[1], a0 = .to_matrix(v[2:9], 2L), a1 = .to_matrix(v[10:17], 2L), c = v[18:20],
         b0 = .to_matrix(v[21:28], 2L), b1 = .to_matrix(v[29:36], 2L))
  }
}

#' @export
kron_factor <- function(u, single = FALSE) {
  {
    v <- .call("kron_factor", single, list(.flat_matrix(u, 4L, "u")))
    list(phase = v[1], a = .to_matrix(v[2:9], 2L), b = .to_matrix(v[10:17], 2L))
  }
}

#' @export
special_unitary <- function(u, single = FALSE) {
  {
    v <- .call("special_unitary", single, list(.flat_matrix(u, 4L, "u")))
    list(x = .to_matrix(v[1:32], 4L), g = v[33])
  }
}

#' @export
unitarity_defect <- function(d, u, single = FALSE) {
  .call("unitarity_defect", single, list(.number(d, "d"), .flat_slice(u, "u")))
}

#' @export
trace_overlap <- function(d, u, v, single = FALSE) {
  {
    r <- .call("trace_overlap", single, list(.number(d, "d"), .flat_slice(u, "u"), .flat_slice(v, "v")))
    complex(real = r[1], imaginary = r[2])
  }
}

#' @export
process_fidelity <- function(d, u, v, single = FALSE) {
  .call("process_fidelity", single, list(.number(d, "d"), .flat_slice(u, "u"), .flat_slice(v, "v")))
}

#' @export
average_gate_fidelity <- function(d, u, v, single = FALSE) {
  .call("average_gate_fidelity", single, list(.number(d, "d"), .flat_slice(u, "u"), .flat_slice(v, "v")))
}

#' @export
average_gate_infidelity <- function(d, u, v, single = FALSE) {
  .call("average_gate_infidelity", single, list(.number(d, "d"), .flat_slice(u, "u"), .flat_slice(v, "v")))
}

#' @export
frobenius_distance <- function(d, u, v, single = FALSE) {
  .call("frobenius_distance", single, list(.number(d, "d"), .flat_slice(u, "u"), .flat_slice(v, "v")))
}

#' @export
phase_invariant_distance <- function(d, u, v, single = FALSE) {
  .call("phase_invariant_distance", single, list(.number(d, "d"), .flat_slice(u, "u"), .flat_slice(v, "v")))
}

#' @export
diamond_distance_from_phases <- function(phases, single = FALSE) {
  .call("diamond_distance_from_phases", single, list(.reals(phases, NULL, "phases")))
}
