\name{gates}
\alias{rx}
\alias{ry}
\alias{rz}
\alias{rxx}
\alias{ryy}
\alias{rzz}
\alias{cphase}
\alias{fsim}
\alias{u3}
\alias{canonical_gate}
\alias{kron}
\alias{controlled}
\alias{synthesize}
\alias{three_cnot_circuit}
\alias{three_cnot_angles}
\title{Build one-qubit and two-qubit gates}
\description{
Each function gives a gate matrix, or the angles of a circuit. Angles are in radians.
Each function takes \code{single = TRUE} to use single precision.
}
\value{A complex matrix. \code{three_cnot_angles} gives a numeric vector.}
\examples{
\dontrun{
rz(pi / 2)
}
}
