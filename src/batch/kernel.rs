//! The lane kernel. It is scalar: each lane calls the scalar function, so the bits are the
//! scalar bits by construction. The vector kernels
//! (`src/simd/`, feature `simd`) keep that result.

use crate::error::Error;

/// The number of lanes in one chunk.
const CHUNK: usize = 64;

/// Set `out[i]` to `lane(t[i])`, in chunks of at most `CHUNK` lanes. The lengths are equal.
pub(super) fn run<T: Copy>(
    t: &[T],
    out: &mut [Result<T, Error>],
    lane: impl Fn(T) -> Result<T, Error>,
) {
    for (t, out) in t.chunks(CHUNK).zip(out.chunks_mut(CHUNK)) {
        for (o, &x) in out.iter_mut().zip(t) {
            *o = lane(x);
        }
    }
}
