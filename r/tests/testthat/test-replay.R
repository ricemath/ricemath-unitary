# Given the results file of the repository (RICEMATH_UNITARY_RESULTS), each line replays through
# the public functions with equal status, result bits and detail field.
hex_to_double <- function(h) {
  vapply(strsplit(h, ",", fixed = TRUE)[[1]], function(t) {
    t <- paste0(strrep("0", 16 - nchar(t)), t)
    bytes <- as.raw(strtoi(substring(t, seq(1, 15, 2), seq(2, 16, 2)), 16L))
    readBin(bytes, "double", endian = "big")
  }, numeric(1), USE.NAMES = FALSE)
}
double_to_hex <- function(x) {
  vapply(x, function(v) {
    paste(sprintf("%02x", as.integer(writeBin(v, raw(), endian = "big"))), collapse = "")
  }, character(1), USE.NAMES = FALSE)
}
flat <- function(x) {
  if (is.list(x)) {
    return(unlist(lapply(x, flat), use.names = FALSE))
  }
  if (is.complex(x)) {
    z <- if (is.matrix(x)) as.vector(t(x)) else x
    return(as.vector(rbind(Re(z), Im(z))))
  }
  if (is.matrix(x)) {
    return(as.vector(t(x)))
  }
  as.double(x)
}
to_complex <- function(v) complex(real = v[c(TRUE, FALSE)], imaginary = v[c(FALSE, TRUE)])
mat <- function(v, n) matrix(to_complex(v), n, n, byrow = TRUE)

# Argument layout of each replayed function: S scalars, V one real vector, M2 or M4 one matrix,
# U dimension and one slice, W dimension and two slices.
layouts <- list(
  average_gate_fidelity = "W", average_gate_infidelity = "W", canonical_gate = "S",
  frobenius_distance = "W", from_magic_basis = "M4", kak_decompose = "M4",
  kron = c("M2", "M2"), kron_factor = "M4", magic_basis = "M4", makhlin_from_weyl = "V",
  makhlin_invariants = "M4", phase_invariant_distance = "W", process_fidelity = "W",
  rx = "S", ry = "S", rz = "S", special_unitary = "M4", symmetric_unitary_eigen = "M4",
  trace_overlap = "W", u3 = "S", u3_angles = "M2", unitarity_defect = "U", weyl_chamber = "V",
  weyl_coordinates = "M4", zxz_angles = "M2", zyz_angles = "M2"
)

build_args <- function(layout, v) {
  args <- list()
  for (kind in layout) {
    if (kind == "S") {
      args <- c(args, as.list(v))
      v <- numeric(0)
    } else if (kind == "V") {
      args <- c(args, list(v))
      v <- numeric(0)
    } else if (kind %in% c("M2", "M4")) {
      n <- if (kind == "M2") 2L else 4L
      args <- c(args, list(mat(v[seq_len(2 * n * n)], n)))
      v <- v[-seq_len(2 * n * n)]
    } else {
      len <- v[2]
      args <- c(args, list(v[1], to_complex(v[2 + seq_len(2 * len)])))
      v <- v[-seq_len(2 + 2 * len)]
      if (kind == "W") {
        args <- c(args, list(to_complex(v)))
        v <- numeric(0)
      }
    }
  }
  args
}

replay_row <- function(p) {
  precision <- p[2]
  name <- p[3]
  code <- as.integer(p[6])
  label <- paste(precision, name, p[4])
  if (is.null(layouts[[name]])) {
    return(paste(label, "unknown function"))
  }
  v <- if (p[5] == "-") numeric(0) else hex_to_double(p[5])
  args <- c(build_args(layouts[[name]], v), list(single = precision == "f32"))
  res <- tryCatch(do.call(name, args), error = function(e) e)
  if (inherits(res, "error")) {
    if (!inherits(res, "ricemath_unitary_error")) {
      return(paste(label, "unexpected error", conditionMessage(res)))
    }
    field <- if (nzchar(res$field)) res$field else "-"
    if (res$status != code || field != p[8]) {
      return(paste(label, "status", res$status, "field", field))
    }
    return("")
  }
  if (code != 0L) {
    return(paste(label, "status 0, want", code))
  }
  actual <- paste(double_to_hex(flat(res)), collapse = ",")
  if (actual != p[7]) {
    return(paste(label, "bits", actual, "want", p[7]))
  }
  ""
}

test_that("every line of the results file replays", {
  skip_without_library()
  path <- Sys.getenv("RICEMATH_UNITARY_RESULTS")
  skip_if(path == "" || !file.exists(path), "RICEMATH_UNITARY_RESULTS does not name a file")
  lines <- readLines(path)
  end <- lines[length(lines)]
  expect_match(end, "^END [0-9]+$")
  rows <- lapply(strsplit(lines[-length(lines)], "\t", fixed = TRUE), function(p) {
    length(p) <- 8
    p[is.na(p)] <- ""
    p
  })
  differences <- Filter(nzchar, vapply(rows, replay_row, character(1)))
  expect_equal(length(differences), 0L, info = paste(head(differences, 10), collapse = "\n"))
  expect_equal(length(rows), as.integer(sub("^END ", "", end)))
  seen <- unique(vapply(rows, function(p) p[3], character(1)))
  expect_setequal(seen, names(layouts))
})
