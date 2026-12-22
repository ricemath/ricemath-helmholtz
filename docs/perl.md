# Use ricemath-helmholtz from Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-helmholtz/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-helmholtz/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-helmholtz/blob/main/pyth <<cut 1645 chars by kit>>

This library helps you work out how a liquid or gas behaves.
You supply a model, which is a set of numbers and rules for one substance.
The library includes no data for real substances.
Engineers and scientists can use it to plan or check heating and cooling equipment.
For example, you can find the pressure in a closed tank when you know its temperature and how much gas it holds per unit of space.
You can also find when a liquid will boil.
Use a model whose range covers your conditions.

Density means the amount of substance per unit of space.
A coefficient is a number that sets part of a model.
A derivative tells how fast a result changes when an input changes.
See [Words to know](pages/functions.md#words-to-know) for the other technical terms used below.

`Math::RiceMath::Helmholtz` is the Perl module of this library. You need no knowledge of Rust to use it. The module has no data of real substances: you give the model of your substance as plain Perl hashrefs and arrayrefs. The module calls  <<cut 90 chars by kit>>

## Install

Use Perl 5.20 or later. The module needs FFI::Platypus 2.00 or later. It supports Linux, macOS and Windows.

Install the module from CPAN with `cpanm`:

```sh
cpanm Math::RiceMath::Helmholtz
```

The CPAN page is [Math::RiceMath::Helmholtz](https://metacpan.org/pod/Math::RiceMath::Helmholtz).

The module needs the compiled C library. Download a prebuilt library for your system from [the releases page](https://github.com/ricemath/ricemath-helmholtz/releases). Set `RICEMATH_HELMHOLTZ_LIB` to the absolute path of the shared library  <<cut 46 chars by kit>>

Import the functions that you need in your program like this: `use Math::RiceMath::Helmholtz qw(alpha0 density_pt);`. Without an import list the module exports nothing.

The [C library page](c-api.md) tells how to build the library from source.

## Quick start

The first program uses a made-up ideal gas. It prints five results and one caught error. It is the file `perl/examples/example.pl` of the repository.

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

The second program gives a negative temperature. The module throws an error object, and the program prints the field that is wrong.

```perl
use strict;
use warnings;
use Math::RiceMath::Helmholtz ();

my $fluid = {
    t_red      => 300,
    rho_red    => 1000,
    r          => 8.314,
    molar_mass => 0.028,
    t_crit     => 300,
    p_crit     => 1e6,
    rho_crit   => 1000,
    rho_max    => 5000,
    ideal      => { a1 => 0, a2 => 0, c => 2.5, power => [], planck => [] },
    residual   => { power => [], gauss => [], nonanalytic => [] },
};
my $ok = eval { Math::RiceMath::Helmholtz::state( $fluid, -1, 1 ); 1; };
if ( !$ok ) {
    my $error = $@;
    die $error if !ref $error || !$error->isa('Math::RiceMath::Helmholtz::Error::InvalidInput');
    print "Caught InvalidInput: ", $error->field, "\n";
}
```

```text
Caught InvalidInput: t
```

## Functions

Each function name below links to its section.
Each function has two forms. The name without a suffix uses 64-bit numbers.
The name with `_f32` uses 32-bit numbers. Each form has its own section below.
Limits that say "shared rules" are listed in the [shared input rules](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/pages/functions.md#shared-input-rules).
All values use molar SI units: kelvin (K), pascal (Pa), mole per cubic metre (mol/m³) and joule per mole (J/mol).
A result with fields is a hashref. A flat hashref holds the fields of a nested record with a prefix, for example `state_p`.

| Function | What it does |
| --- | --- |
| [`alpha0`](#alpha0) | Finds the ideal-gas part of a substance model and how it changes. |
| [`alpha0_f32`](#alpha0_f32) | Finds the ideal-gas part of a substance model and how it changes. |
| [`alphar`](#alphar) | Finds the energy change caused by interactions between molecules. |
| [`alphar_f32`](#alphar_f32) | Finds the energy change caused by interactions between molecules. |
| [`power_terms`](#power_terms) | Finds the contribution of power terms to energy and its rates of change. |
| [`power_terms_f32`](#power_terms_f32) | Finds the contribution of power terms to energy and its rates of change. |
| [`gauss_terms`](#gauss_terms) | Finds the contribution of bell-shaped terms to energy and its rates of change. |
| [`gauss_terms_f32`](#gauss_terms_f32) | Finds the contribution of bell-shaped terms to energy and its rates of change. |
| [`nonanalytic_terms`](#nonanalytic_terms) | Finds the contribution of critical-region terms to energy and its rates of change. |
| [`nonanalytic_terms_f32`](#nonanalytic_terms_f32) | Finds the contribution of critical-region terms to energy and its rates of change. |
| [`double_exp_terms`](#double_exp_terms) | Finds the contribution of density- and temperature-damped terms to energy and its rates of change. |
| [`double_exp_terms_f32`](#double_exp_terms_f32) | Finds the contribution of density- and temperature-damped terms to energy and its rates of change. |
| [`sinh_cosh_terms`](#sinh_cosh_terms) | Finds extra ideal-gas energy terms used by some substance models. |
| [`sinh_cosh_terms_f32`](#sinh_cosh_terms_f32) | Finds extra ideal-gas energy terms used by some substance models. |
| [`state`](#state) | Finds pressure and other properties when you know temperature and density. |
| [`state_f32`](#state_f32) | Finds pressure and other properties when you know temperature and density. |
| [`state_derived`](#state_derived) | Finds how a substance responds to changes in temperature and pressure. |
| [`state_derived_f32`](#state_derived_f32) | Finds how a substance responds to changes in temperature and pressure. |
| [`density_pt`](#density_pt) | Finds how much substance fits in a unit of space at a known pressure and temperature. |
| [`density_pt_f32`](#density_pt_f32) | Finds how much substance fits in a unit of space at a known pressure and temperature. |
| [`spinodal_densities`](#spinodal_densities) | Finds the density limits of the region where a uniform fluid loses mechanical stability. |
| [`spinodal_densities_f32`](#spinodal_densities_f32) | Finds the density limits of the region where a uniform fluid loses mechanical stability. |
| [`flash_pt`](#flash_pt) | Finds the stable state when you know pressure and temperature. |
| [`flash_pt_f32`](#flash_pt_f32) | Finds the stable state when you know pressure and temperature. |
| [`saturation_t`](#saturation_t) | Finds the pressure at which a liquid boils at a given temperature. |
| [`saturation_t_f32`](#saturation_t_f32) | Finds the pressure at which a liquid boils at a given temperature. |
| [`saturation_p`](#saturation_p) | Finds the boiling temperature at a given pressure. |
| [`saturation_p_f32`](#saturation_p_f32) | Finds the boiling temperature at a given pressure. |
| [`vaporization`](#vaporization) | Finds the heat needed to turn liquid into vapor at its boiling point. |
| [`vaporization_f32`](#vaporization_f32) | Finds the heat needed to turn liquid into vapor at its boiling point. |
| [`saturation_slopes`](#saturation_slopes) | Finds how liquid and vapor properties change as the boiling temperature changes. |
| [`saturation_slopes_f32`](#saturation_slopes_f32) | Finds how liquid and vapor properties change as the boiling temperature changes. |
| [`flash_ph`](#flash_ph) | Finds temperature and density from pressure and enthalpy. |
| [`flash_ph_f32`](#flash_ph_f32) | Finds temperature and density from pressure and enthalpy. |
| [`flash_ps`](#flash_ps) | Finds temperature and density from pressure and entropy. |
| [`flash_ps_f32`](#flash_ps_f32) | Finds temperature and density from pressure and entropy. |
| [`flash_tq`](#flash_tq) | Finds the properties of a boiling mixture when you know its temperature and vapor amount. |
| [`flash_tq_f32`](#flash_tq_f32) | Finds the properties of a boiling mixture when you know its temperature and vapor amount. |
| [`flash_pq`](#flash_pq) | Finds the properties of a boiling mixture when you know its pressure and vapor amount. |
| [`flash_pq_f32`](#flash_pq_f32) | Finds the properties of a boiling mixture when you know its pressure and vapor amount. |
| [`flash_trho`](#flash_trho) | Finds whether a given amount of fluid in a fixed space splits into liquid and vapor. |
| [`flash_trho_f32`](#flash_trho_f32) | Finds whether a given amount of fluid in a fixed space splits into liquid and vapor. |
| [`ancillary_pressure`](#ancillary_pressure) | Estimates boiling pressure from your fitted coefficients. |
| [`ancillary_pressure_f32`](#ancillary_pressure_f32) | Estimates boiling pressure from your fitted coefficients. |
| [`ancillary_liquid_density`](#ancillary_liquid_density) | Estimates boiling liquid density from your fitted coefficients. |
| [`ancillary_liquid_density_f32`](#ancillary_liquid_density_f32) | Estimates boiling liquid density from your fitted coefficients. |
| [`ancillary_vapor_density`](#ancillary_vapor_density) | Estimates boiling vapor density from your fitted coefficients. |
| [`ancillary_vapor_density_f32`](#ancillary_vapor_density_f32) | Estimates boiling vapor density from your fitted coefficients. |
| [`ancillary_pressure_dt`](#ancillary_pressure_dt) | Finds how a fitted boiling pressure changes with temperature. |
| [`ancillary_pressure_dt_f32`](#ancillary_pressure_dt_f32) | Finds how a fitted boiling pressure changes with temperature. |
| [`ancillary_liquid_density_dt`](#ancillary_liquid_density_dt) | Finds how a fitted boiling liquid density changes with temperature. |
| [`ancillary_liquid_density_dt_f32`](#ancillary_liquid_density_dt_f32) | Finds how a fitted boiling liquid density changes with temperature. |
| [`ancillary_vapor_density_dt`](#ancillary_vapor_density_dt) | Finds how a fitted boiling vapor density changes with temperature. |
| [`ancillary_vapor_density_dt_f32`](#ancillary_vapor_density_dt_f32) | Finds how a fitted boiling vapor density changes with temperature. |
| [`surface_tension`](#surface_tension) | Estimates the force along a liquid surface from your fitted data. |
| [`surface_tension_f32`](#surface_tension_f32) | Estimates the force along a liquid surface from your fitted data. |
| [`surface_tension_dt`](#surface_tension_dt) | Finds how surface tension changes as temper
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 193416 bytes)
