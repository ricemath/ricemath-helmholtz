\name{ricemathhelmholtz-package}
\alias{ricemathhelmholtz-package}
\alias{ricemathhelmholtz}
\alias{rm_state}
\alias{rm_version}
\title{Helmholtz energy equations of state}
\description{
Calls the RiceMath Helmholtz C library. A fluid is a list of numbers and term
matrices that the caller supplies. See the README of the package for every
function, its inputs, its units and its result.
}
\usage{
rm_version()
rm_state(fluid, t, rho)
}
\arguments{
\item{fluid}{A list with the reducing values, the ideal part and the residual part.}
\item{t}{Temperature in kelvin.}
\item{rho}{Molar density in moles per cubic metre.}
}
\value{
\code{rm_state} returns a named numeric vector of pressure, energies, heat
capacities and related values. A rejected input stops with an error of class
\code{ricemath_error}.
}
