\name{library}
\alias{load_library}
\alias{library_version}
\title{Load the C library}
\usage{
load_library(path)
library_version()
}
\arguments{
\item{path}{The file of the C library.}
}
\description{
The C library loads on first use from the file named by the environment variable
\code{RICEMATH_UNITARY_LIB}. \code{load_library} names another file.
}
\value{\code{load_library} gives \code{TRUE}. \code{library_version} gives a string.}
