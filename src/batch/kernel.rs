//! The lane kernels. This kernel is scalar: each lane calls the scalar function, so the bits
//! are the scalar bits by construction. A vector kernel must keep that result.

use crate::ancillary::{ancillary_liquid_density, surface_tension};
use crate::error::Error;
use crate::float::Float;
use crate::fluid::AncillaryTerm;

/// The number of lanes in one chunk.
pub(super) const CHUNK: usize = 64;

/// One chunk (at most `CHUNK` lanes) of saturated liquid densities.
pub(super) fn liquid_density_chunk<T: Float>(
    terms: &[AncillaryTerm<T>],
    t_crit: T,
    rho_crit: T,
    t: &[T],
    out: &mut [Result<T, Error>],
) {
    for (o, &x) in out.iter_mut().zip(t) {
        *o = ancillary_liquid_density(terms, t_crit, rho_crit, x);
    }
}

/// One chunk (at most `CHUNK` lanes) of surface tensions.
pub(super) fn surface_tension_chunk<T: Float>(
    terms: &[AncillaryTerm<T>],
    t_crit: T,
    t: &[T],
    out: &mut [Result<T, Error>],
) {
    for (o, &x) in out.iter_mut().zip(t) {
        *o = surface_tension(terms, t_crit, x);
    }
}
