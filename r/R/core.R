# Shared helpers: argument checks, call of the C library, result shapes and errors.

#' @useDynLib ricemathunitary, .registration = TRUE, .fixes = "C_"
NULL

.error_kind <- function(status) {
  tryCatch(.Call(C_rmu_error_kind_name, as.integer(status)), error = function(e) "unknown")
}

# Condition that a call raises when the C library rejects an input.
.library_error <- function(status, field, reason) {
  kind <- .error_kind(status)
  msg <- paste0(kind, if (nzchar(field)) paste0(" (", field, ")") else "", ": ", reason)
  structure(
    class = c("ricemath_unitary_error", "error", "condition"),
    list(message = msg, call = NULL, status = status, kind = kind, field = field, reason = reason)
  )
}

# Condition that a call raises when an argument has a wrong shape, before the library runs.
.input_error <- function(msg) {
  structure(
    class = c("ricemath_unitary_input_error", "error", "condition"),
    list(message = msg, call = NULL)
  )
}

.call <- function(name, single, args) {
  res <- .Call(C_rmu_call, name, isTRUE(single), args)
  if (res$status != 0L) {
    stop(.library_error(res$status, res$field, res$reason))
  }
  res$values
}

.number <- function(x, what) {
  if (!is.numeric(x) || length(x) != 1L) {
    stop(.input_error(paste0(what, " must be one real number")))
  }
  as.double(x)
}

.reals <- function(x, n, what) {
  if (!is.numeric(x) || (!is.null(n) && length(x) != n)) {
    stop(.input_error(paste0(what, " must be ", if (is.null(n)) "a vector of" else n, " real numbers")))
  }
  as.double(x)
}

# A square matrix, real or complex, as numbers in row order, real part first.
.flat_matrix <- function(u, n, what) {
  ok <- is.matrix(u) && (is.numeric(u) || is.complex(u)) && all(dim(u) == n)
  if (!ok) {
    stop(.input_error(paste0(what, " must be a ", n, " by ", n, " matrix")))
  }
  .flat_complex(as.vector(t(u)))
}

.flat_complex <- function(z) {
  z <- as.complex(z)
  as.double(as.vector(rbind(Re(z), Im(z))))
}

# A complex vector, or a matrix read in row order, as numbers.
.flat_slice <- function(u, what) {
  if (!(is.numeric(u) || is.complex(u))) {
    stop(.input_error(paste0(what, " must be a matrix or a vector of complex numbers")))
  }
  if (is.matrix(u)) {
    u <- as.vector(t(u))
  }
  .flat_complex(u)
}

.to_matrix <- function(v, n) {
  odd <- v[c(TRUE, FALSE)]
  even <- v[c(FALSE, TRUE)]
  matrix(complex(real = odd, imaginary = even), nrow = n, ncol = n, byrow = TRUE)
}

.euler <- function(v) {
  x <- v[1:4]
  names(x) <- c("theta", "phi", "lambda", "phase")
  x
}

#' Load the C library from a file
#'
#' The library loads on first use from the file named by the environment variable
#' `RICEMATH_UNITARY_LIB`. Call this function to name another file.
#'
#' @param path The file of the C library.
#' @return `TRUE`, or an error when the file does not load.
#' @export
load_library <- function(path) {
  .Call(C_rmu_load, as.character(path))
}

#' Version of the C library
#' @return A string.
#' @export
library_version <- function() {
  .Call(C_rmu_version)
}

# TRUE when the C library can be loaded.
.library_available <- function() {
  tryCatch(is.character(.Call(C_rmu_version)), error = function(e) FALSE)
}
