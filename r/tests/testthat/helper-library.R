# Skip a test when the C library is not on this machine.
skip_without_library <- function() {
  skip_if_not(ricemathunitary:::.library_available(), "the ricemath-unitary C library is not found")
}
