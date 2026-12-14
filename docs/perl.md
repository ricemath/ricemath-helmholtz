# Perl binding

## Status

`Math::RiceMath::Helmholtz` in `perl/` is not on CPAN and is not published.
Use a checkout; release 0.1 ships no real-fluid coefficient data. Fluid coefficients
are caller inputs. The example below uses a synthetic ideal gas.

## Why this route

FFI::Platypus calls the [C library](c-api.md), which calls the Rust core.
There is no second implementation of the maths. Both f64 and f32 results retain
the core bits; Perl receives f32 results promoted to its numeric representation.
FFI::Platypus 2.00 or later is the only runtime dependency outside Perl itself.

## Install

Install the binding from CPAN with `cpanm`:

```sh
cpanm Math::RiceMath::Helmholtz
```

The CPAN page is [Math::RiceMath::Helmholtz](https://metacpan.org/pod/Math::RiceMath::Helmholtz).
The binding needs the C library. Download a prebuilt C library from
[the releases page](https://github.com/ricemath/ricemath-helmholtz/releases).
Set `RICEMATH_HELMHOLTZ_LIB` to the absolute path of the shared library file.
Or install the library to a system path.

To build the library from source instead, follow the steps in the Setup section.

## Setup

Use Perl 5.20 or later. Install FFI::Platypus 2.00 or later with your usual Perl
package manager; development tests also need Test2::V0.

From the repository root:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-helmholtz-capi
perl -Iperl/lib perl/examples/example.pl
```

The binding loads `target/release/libricemath_helmholtz_capi.so` (`.dylib` on
macOS) from the checkout on the first numerical call. To use another build,
set `RICEMATH_HELMHOLTZ_LIB` to its absolute shared-library path. Installed
copies of the Perl dist need this variable pointing to a separately built C
library. The dist tarball contains the binding, not the Rust workspace or C library.
To install the binding locally, run `perl Makefile.PL`, `make`, and `make install`
from `perl/`, with your chosen Perl installation prefix.

## API

Only requested names are exported, using `use Math::RiceMath::Helmholtz qw(state)`.
Each row lists both precision names, arguments in order, and its result shape.
The unsuffixed name computes in f64; `_f32` rounds inputs to f32 and computes in
f32. No output pointers, detail pointers, or array lengths are supplied in Perl.
All quantities use molar SI: K, Pa, mol/m^3, J/mol, J/(mol K), m/s and kg/mol.
Reduced variables `delta = rho/rho_red` and `tau = t_red/T` are dimensionless.

| Function | f32 function | Arguments | Result |
|---|---|---|---|
| `ancillary_pressure` | `ancillary_pressure_f32` | `terms, t_crit, p_crit, t` | number |
| `ancillary_liquid_density` | `ancillary_liquid_density_f32` | `terms, t_crit, rho_crit, t` | number |
| `ancillary_vapor_density` | `ancillary_vapor_density_f32` | `terms, t_crit, rho_crit, t` | number |
| `surface_tension` | `surface_tension_f32` | `terms, t_crit, t` | number |
| `surface_tension_dt` | `surface_tension_dt_f32` | `terms, t_crit, t` | number |
| `ancillary_pressure_dt` | `ancillary_pressure_dt_f32` | `terms, t_crit, p_crit, t` | number |
| `ancillary_liquid_density_dt` | `ancillary_liquid_density_dt_f32` | `terms, t_crit, rho_crit, t` | number |
| `ancillary_vapor_density_dt` | `ancillary_vapor_density_dt_f32` | `terms, t_crit, rho_crit, t` | number |
| `alpha0` | `alpha0_f32` | `ideal, delta, tau` | derivs |
| `sinh_cosh_terms` | `sinh_cosh_terms_f32` | `sinh, cosh, tau` | derivs |
| `power_terms` | `power_terms_f32` | `terms, delta, tau` | derivs |
| `gauss_terms` | `gauss_terms_f32` | `terms, delta, tau` | derivs |
| `nonanalytic_terms` | `nonanalytic_terms_f32` | `terms, delta, tau` | derivs |
| `alphar` | `alphar_f32` | `res, delta, tau` | derivs |
| `double_exp_terms` | `double_exp_terms_f32` | `terms, delta, tau` | derivs |
| `density_pt` | `density_pt_f32` | `fluid, p, t, phase` | number |
| `spinodal_densities` | `spinodal_densities_f32` | `fluid, t` | spinodal |
| `saturation_p` | `saturation_p_f32` | `fluid, p, t0, rho_l0, vapor_start` | saturation_p |
| `ancillary_temperature` | `ancillary_temperature_f32` | `terms, t_crit, p_crit, t_min, p` | number |
| `saturation_p_from_ancillary` | `saturation_p_from_ancillary_f32` | `fluid, pressure, liquid, vapor, t_min, p` | saturation_p |
| `state_derived` | `state_derived_f32` | `fluid, t, rho` | state_derived |
| `state` | `state_f32` | `fluid, t, rho` | state |
| `vaporization` | `vaporization_f32` | `fluid, t, rho_l0, rho_v0` | vaporization |
| `saturation_slopes` | `saturation_slopes_f32` | `fluid, t, liquid0, vapor0` | saturation_slopes |
| `saturation_t` | `saturation_t_f32` | `fluid, t, rho_l0, vapor_start` | saturation_t |
| `flash_pt` | `flash_pt_f32` | `fluid, p, t` | flash |
| `flash_ph` | `flash_ph_f32` | `fluid, p, h, t_lo, t_hi` | px_flash |
| `flash_ps` | `flash_ps_f32` | `fluid, p, s, t_lo, t_hi` | px_flash |
| `flash_tq` | `flash_tq_f32` | `fluid, t, quality, rho_l0, vapor_start` | quality_flash |
| `flash_pq` | `flash_pq_f32` | `fluid, p, quality, t0, rho_l0, vapor_start` | quality_flash |
| `flash_trho` | `flash_trho_f32` | `fluid, t, rho, rho_l0, vapor_start` | density_flash |
| `virial_b` | `virial_b_f32` | `fluid, t` | number |
| `virial_c` | `virial_c_f32` | `fluid, t` | number |
| `boyle_temperature` | `boyle_temperature_f32` | `fluid, t_lo, t_hi` | number |
| `virial_b_dt` | `virial_b_dt_f32` | `fluid, t` | number |
| `joule_thomson_zero_density` | `joule_thomson_zero_density_f32` | `fluid, t` | number |
| `joule_thomson_inversion_zero_density` | `joule_thomson_inversion_zero_density_f32` | `fluid, t_lo, t_hi` | number |

Inputs are hashrefs and arrayrefs of hashrefs. Every listed field is required,
including empty term arrays; lengths are computed. The argument names in the table
refer to these shapes (all numeric fields are scalars):

| Input | Fields |
|---|---|
| fluid | `t_red, rho_red, r, molar_mass, t_crit, p_crit, rho_crit, rho_max, ideal, residual` |
| ideal | `a1, a2, c, power, planck` (power and planck are arrays) |
| residual (`res`) | `power, gauss, nonanalytic` (arrays) |
| ideal power term | `n, t` |
| Planck, sinh or cosh term | `v, theta` |
| power term | `n, d, t, l, gamma` |
| Gaussian term | `n, d, t, eta, beta, gamma, epsilon` |
| nonanalytic term | `n, a, b, beta, big_a, big_b, big_c, big_d` |
| double exponential term | `n, d, t, ld, gd, lt, gt` |
| ancillary or surface tension term | `n, t` |

For `density_pt`, phase is 0 liquid (largest stable root), 1 vapor (smallest),
or 2 stable (least Gibbs energy, vapor on a tie). Equation validity remains the
caller's responsibility. See [the C API](c-api.md) and [specifications](../spec/)
for input domains and solver limits.

Numbers are returned directly. Other results are hashrefs with these keys;
nested C records are flattened with prefixes, not nested hashrefs:

| Result shape | Keys and meaning |
|---|---|
| derivs | `a, a_d, a_t, a_dd, a_dt, a_tt`: reduced energy and plain partial derivatives |
| spinodal | `rho_v, rho_l`: densities in core order |
| saturation_p | `t, rho_l, rho_v, iterations` |
| saturation_t | `p, rho_l, rho_v, iterations` |
| state | `p, z, u, h, s, a, g, cv, cp, w, dp_drho, dp_dt, ln_phi` |
| state_derived | `kappa_t, alpha_p, mu_jt, kappa_s, gamma, kappa_isentropic` |
| vaporization | saturation_t keys prefixed `sat_`, plus `dh, ds, dp_dt` |
| saturation_slopes | vaporization keys prefixed `vap_` (including `vap_sat_`), plus `drho_l_dt, drho_v_dt, dh_l_dt, dh_v_dt, c_sat_l, c_sat_v` |
| flash | `phase, rho`, plus state keys prefixed `state_`; phase 0 liquid, 1 vapor, 2 supercritical |
| px_flash | `t, rho, quality`; quality is NaN for a single phase |
| quality_flash | `t, p, rho_l, rho_v, rho, u, h, s` |
| density_flash | `phase, quality`, plus state keys prefixed `state_` and quality_flash keys prefixed `flash_`; phase 0 single, 1 two phase; inactive fields are zero |

Scalar outputs have the units of their quantities: ancillary pressure Pa,
density mol/m^3, temperature K, surface tension N/m, virial B m^3/mol and
C m^6/mol^2. A `_dt` function differentiates with respect to K.
`joule_thomson_zero_density` returns K/Pa; its inversion returns K.

## Errors

Fallible calls throw objects under `Math::RiceMath::Helmholtz::Error`:
`InvalidInput`, `NoValue`, `NoConvergence`, `NullPointer`, `Panic`, and
`UnknownError`. `LibraryNotFound` reports a missing shared library, including
`RICEMATH_HELMHOLTZ_LIB` and the fallback path. Loading the module alone does
not load the library. Catch errors with `eval` and check `->isa`, as below;
rethrow unexpected exceptions.

C errors expose `status`, `kind`, `kind_name`, `field`, `reason` and zero-based
`position` (undefined when absent). Optional `expected`, `found`, `index`,
`expected_value`, and `found_value` are undefined unless the detail set bit is
present. Exceptions stringify to a message. Each call owns its error details;
there is no global last-error state.

## Lint and tests

`tools/gate.sh` checks Perl syntax (`perl -c`), module POD (`podchecker`),
perlcritic severity 3 with `perl/.perlcriticrc`, and unchanged perltidy output
with `perl/.perltidyrc`. It builds the C library and fixture replay stream and
runs `prove -I perl/lib -r perl/t`. Missing optional tools or Perl dependencies
are reported as SKIPPED. The full gate must end with `GATE GREEN`.
A lint exception must use `## no critic (Policy::Name) -- reason`.
No new dependency is needed for these tests.

`perl/t/20-docs.t` checks every exported name, the exact script block and each
output line. `perl/t/21-dist.t` copies `perl/` to an automatically cleaned temporary
directory outside the tree, then runs `perl Makefile.PL`, `make distcheck`, and
`make dist`. It skips with a reason when make is missing. It does not install or
upload the archive. The other tests compare fixture results and C error details
with the Rust core, including f32 bits.

## Example

Run `perl -Iperl/lib perl/examples/example.pl` from the repository root after
building the C library. Empty residual terms describe this synthetic ideal gas;
the empty ancillary sum demonstrates the critical-pressure endpoint only.

```perl
package main;
use strict;
use warnings;
use Carp                      qw(croak);
use Math::RiceMath::Helmholtz qw(alpha0 density_pt virial_b ancillary_pressure);

# Synthetic ideal gas: these constants do not describe a real fluid.
my $ideal = { a1 => 0, a2 => 0, c => 2.5, power => [], planck => [] };
my $fluid = {
    t_red      => 300,
    rho_red    => 1000,
    r          => 8.314,
    molar_mass => 0.028,
    t_crit     => 300,
    p_crit     => 1e6,
    rho_crit   => 1000,
    rho_max    => 5000,
    ideal      => $ideal,
    residual   => { power => [], gauss => [], nonanalytic => [] },
};
my $energy = alpha0( $ideal, 1, 1 );
printf "Reduced ideal energy: %.3f\n", $energy->{a};
my $point = Math::RiceMath::Helmholtz::state( $fluid, 300, 1 );
printf "Pressure: %.3f Pa\n",                       $point->{p};
printf "Vapor density: %.3f mol/m^3\n",             density_pt( $fluid, $point->{p}, 300, 1 );
printf "Second virial coefficient: %.3f m^3/mol\n", virial_b( $fluid, 300 );
printf "Ancillary pressure: %.3f Pa\n",             ancillary_pressure( [], 300, 1e6, 300 );

my $success = eval { Math::RiceMath::Helmholtz::state( $fluid, -1, 1 ); 1; };
if ( !$success ) {
    my $error = $@;
    croak $error if !ref $error || !$error->isa('Math::RiceMath::Helmholtz::Error::InvalidInput');
    printf "Caught InvalidInput: %s\n", $error->field;
}
1;
```

<!-- expected output of perl/examples/example.pl -->

```text
Reduced ideal energy: 0.000
Pressure: 2494.200 Pa
Vapor density: 1.000 mol/m^3
Second virial coefficient: 0.000 m^3/mol
Ancillary pressure: 1000000.000 Pa
Caught InvalidInput: t
```
