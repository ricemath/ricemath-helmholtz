# Math::RiceMath::Helmholtz

Calculate Helmholtz energy, pressure, heat capacities, saturation, and flash states.
The Perl binding calls the RiceMath C library through FFI::Platypus.
Fluid coefficients are caller inputs. No real-fluid data are included.
Use Perl 5.20 or later.

Install the Perl distribution from CPAN with this command:

```sh
cpanm Math::RiceMath::Helmholtz
```

Download a native C archive for your system from
[the releases page](https://github.com/ricemath/ricemath-helmholtz/releases).
Extract the archive. Set `RICEMATH_HELMHOLTZ_LIB` to the full library path.
Use `.so` on Linux, `.dylib` on macOS, or `.dll` on Windows.

Run this Perl example with the native library installed:

```perl
use strict;
use warnings;
use Math::RiceMath::Helmholtz qw(ancillary_pressure);
my $pressure = ancillary_pressure([], 300, 1e6, 300);
print "$pressure Pa\n";
```

The empty sum tests the critical-pressure endpoint. It is not a real-fluid model.
The loader checks the environment override first. It then checks Alien::RiceMath,
installed share directories, FFI::CheckLib, system paths, and the checkout build.
Alien::RiceMath and FFI::CheckLib are optional.
See [the Perl guide](https://github.com/ricemath/ricemath-helmholtz/blob/HEAD/docs/perl.md).
See `LICENSE` for the MIT OR Apache-2.0 terms.

## Mixtures

Import `reducing_gerg`, `reducing_lj`, `mixture_alpha`, `departure` and
`mixture_alpha_departure` explicitly. These calls use double precision.

| Function | Arguments | Result hash |
| --- | --- | --- |
| `reducing_gerg` | `$x, $pure, $pairs` | `t_r, rho_r, dt_dx, drho_dx` |
| `reducing_lj` | `$x, $pure, $pairs` | `t_r, rho_r, dt_dx, drho_dx` |
| `mixture_alpha` | `$x, $components, $reducing, $delta, $tau` | `ideal, residual, ideal_dx, residual_dx` |
| `departure` | `$x, $pairs, $delta, $tau` | `a, a_d, a_t, a_dd, a_dt, a_tt, dx` |
| `mixture_alpha_departure` | `$x, $components, $reducing, $delta, $tau, $pairs` | `ideal, residual, ideal_dx, residual_dx` |

`$x` is an arrayref of nonnegative mole fractions summing to one. `$pure` has
one `{t_c, rho_c}` hash per component (K and mol/m³). Reducing pair hashes hold
`beta_t, gamma_t, beta_v, gamma_v` for GERG, or `zeta_t, zeta_v` for LJ
(K and m³/mol for LJ). Pairs use lexicographic order `(0,1), (0,2), (1,2)`.
`$components` has one `{critical, ideal, residual}` hash per fraction, using
those same critical fields and the existing ideal and residual input records.
`$reducing` is `{t_r, rho_r}` in K and mol/m³. Reduced `delta` and `tau` are
positive and dimensionless for mixture energy; departure also accepts zero delta.
Departure pair hashes hold `{f, power, gerg}`; `power` is a power-term array,
and `gerg` holds `{n, d, t, eta, epsilon, beta, gamma}` terms. Coefficients are
caller data, subject to the C library's term validation.

The energy derivative hashes hold `a, a_d, a_t, a_dd, a_dt, a_tt` without units.
Composition derivatives are arrayrefs. A zero fraction can give negative infinity
in `ideal_dx`. Errors throw the same typed exceptions as the other functions;
all native buffers and nested records belong to the current call.
`perl/t/06-mixture.t` replays the generated mixture and departure reference data.
