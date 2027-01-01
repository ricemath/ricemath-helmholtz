# Use ricemath-helmholtz from Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-helmholtz/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-helmholtz/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-helmholtz/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-helmholtz/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-helmholtz/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-helmholtz/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-helmholtz/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-helmholtz/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-helmholtz/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-helmholtz/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-helmholtz/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-helmholtz/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-helmholtz/blob/main/vb/README.md)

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

`Math::RiceMath::Helmholtz` is the Perl module of this library. You need no knowledge of Rust to use it. The module has no data of real substances: you give the model of your substance as plain Perl hashrefs and arrayrefs. The module calls the compiled C library of the project, so every result has the same bits as the Rust core.

## Install

Use Perl 5.20 or later. The module needs FFI::Platypus 2.00 or later. It supports Linux, macOS and Windows.

Install the module from CPAN with `cpanm`:

```sh
cpanm Math::RiceMath::Helmholtz
```

The CPAN page is [Math::RiceMath::Helmholtz](https://metacpan.org/pod/Math::RiceMath::Helmholtz).

The module needs the compiled C library. Download a prebuilt library for your system from [the releases page](https://github.com/ricemath/ricemath-helmholtz/releases). Set `RICEMATH_HELMHOLTZ_LIB` to the absolute path of the shared library file. Or install the library to a system path.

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
| [`reducing_gerg`](#reducing_gerg) | Mixture energy or reducing values with composition derivatives. |
| [`reducing_lj`](#reducing_lj) | Mixture energy or reducing values with composition derivatives. |
| [`mixture_alpha`](#mixture_alpha) | Mixture energy or reducing values with composition derivatives. |
| [`departure`](#departure) | Mixture energy or reducing values with composition derivatives. |
| [`mixture_alpha_departure`](#mixture_alpha_departure) | Mixture energy or reducing values with composition derivatives. |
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
| [`surface_tension_dt`](#surface_tension_dt) | Finds how surface tension changes as temperature rises. |
| [`surface_tension_dt_f32`](#surface_tension_dt_f32) | Finds how surface tension changes as temperature rises. |
| [`ancillary_temperature`](#ancillary_temperature) | Finds a boiling temperature from a fitted pressure curve. |
| [`ancillary_temperature_f32`](#ancillary_temperature_f32) | Finds a boiling temperature from a fitted pressure curve. |
| [`saturation_p_from_ancillary`](#saturation_p_from_ancillary) | Finds a boiling state at a known pressure with fitted curves to supply the starting values. |
| [`saturation_p_from_ancillary_f32`](#saturation_p_from_ancillary_f32) | Finds a boiling state at a known pressure with fitted curves to supply the starting values. |
| [`virial_b`](#virial_b) | Finds the first correction to ideal-gas behavior as density rises. |
| [`virial_b_f32`](#virial_b_f32) | Finds the first correction to ideal-gas behavior as density rises. |
| [`virial_c`](#virial_c) | Finds the next correction to ideal-gas behavior at low density. |
| [`virial_c_f32`](#virial_c_f32) | Finds the next correction to ideal-gas behavior at low density. |
| [`virial_b_dt`](#virial_b_dt) | Finds how the first low-density gas correction changes with temperature. |
| [`virial_b_dt_f32`](#virial_b_dt_f32) | Finds how the first low-density gas correction changes with temperature. |
| [`joule_thomson_zero_density`](#joule_thomson_zero_density) | Finds whether a very dilute gas cools or warms during a pressure drop at fixed enthalpy. |
| [`joule_thomson_zero_density_f32`](#joule_thomson_zero_density_f32) | Finds whether a very dilute gas cools or warms during a pressure drop at fixed enthalpy. |
| [`boyle_temperature`](#boyle_temperature) | Finds a temperature where the first low-density correction to ideal-gas behavior is zero. |
| [`boyle_temperature_f32`](#boyle_temperature_f32) | Finds a temperature where the first low-density correction to ideal-gas behavior is zero. |
| [`joule_thomson_inversion_zero_density`](#joule_thomson_inversion_zero_density) | Finds where a very dilute gas changes between cooling and warming during a pressure drop. |
| [`joule_thomson_inversion_zero_density_f32`](#joule_thomson_inversion_zero_density_f32) | Finds where a very dilute gas changes between cooling and warming during a pressure drop. |
| [`water_viscosity`](#water_viscosity) | Finds how strongly ordinary water resists flow, without the extra effect near its critical point. |
| [`water_viscosity_f32`](#water_viscosity_f32) | Finds how strongly ordinary water resists flow, without the extra effect near its critical point. |
| [`water_viscosity_enhanced`](#water_viscosity_enhanced) | Finds how strongly ordinary water resists flow, with the extra effect near its critical point. |
| [`water_viscosity_enhanced_f32`](#water_viscosity_enhanced_f32) | Finds how strongly ordinary water resists flow, with the extra effect near its critical point. |
| [`water_conductivity`](#water_conductivity) | Finds how well ordinary water conducts heat, without the extra effect near its critical point. |
| [`water_conductivity_f32`](#water_conductivity_f32) | Finds how well ordinary water conducts heat, without the extra effect near its critical point. |
| [`water_conductivity_enhanced`](#water_conductivity_enhanced) | Finds how well ordinary water conducts heat, with the extra effect near its critical point. |
| [`water_conductivity_enhanced_f32`](#water_conductivity_enhanced_f32) | Finds how well ordinary water conducts heat, with the extra effect near its critical point. |
| [`melting_pressure`](#melting_pressure) | Finds the pressure at which ordinary water ice melts at a given temperature. |
| [`melting_pressure_f32`](#melting_pressure_f32) | Finds the pressure at which ordinary water ice melts at a given temperature. |
| [`melting_range`](#melting_range) | Gives the lowest and highest temperature for which the melting curve of an ice form is valid. |
| [`melting_range_f32`](#melting_range_f32) | Gives the lowest and highest temperature for which the melting curve of an ice form is valid. |
| [`sublimation_pressure`](#sublimation_pressure) | Finds the pressure at which ordinary water ice Ih turns directly to vapor at a given temperature. |
| [`sublimation_pressure_f32`](#sublimation_pressure_f32) | Finds the pressure at which ordinary water ice Ih turns directly to vapor at a given temperature. |
| [`critical_point`](#critical_point) | Finds the critical point, where liquid and vapor become the same. |
| [`critical_point_f32`](#critical_point_f32) | Finds the critical point, where liquid and vapor become the same. |
| [`saturation_t_from_ancillary`](#saturation_t_from_ancillary) | Finds the liquid and vapor that coexist at a temperature, with starts from your fitted curves. |
| [`saturation_t_from_ancillary_f32`](#saturation_t_from_ancillary_f32) | Finds the liquid and vapor that coexist at a temperature, with starts from your fitted curves. |
| [`saturation_t_from_spinodal`](#saturation_t_from_spinodal) | Finds the liquid and vapor that coexist at a temperature without any start from you. |
| [`saturation_t_from_spinodal_f32`](#saturation_t_from_spinodal_f32) | Finds the liquid and vapor that coexist at a temperature without any start from you. |

Not in this language: Ideal::check, Residual::check, Fluid::check, Derivs::zero, Derivs::plus, Derivs::to_array, State::to_array, StateDerived::to_array, Float::from_f64, Float::to_f64, Float::from_u32, Float::abs, Float::sqrt, Float::exp, Float::exp_m1, Float::ln, Float::ln_1p, Float::powf, Float::powi, Float::mul_add, Float::is_finite, ancillary_liquid_density_batch, surface_tension_batch, batch_kernel, critical_point, saturation_t_from_ancillary, saturation_t_from_spinodal, gerg_terms, reducing_gerg, reducing_lj, mixture_alpha, departure, mixture_alpha_departure

The batch functions are in the Rust library only.

### Data for the examples

Copy this data block before any function example below.
Each example uses a full module name, so you do not need to import a function.
Each call prints the output shown below it. The output is rounded to six significant digits.
The fluid is made up. It is not a real substance.

```perl
use strict;
use warnings;
use Math::RiceMath::Helmholtz ();

# A made-up fluid. It has no data of a real substance.
my $fluid = {
    t_red      => 400.0,
    rho_red    => 5000.0,
    r          => 8.314462618,
    molar_mass => 0.05,
    t_crit     => 404.45,
    p_crit     => 5036424.5,
    rho_crit   => 5178.6,
    rho_max    => 30000.0,
    ideal      => {
        a1     => -3.0,
        a2     => 4.5,
        c      => 2.5,
        power  => [{
                n => 0.0,
                t => 0.0,
            }],
        planck => [
            {
                v     => 1.2,
                theta => 1.8,
            },
            {
                v     => 0.6,
                theta => 4.7,
            },
        ],
    },
    residual   => {
        power       => [
            {
                n     => 0.35,
                d     => 1,
                t     => 0.25,
                l     => 0,
                gamma => 0.0,
            },
            {
                n     => -1.73,
                d     => 1,
                t     => 1.5,
                l     => 0,
                gamma => 0.0,
            },
            {
                n     => 0.48,
                d     => 2,
                t     => 1.0,
                l     => 0,
                gamma => 0.0,
            },
            {
                n     => -0.0993,
                d     => 3,
                t     => 0.0,
                l     => 0,
                gamma => 0.0,
            },
            {
                n     => 0.001,
                d     => 8,
                t     => 0.0,
                l     => 0,
                gamma => 0.0,
            },
            {
                n     => -0.04,
                d     => 2,
                t     => 2.0,
                l     => 1,
                gamma => 1.0,
            },
            {
                n     => 0.015,
                d     => 3,
                t     => 3.0,
                l     => 2,
                gamma => 1.0,
            },
            {
                n     => -0.002,
                d     => 1,
                t     => 4.0,
                l     => 3,
                gamma => 1.3,
            },
        ],
        gauss       => [],
        nonanalytic => [],
    },
};
my $ideal = $fluid->{ideal};
my $res   = $fluid->{residual};
my $power = $res->{power};
my $gauss = [{
        n       => 0.1,
        d       => 2,
        t       => 1.0,
        eta     => 1.0,
        beta    => 1.0,
        gamma   => 1.0,
        epsilon => 1.0,
    }];
my $nonanalytic = [{
        n     => -0.1,
        a     => 3.5,
        b     => 0.85,
        beta  => 0.3,
        big_a => 0.32,
        big_b => 0.2,
        big_c => 28.0,
        big_d => 700.0,
    }];
my $double_exp = [{
        n  => 0.1,
        d  => 1,
        t  => 1.0,
        ld => 2,
        gd => 1.0,
        lt => 2,
        gt => 1.0,
    }];
my $hyperbolic = [{
        v     => 1.0,
        theta => 2.0,
    }];
my $fit = [
    {
        n => -7.0,
        t => 1.0,
    },
    {
        n => 1.5,
        t => 1.5,
    },
];
my $liquid_fit = [
    {
        n => 1.0,
        t => 0.35,
    },
    {
        n => 0.5,
        t => 1.0,
    },
];
my $vapor_fit = [{
        n => -4.0,
        t => 0.5,
    }];
```

### `alpha0`

- **In plain words:** Finds the ideal-gas part of a substance model and how it changes. Use it when you need to combine energy contributions yourself.

- **Call:** `Math::RiceMath::Helmholtz::alpha0( $ideal, $delta, $tau )` returns a hashref. The twin `alpha0_f32` takes the same arguments and calculates in 32-bit floats. Import the name with `use Math::RiceMath::Helmholtz qw(alpha0);`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `ideal` | hashref | none | Hashref with the ideal-gas coefficients `a1`, `a2`, `c`, `power` and `planck`. | coefficients with the shared ideal rules |
  | `delta` | numeric scalar | none | Reduced density (density divided by `rho_red`). | finite reduced density > 0, without units |
  | `tau` | numeric scalar | none | Reduced inverse temperature (`t_red` divided by temperature). | finite reduced inverse temperature > 0, without units |

- **Result:** A hashref with the keys `a`, `a_d`, `a_t`, `a_dd`, `a_dt`, `a_tt`. It holds reduced energy and its five plain partial derivatives, all without units.

- **Errors:** An input breaks its stated rules (`Math::RiceMath::Helmholtz::Error::InvalidInput`), or a value or derivative is not finite (`Math::RiceMath::Helmholtz::Error::NoValue`).
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $out = Math::RiceMath::Helmholtz::alpha0( $ideal, 0.8, 1.2 );
  printf "a=%.6g a_d=%.6g a_t=%.6g a_dd=%.6g\n", $out->{a}, $out->{a_d}, $out->{a_t}, $out->{a_dd};
  printf "a_dt=%.6g a_tt=%.6g\n", $out->{a_dt}, $out->{a_tt};
  ```

  ```text
  a=2.48348 a_d=1.25 a_t=6.87496 a_dd=-1.5625
  a_dt=0 a_tt=-2.35644
  ```

- **Method:** Adds the logarithm, power and Planck-Einstein contributions with forms that preserve precision for small values.

### `alpha0_f32`

- **In plain words:** Finds the ideal-gas part of a substance model and how it changes. Use it when you need to combine energy contributions yourself.

- **Call:** `Math::RiceMath::Helmholtz::alpha0_f32( $ideal, $delta, $tau )` returns a hashref. This function rounds inputs and calculates in 32-bit floats. Use the unsuffixed function for more precision.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `ideal` | hashref | none | Hashref with the ideal-gas coefficients `a1`, `a2`, `c`, `power` and `planck`. | coefficients with the shared ideal rules |
  | `delta` | numeric scalar | none | Reduced density (density divided by `rho_red`). | finite reduced density > 0, without units |
  | `tau` | numeric scalar | none | Reduced inverse temperature (`t_red` divided by temperature). | finite reduced inverse temperature > 0, without units |

- **Result:** A hashref with the keys `a`, `a_d`, `a_t`, `a_dd`, `a_dt`, `a_tt`. It holds reduced energy and its five plain partial derivatives, all without units.

- **Errors:** An input breaks its stated rules (`Math::RiceMath::Helmholtz::Error::InvalidInput`), or a value or derivative is not finite (`Math::RiceMath::Helmholtz::Error::NoValue`).
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $out = Math::RiceMath::Helmholtz::alpha0_f32( $ideal, 0.8, 1.2 );
  printf "a=%.6g a_d=%.6g a_t=%.6g a_dd=%.6g\n", $out->{a}, $out->{a_d}, $out->{a_t}, $out->{a_dd};
  printf "a_dt=%.6g a_tt=%.6g\n", $out->{a_dt}, $out->{a_tt};
  ```

  ```text
  a=2.48348 a_d=1.25 a_t=6.87496 a_dd=-1.5625
  a_dt=0 a_tt=-2.35644
  ```

- **Method:** Adds the logarithm, power and Planck-Einstein contributions with forms that preserve precision for small values.

### `alphar`

- **In plain words:** Finds the energy change caused by interactions between molecules. Use it with the ideal-gas part to build the full model.

- **Call:** `Math::RiceMath::Helmholtz::alphar( $res, $delta, $tau )` returns a hashref. The twin `alphar_f32` takes the same arguments and calculates in 32-bit floats. Import the name with `use Math::RiceMath::Helmholtz qw(alphar);`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `res` | hashref | none | Hashref with the residual term lists `power`, `gauss` and `nonanalytic`. | coefficients with the shared residual rules |
  | `delta` | numeric scalar | none | Reduced density (density divided by `rho_red`). | finite reduced density >= 0, without units |
  | `tau` | numeric scalar | none | Reduced inverse temperature (`t_red` divided by temperature). | finite reduced inverse temperature > 0, without units |

- **Result:** A hashref with the keys `a`, `a_d`, `a_t`, `a_dd`, `a_dt`, `a_tt`. Its keys are described under [`alpha0`](#alpha0). It holds reduced energy and its five plain partial derivatives, all without units.

- **Errors:** An input breaks its stated rules (`Math::RiceMath::Helmholtz::Error::InvalidInput`), or a value or derivative is not finite (`Math::RiceMath::Helmholtz::Error::NoValue`). Non-analytic terms also fail where their internal critical factor is zero, including `delta = tau = 1`.
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $out = Math::RiceMath::Helmholtz::alphar( $res, 0.8, 1.2 );
  printf "a=%.6g a_d=%.6g a_t=%.6g a_dd=%.6g\n", $out->{a}, $out->{a_d}, $out->{a_t}, $out->{a_dd};
  printf "a_dt=%.6g a_tt=%.6g\n", $out->{a_dt}, $out->{a_tt};
  ```

  ```text
  a=-1.21956 a_d=-1.18288 a_t=-1.92169 a_dd=0.700741
  a_dt=-1.99508 a_tt=-0.993777
  ```

- **Method:** Adds the power and Gaussian sums, then adds the non-analytic sum.

### `alphar_f32`

- **In plain words:** Finds the energy change caused by interactions between molecules. Use it with the ideal-gas part to build the full model.

- **Call:** `Math::RiceMath::Helmholtz::alphar_f32( $res, $delta, $tau )` returns a hashref. This function rounds inputs and calculates in 32-bit floats. Use the unsuffixed function for more precision.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `res` | hashref | none | Hashref with the residual term lists `power`, `gauss` and `nonanalytic`. | coefficients with the shared residual rules |
  | `delta` | numeric scalar | none | Reduced density (density divided by `rho_red`). | finite reduced density >= 0, without units |
  | `tau` | numeric scalar | none | Reduced inverse temperature (`t_red` divided by temperature). | finite reduced inverse temperature > 0, without units |

- **Result:** A hashref with the keys `a`, `a_d`, `a_t`, `a_dd`, `a_dt`, `a_tt`. Its keys are described under [`alpha0`](#alpha0). It holds reduced energy and its five plain partial derivatives, all without units.

- **Errors:** An input breaks its stated rules (`Math::RiceMath::Helmholtz::Error::InvalidInput`), or a value or derivative is not finite (`Math::RiceMath::Helmholtz::Error::NoValue`). Non-analytic terms also fail where their internal critical factor is zero, including `delta = tau = 1`.
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $out = Math::RiceMath::Helmholtz::alphar_f32( $res, 0.8, 1.2 );
  printf "a=%.6g a_d=%.6g a_t=%.6g a_dd=%.6g\n", $out->{a}, $out->{a_d}, $out->{a_t}, $out->{a_dd};
  printf "a_dt=%.6g a_tt=%.6g\n", $out->{a_dt}, $out->{a_tt};
  ```

  ```text
  a=-1.21956 a_d=-1.18288 a_t=-1.92169 a_dd=0.700741
  a_dt=-1.99508 a_tt=-0.993777
  ```

- **Method:** Adds the power and Gaussian sums, then adds the non-analytic sum.

### `power_terms`

- **In plain words:** Finds the contribution of power terms to energy and its rates of change. Use it when your model needs this term kind on its own.

- **Call:** `Math::RiceMath::Helmholtz::power_terms( $terms, $delta, $tau )` returns a hashref. The twin `power_terms_f32` takes the same arguments and calculates in 32-bit floats. Import the name with `use Math::RiceMath::Helmholtz qw(power_terms);`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `terms` | arrayref of hashrefs | none | Arrayref of hashrefs, one for each term. | a list with no units; finite `n, t`, integer `1 <= d <= 64`, integer `0 <= l <= 64`, and finite positive `gamma` if `l > 0` |
  | `delta` | numeric scalar | none | Reduced density (density divided by `rho_red`). | finite reduced density >= 0, without units |
  | `tau` | numeric scalar | none | Reduced inverse temperature (`t_red` divided by temperature). | finite reduced inverse temperature > 0, without units |

- **Result:** A hashref with the keys `a`, `a_d`, `a_t`, `a_dd`, `a_dt`, `a_tt`. Its keys are described under [`alpha0`](#alpha0). It holds reduced energy and its five plain partial derivatives, all without units. An empty list gives six zeros.

- **Errors:** An input breaks its stated rules (`Math::RiceMath::Helmholtz::Error::InvalidInput`), or a value or derivative is not finite (`Math::RiceMath::Helmholtz::Error::NoValue`).
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $out = Math::RiceMath::Helmholtz::power_terms( $power, 0.8, 1.2 );
  printf "a=%.6g a_d=%.6g a_t=%.6g a_dd=%.6g\n", $out->{a}, $out->{a_d}, $out->{a_t}, $out->{a_dd};
  printf "a_dt=%.6g a_tt=%.6g\n", $out->{a_dt}, $out->{a_tt};
  ```

  ```text
  a=-1.21956 a_d=-1.18288 a_t=-1.92169 a_dd=0.700741
  a_dt=-1.99508 a_tt=-0.993777
  ```

- **Method:** Evaluates each term and its expanded derivatives, then adds them in list order.

### `power_terms_f32`

- **In plain words:** Finds the contribution of power terms to energy and its rates of change. Use it when your model needs this term kind on its own.

- **Call:** `Math::RiceMath::Helmholtz::power_terms_f32( $terms, $delta, $tau )` returns a hashref. This function rounds inputs and calculates in 32-bit floats. Use the unsuffixed function for more precision.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `terms` | arrayref of hashrefs | none | Arrayref of hashrefs, one for each term. | a list with no units; finite `n, t`, integer `1 <= d <= 64`, integer `0 <= l <= 64`, and finite positive `gamma` if `l > 0` |
  | `delta` | numeric scalar | none | Reduced density (density divided by `rho_red`). | finite reduced density >= 0, without units |
  | `tau` | numeric scalar | none | Reduced inverse temperature (`t_red` divided by temperature). | finite reduced inverse temperature > 0, without units |

- **Result:** A hashref with the keys `a`, `a_d`, `a_t`, `a_dd`, `a_dt`, `a_tt`. Its keys are described under [`alpha0`](#alpha0). It holds reduced energy and its five plain partial derivatives, all without units. An empty list gives six zeros.

- **Errors:** An input breaks its stated rules (`Math::RiceMath::Helmholtz::Error::InvalidInput`), or a value or derivative is not finite (`Math::RiceMath::Helmholtz::Error::NoValue`).
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $out = Math::RiceMath::Helmholtz::power_terms_f32( $power, 0.8, 1.2 );
  printf "a=%.6g a_d=%.6g a_t=%.6g a_dd=%.6g\n", $out->{a}, $out->{a_d}, $out->{a_t}, $out->{a_dd};
  printf "a_dt=%.6g a_tt=%.6g\n", $out->{a_dt}, $out->{a_tt};
  ```

  ```text
  a=-1.21956 a_d=-1.18288 a_t=-1.92169 a_dd=0.700741
  a_dt=-1.99508 a_tt=-0.993777
  ```

- **Method:** Evaluates each term and its expanded derivatives, then adds them in list order.

### `gauss_terms`

- **In plain words:** Finds the contribution of bell-shaped terms to energy and its rates of change. Use it when your model needs this term kind on its own.

- **Call:** `Math::RiceMath::Helmholtz::gauss_terms( $terms, $delta, $tau )` returns a hashref. The twin `gauss_terms_f32` takes the same arguments and calculates in 32-bit floats. Import the name with `use Math::RiceMath::Helmholtz qw(gauss_terms);`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `terms` | arrayref of hashrefs | none | Arrayref of hashrefs, one for each term. | a list with no units; finite fields, integer `1 <= d <= 64`, and `eta, beta >= 0` |
  | `delta` | numeric scalar | none | Reduced density (density divided by `rho_red`). | finite reduced density >= 0, without units |
  | `tau` | numeric scalar | none | Reduced inverse temperature (`t_red` divided by temperature). | finite reduced inverse temperature > 0, without units |

- **Result:** A hashref with the keys `a`, `a_d`, `a_t`, `a_dd`, `a_dt`, `a_tt`. Its keys are described under [`alpha0`](#alpha0). It holds reduced energy and its five plain partial derivatives, all without units. An empty list gives six zeros.

- **Errors:** An input breaks its stated rules (`Math::RiceMath::Helmholtz::Error::InvalidInput`), or a value or derivative is not finite (`Math::RiceMath::Helmholtz::Error::NoValue`).
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $out = Math::RiceMath::Helmholtz::gauss_terms( $gauss, 0.8, 1.2 );
  printf "a=%.6g a_d=%.6g a_t=%.6g a_dd=%.6g\n", $out->{a}, $out->{a_d}, $out->{a_t}, $out->{a_dd};
  printf "a_dt=%.6g a_tt=%.6g\n", $out->{a_dt}, $out->{a_tt};
  ```

  ```text
  a=0.0708953 a_d=0.205596 a_t=0.0307213 a_dd=0.232891
  a_dt=0.0890918 a_tt=-0.177711
  ```

- **Method:** Evaluates each term and its expanded derivatives, then adds them in list order.

### `gauss_terms_f32`

- **In plain words:** Finds the contribution of bell-shaped terms to energy and its rates of change. Use it when your model needs this term kind on its own.

- **Call:** `Math::RiceMath::Helmholtz::gauss_terms_f32( $terms, $delta, $tau )` returns a hashref. This function rounds inputs and calculates in 32-bit floats. Use the unsuffixed function for more precision.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `terms` | arrayref of hashrefs | none | Arrayref of hashrefs, one for each term. | a list with no units; finite fields, integer `1 <= d <= 64`, and `eta, beta >= 0` |
  | `delta` | numeric scalar | none | Reduced density (density divided by `rho_red`). | finite reduced density >= 0, without units |
  | `tau` | numeric scalar | none | Reduced inverse temperature (`t_red` divided by temperature). | finite reduced inverse temperature > 0, without units |

- **Result:** A hashref with the keys `a`, `a_d`, `a_t`, `a_dd`, `a_dt`, `a_tt`. Its keys are described under [`alpha0`](#alpha0). It holds reduced energy and its five plain partial derivatives, all without units. An empty list gives six zeros.

- **Errors:** An input breaks its stated rules (`Math::RiceMath::Helmholtz::Error::InvalidInput`), or a value or derivative is not finite (`Math::RiceMath::Helmholtz::Error::NoValue`).
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $out = Math::RiceMath::Helmholtz::gauss_terms_f32( $gauss, 0.8, 1.2 );
  printf "a=%.6g a_d=%.6g a_t=%.6g a_dd=%.6g\n", $out->{a}, $out->{a_d}, $out->{a_t}, $out->{a_dd};
  printf "a_dt=%.6g a_tt=%.6g\n", $out->{a_dt}, $out->{a_tt};
  ```

  ```text
  a=0.0708953 a_d=0.205596 a_t=0.0307213 a_dd=0.232891
  a_dt=0.0890918 a_tt=-0.177711
  ```

- **Method:** Evaluates each term and its expanded derivatives, then adds them in list order.

### `nonanalytic_terms`

- **In plain words:** Finds the contribution of critical-region terms to energy and its rates of change. Use it when your model needs this term kind on its own.

- **Call:** `Math::RiceMath::Helmholtz::nonanalytic_terms( $terms, $delta, $tau )` returns a hashref. The twin `nonanalytic_terms_f32` takes the same arguments and calculates in 32-bit floats. Import the name with `use Math::RiceMath::Helmholtz qw(nonanalytic_terms);`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `terms` | arrayref of hashrefs | none | Arrayref of hashrefs, one for each term. | a list with no units; finite fields, `a >= 1`, `b > 0`, `0 < beta <= 1/2`, and positive `big_a, big_b, big_c, big_d` |
  | `delta` | numeric scalar | none | Reduced density (density divided by `rho_red`). | finite reduced density >= 0, without units |
  | `tau` | numeric scalar | none | Reduced inverse temperature (`t_red` divided by temperature). | finite reduced inverse temperature > 0, without units |

- **Result:** A hashref with the keys `a`, `a_d`, `a_t`, `a_dd`, `a_dt`, `a_tt`. Its keys are described under [`alpha0`](#alpha0). It holds reduced energy and its five plain partial derivatives, all without units. An empty list gives six zeros.

- **Errors:** An input breaks its stated rules (`Math::RiceMath::Helmholtz::Error::InvalidInput`), or a value or derivative is not finite (`Math::RiceMath::Helmholtz::Error::NoValue`). A zero internal critical factor, including `delta = tau = 1`, gives `Math::RiceMath::Helmholtz::Error::NoValue`.
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $out = Math::RiceMath::Helmholtz::nonanalytic_terms( $nonanalytic, 0.8, 1.2 );
  printf "a=%.6g a_d=%.6g a_t=%.6g a_dd=%.6g\n", $out->{a}, $out->{a_d}, $out->{a_t}, $out->{a_dd};
  printf "a_dt=%.6g a_tt=%.6g\n", $out->{a_dt}, $out->{a_tt};
  ```

  ```text
  a=-1.15521e-15 a_d=-1.4627e-14 a_t=3.13567e-13 a_dd=-1.15864e-13
  a_dt=3.97153e-12 a_tt=-8.34464e-11
  ```

- **Method:** Evaluates each term and its expanded derivatives, then adds them in list order.

### `nonanalytic_terms_f32`

- **In plain words:** Finds the contribution of critical-region terms to energy and its rates of change. Use it when your model needs this term kind on its own.

- **Call:** `Math::RiceMath::Helmholtz::nonanalytic_terms_f32( $terms, $delta, $tau )` returns a hashref. This function rounds inputs and calculates in 32-bit floats. Use the unsuffixed function for more precision.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `terms` | arrayref of hashrefs | none | Arrayref of hashrefs, one for each term. | a list with no units; finite fields, `a >= 1`, `b > 0`, `0 < beta <= 1/2`, and positive `big_a, big_b, big_c, big_d` |
  | `delta` | numeric scalar | none | Reduced density (density divided by `rho_red`). | finite reduced density >= 0, without units |
  | `tau` | numeric scalar | none | Reduced inverse temperature (`t_red` divided by temperature). | finite reduced inverse temperature > 0, without units |

- **Result:** A hashref with the keys `a`, `a_d`, `a_t`, `a_dd`, `a_dt`, `a_tt`. Its keys are described under [`alpha0`](#alpha0). It holds reduced energy and its five plain partial derivatives, all without units. An empty list gives six zeros.

- **Errors:** An input breaks its stated rules (`Math::RiceMath::Helmholtz::Error::InvalidInput`), or a value or derivative is not finite (`Math::RiceMath::Helmholtz::Error::NoValue`). A zero internal critical factor, including `delta = tau = 1`, gives `Math::RiceMath::Helmholtz::Error::NoValue`.
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $out = Math::RiceMath::Helmholtz::nonanalytic_terms_f32( $nonanalytic, 0.8, 1.2 );
  printf "a=%.6g a_d=%.6g a_t=%.6g a_dd=%.6g\n", $out->{a}, $out->{a_d}, $out->{a_t}, $out->{a_dd};
  printf "a_dt=%.6g a_tt=%.6g\n", $out->{a_dt}, $out->{a_tt};
  ```

  ```text
  a=-1.1552e-15 a_d=-1.46268e-14 a_t=3.13563e-13 a_dd=-1.15862e-13
  a_dt=3.97147e-12 a_tt=-8.34453e-11
  ```

- **Method:** Evaluates each term and its expanded derivatives, then adds them in list order.

### `double_exp_terms`

- **In plain words:** Finds the contribution of density- and temperature-damped terms to energy and its rates of change. Use it when your model needs this term kind on its own.

- **Call:** `Math::RiceMath::Helmholtz::double_exp_terms( $terms, $delta, $tau )` returns a hashref. The twin `double_exp_terms_f32` takes the same arguments and calculates in 32-bit floats. Import the name with `use Math::RiceMath::Helmholtz qw(double_exp_terms);`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `terms` | arrayref of hashrefs | none | Arrayref of hashrefs, one for each term. | a list with no units; finite `n, t`, integers `d, ld` from 1 to 64, positive integer `lt` up to the `u32` limit, and finite positive `gd, gt` |
  | `delta` | numeric scalar | none | Reduced density (density divided by `rho_red`). | finite reduced density >= 0, without units |
  | `tau` | numeric scalar | none | Reduced inverse temperature (`t_red` divided by temperature). | finite reduced inverse temperature > 0, without units |

- **Result:** A hashref with the keys `a`, `a_d`, `a_t`, `a_dd`, `a_dt`, `a_tt`. Its keys are described under [`alpha0`](#alpha0). It holds reduced energy and its five plain partial derivatives, all without units. An empty list gives six zeros.

- **Errors:** An input breaks its stated rules (`Math::RiceMath::Helmholtz::Error::InvalidInput`), or a value or derivative is not finite (`Math::RiceMath::Helmholtz::Error::NoValue`).
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $out = Math::RiceMath::Helmholtz::double_exp_terms( $double_exp, 0.8, 1.2 );
  printf "a=%.6g a_d=%.6g a_t=%.6g a_dd=%.6g\n", $out->{a}, $out->{a_d}, $out->{a_t}, $out->{a_dd};
  printf "a_dt=%.6g a_tt=%.6g\n", $out->{a_dt}, $out->{a_tt};
  ```

  ```text
  a=0.0119933 a_d=-0.00419766 a_t=-0.0187895 a_dd=-0.041257
  a_dt=0.00657633 a_tt=-0.00287839
  ```

- **Method:** Evaluates each term and its expanded derivatives, then adds them in list order.

### `double_exp_terms_f32`

- **In plain words:** Finds the contribution of density- and temperature-damped terms to energy and its rates of change. Use it when your model needs this term kind on its own.

- **Call:** `Math::RiceMath::Helmholtz::double_exp_terms_f32( $terms, $delta, $tau )` returns a hashref. This function rounds inputs and calculates in 32-bit floats. Use the unsuffixed function for more precision.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `terms` | arrayref of hashrefs | none | Arrayref of hashrefs, one for each term. | a list with no units; finite `n, t`, integers `d, ld` from 1 to 64, positive integer `lt` up to the `u32` limit, and finite positive `gd, gt` |
  | `delta` | numeric scalar | none | Reduced density (density divided by `rho_red`). | finite reduced density >= 0, without units |
  | `tau` | numeric scalar | none | Reduced inverse temperature (`t_red` divided by temperature). | finite reduced inverse temperature > 0, without units |

- **Result:** A hashref with the keys `a`, `a_d`, `a_t`, `a_dd`, `a_dt`, `a_tt`. Its keys are described under [`alpha0`](#alpha0). It holds reduced energy and its five plain partial derivatives, all without units. An empty list gives six zeros.

- **Errors:** An input breaks its stated rules (`Math::RiceMath::Helmholtz::Error::InvalidInput`), or a value or derivative is not finite (`Math::RiceMath::Helmholtz::Error::NoValue`).
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $out = Math::RiceMath::Helmholtz::double_exp_terms_f32( $double_exp, 0.8, 1.2 );
  printf "a=%.6g a_d=%.6g a_t=%.6g a_dd=%.6g\n", $out->{a}, $out->{a_d}, $out->{a_t}, $out->{a_dd};
  printf "a_dt=%.6g a_tt=%.6g\n", $out->{a_dt}, $out->{a_tt};
  ```

  ```text
  a=0.0119933 a_d=-0.00419766 a_t=-0.0187895 a_dd=-0.0412569
  a_dt=0.00657633 a_tt=-0.00287839
  ```

- **Method:** Evaluates each term and its expanded derivatives, then adds them in list order.

### `sinh_cosh_terms`

- **In plain words:** Finds extra ideal-gas energy terms used by some substance models. Add the result to the usual ideal-gas part when your model calls for these terms.

- **Call:** `Math::RiceMath::Helmholtz::sinh_cosh_terms( $sinh, $cosh, $tau )` returns a hashref. The twin `sinh_cosh_terms_f32` takes the same arguments and calculates in 32-bit floats. Import the name with `use Math::RiceMath::Helmholtz qw(sinh_cosh_terms);`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `sinh` | arrayref of hashrefs | none | List of mappings with `v` and `theta`. | lists of coefficients without units, each with finite `v` and finite positive `theta` |
  | `cosh` | arrayref of hashrefs | none | List of mappings with `v` and `theta`. | lists of coefficients without units, each with finite `v` and finite positive `theta` |
  | `tau` | numeric scalar | none | Reduced inverse temperature (`t_red` divided by temperature). | finite reduced inverse temperature > 0, without units |

- **Result:** A hashref with the keys `a`, `a_d`, `a_t`, `a_dd`, `a_dt`, `a_tt`. Its keys are described under [`alpha0`](#alpha0). It holds reduced energy and its five plain partial derivatives, all without units. Density derivatives are zero; empty lists give zeros.

- **Errors:** An input breaks its stated rules (`Math::RiceMath::Helmholtz::Error::InvalidInput`), or a value or derivative is not finite (`Math::RiceMath::Helmholtz::Error::NoValue`).
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $out = Math::RiceMath::Helmholtz::sinh_cosh_terms( $hyperbolic, $hyperbolic, 1.2 );
  printf "a=%.6g a_d=%.6g a_t=%.6g a_dd=%.6g\n", $out->{a}, $out->{a_d}, $out->{a_t}, $out->{a_dd};
  printf "a_dt=%.6g a_tt=%.6g\n", $out->{a_dt}, $out->{a_tt};
  ```

  ```text
  a=-0.0164599 a_d=0 a_t=0.0658424 a_dd=0
  a_dt=0 a_tt=-0.263405
  ```

- **Method:** Adds hyperbolic sine terms, then negative hyperbolic cosine terms, using decaying exponentials to avoid overflow.

### `sinh_cosh_terms_f32`

- **In plain words:** Finds extra ideal-gas energy terms used by some substance models. Add the result to the usual ideal-gas part when your model calls for these terms.

- **Call:** `Math::RiceMath::Helmholtz::sinh_cosh_terms_f32( $sinh, $cosh, $tau )` returns a hashref. This function rounds inputs and calculates in 32-bit floats. Use the unsuffixed function for more precision.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `sinh` | arrayref of hashrefs | none | List of mappings with `v` and `theta`. | lists of coefficients without units, each with finite `v` and finite positive `theta` |
  | `cosh` | arrayref of hashrefs | none | List of mappings with `v` and `theta`. | lists of coefficients without units, each with finite `v` and finite positive `theta` |
  | `tau` | numeric scalar | none | Reduced inverse temperature (`t_red` divided by temperature). | finite reduced inverse temperature > 0, without units |

- **Result:** A hashref with the keys `a`, `a_d`, `a_t`, `a_dd`, `a_dt`, `a_tt`. Its keys are described under [`alpha0`](#alpha0). It holds reduced energy and its five plain partial derivatives, all without units. Density derivatives are zero; empty lists give zeros.

- **Errors:** An input breaks its stated rules (`Math::RiceMath::Helmholtz::Error::InvalidInput`), or a value or derivative is not finite (`Math::RiceMath::Helmholtz::Error::NoValue`).
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $out = Math::RiceMath::Helmholtz::sinh_cosh_terms_f32( $hyperbolic, $hyperbolic, 1.2 );
  printf "a=%.6g a_d=%.6g a_t=%.6g a_dd=%.6g\n", $out->{a}, $out->{a_d}, $out->{a_t}, $out->{a_dd};
  printf "a_dt=%.6g a_tt=%.6g\n", $out->{a_dt}, $out->{a_tt};
  ```

  ```text
  a=-0.0164599 a_d=0 a_t=0.0658424 a_dd=0
  a_dt=0 a_tt=-0.263405
  ```

- **Method:** Adds hyperbolic sine terms, then negative hyperbolic cosine terms, using decaying exponentials to avoid overflow.

### `state`

- **In plain words:** Finds pressure and other properties when you know temperature and density. For example, use it to check the pressure of gas in a closed tank.

- **Call:** `Math::RiceMath::Helmholtz::state( $fluid, $t, $rho )` returns a hashref. The twin `state_f32` takes the same arguments and calculates in 32-bit floats. Call `state` by its full name, because `state` is also a Perl keyword.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `fluid` | hashref | none | Hashref with the fields `t_red`, `rho_red`, `r`, `molar_mass`, `t_crit`, `p_crit`, `rho_crit`, `rho_max`, `ideal` and `residual`. | a model under the shared fluid rules |
  | `t` | numeric scalar | K | Temperature. | finite temperature > 0 K |
  | `rho` | numeric scalar | mol/m³ | Molar density. | finite molar density > 0 mol/m³ (no `rho_max` check here) |

- **Result:** A hashref with the keys `p`, `z`, `u`, `h`, `s`, `a`, `g`, `cv`, `cp`, `w`, `dp_drho`, `dp_dt`, `ln_phi`. `p` in Pa; `z` without units; `u, h, a, g` in J/mol; `s, cv, cp` in J/(mol K); `w` in m/s; `dp_drho` in Pa m³/mol; `dp_dt` in Pa/K; `ln_phi` without units.

- **Errors:** A fluid field or input is invalid (`Math::RiceMath::Helmholtz::Error::InvalidInput`); pressure or its density slope is non-positive, squared sound speed is non-positive, or any required value is not finite (`Math::RiceMath::Helmholtz::Error::NoValue`).
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $out = Math::RiceMath::Helmholtz::state( $fluid, 202.2, 0.5 );
  printf "p=%.6g z=%.6g u=%.6g h=%.6g\n", $out->{p}, $out->{z}, $out->{u}, $out->{h};
  printf "s=%.6g a=%.6g g=%.6g cv=%.6g\n", $out->{s}, $out->{a}, $out->{g}, $out->{cv};
  printf "cp=%.6g w=%.6g dp_drho=%.6g dp_dt=%.6g\n", $out->{cp}, $out->{w}, $out->{dp_drho}, $out->{dp_dt};
  printf "ln_phi=%.6g\n", $out->{ln_phi};
  ```

  ```text
  p=840.22 z=0.999557 u=19378.7 h=21059.2
  s=109.457 a=-2753.5 g=-1073.06 cv=24.6371
  cp=32.9637 w=212.008 dp_drho=1679.7 dp_dt=4.1584
  ln_phi=-0.000442802
  ```

- **Method:** Computes ideal and residual energy derivatives, then applies the thermodynamic property relations.

### `state_f32`

- **In plain words:** Finds pressure and other properties when you know temperature and density. For example, use it to check the pressure of gas in a closed tank.

- **Call:** `Math::RiceMath::Helmholtz::state_f32( $fluid, $t, $rho )` returns a hashref. The twin `state_f32` takes the same arguments and calculates in 32-bit floats. Call `state` by its full name, because `state` is also a Perl keyword.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `fluid` | hashref | none | Hashref with the fields `t_red`, `rho_red`, `r`, `molar_mass`, `t_crit`, `p_crit`, `rho_crit`, `rho_max`, `ideal` and `residual`. | a model under the shared fluid rules |
  | `t` | numeric scalar | K | Temperature. | finite temperature > 0 K |
  | `rho` | numeric scalar | mol/m³ | Molar density. | finite molar density > 0 mol/m³ (no `rho_max` check here) |

- **Result:** A hashref with the keys `p`, `z`, `u`, `h`, `s`, `a`, `g`, `cv`, `cp`, `w`, `dp_drho`, `dp_dt`, `ln_phi`. `p` in Pa; `z` without units; `u, h, a, g` in J/mol; `s, cv, cp` in J/(mol K); `w` in m/s; `dp_drho` in Pa m³/mol; `dp_dt` in Pa/K; `ln_phi` without units.

- **Errors:** A fluid field or input is invalid (`Math::RiceMath::Helmholtz::Error::InvalidInput`); pressure or its density slope is non-positive, squared sound speed is non-positive, or any required value is not finite (`Math::RiceMath::Helmholtz::Error::NoValue`).
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $out = Math::RiceMath::Helmholtz::state_f32( $fluid, 202.2, 0.5 );
  printf "p=%.6g z=%.6g u=%.6g h=%.6g\n", $out->{p}, $out->{z}, $out->{u}, $out->{h};
  printf "s=%.6g a=%.6g g=%.6g cv=%.6g\n", $out->{s}, $out->{a}, $out->{g}, $out->{cv};
  printf "cp=%.6g w=%.6g dp_drho=%.6g dp_dt=%.6g\n", $out->{cp}, $out->{w}, $out->{dp_drho}, $out->{dp_dt};
  printf "ln_phi=%.6g\n", $out->{ln_phi};
  ```

  ```text
  p=840.22 z=0.999557 u=19378.7 h=21059.2
  s=109.457 a=-2753.5 g=-1073.06 cv=24.6371
  cp=32.9637 w=212.008 dp_drho=1679.7 dp_dt=4.1584
  ln_phi=-0.000442802
  ```

- **Method:** Computes ideal and residual energy derivatives, then applies the thermodynamic property relations.

### `state_derived`

- **In plain words:** Finds how a substance responds to changes in temperature and pressure. Use it to study expansion, compression or cooling during a pressure drop.

- **Call:** `Math::RiceMath::Helmholtz::state_derived( $fluid, $t, $rho )` returns a hashref. The twin `state_derived_f32` takes the same arguments and calculates in 32-bit floats. Import the name with `use Math::RiceMath::Helmholtz qw(state_derived);`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `fluid` | hashref | none | Hashref with the fields `t_red`, `rho_red`, `r`, `molar_mass`, `t_crit`, `p_crit`, `rho_crit`, `rho_max`, `ideal` and `residual`. | a model under the shared fluid rules |
  | `t` | numeric scalar | K | Temperature. | finite temperature > 0 K |
  | `rho` | numeric scalar | mol/m³ | Molar density. | finite molar density > 0 mol/m³ (no `rho_max` check here) |

- **Result:** A hashref with the keys `kappa_t`, `alpha_p`, `mu_jt`, `kappa_s`, `gamma`, `kappa_isentropic`. `kappa_t, kappa_s` in 1/Pa; `alpha_p` in 1/K; `mu_jt` in K/Pa; `gamma, kappa_isentropic` without units.

- **Errors:** A fluid field or input is invalid (`Math::RiceMath::Helmholtz::Error::InvalidInput`); pressure or its density slope is non-positive, squared sound speed is non-positive, or any required value is not finite (`Math::RiceMath::Helmholtz::Error::NoValue`). A non-finite derived property also gives `Math::RiceMath::Helmholtz::Error::NoValue`.
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $out = Math::RiceMath::Helmholtz::state_derived( $fluid, 202.2, 0.5 );
  printf "kappa_t=%.6g alpha_p=%.6g mu_jt=%.6g kappa_s=%.6g\n", $out->{kappa_t}, $out->{alpha_p}, $out->{mu_jt}, $out->{kappa_s};
  printf "gamma=%.6g kappa_isentropic=%.6g\n", $out->{gamma}, $out->{kappa_isentropic};
  ```

  ```text
  kappa_t=0.00119069 alpha_p=0.00495137 mu_jt=7.0854e-05 kappa_s=0.000889927
  gamma=1.33797 kappa_isentropic=1.33737
  ```

- **Method:** Calls `state`, then calculates the six response properties from its values.

### `state_derived_f32`

- **In plain words:** Finds how a substance responds to changes in temperature and pressure. Use it to study expansion, compression or cooling during a pressure drop.

- **Call:** `Math::RiceMath::Helmholtz::state_derived_f32( $fluid, $t, $rho )` returns a hashref. This function rounds inputs and calculates in 32-bit floats. Use the unsuffixed function for more precision.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `fluid` | hashref | none | Hashref with the fields `t_red`, `rho_red`, `r`, `molar_mass`, `t_crit`, `p_crit`, `rho_crit`, `rho_max`, `ideal` and `residual`. | a model under the shared fluid rules |
  | `t` | numeric scalar | K | Temperature. | finite temperature > 0 K |
  | `rho` | numeric scalar | mol/m³ | Molar density. | finite molar density > 0 mol/m³ (no `rho_max` check here) |

- **Result:** A hashref with the keys `kappa_t`, `alpha_p`, `mu_jt`, `kappa_s`, `gamma`, `kappa_isentropic`. `kappa_t, kappa_s` in 1/Pa; `alpha_p` in 1/K; `mu_jt` in K/Pa; `gamma, kappa_isentropic` without units.

- **Errors:** A fluid field or input is invalid (`Math::RiceMath::Helmholtz::Error::InvalidInput`); pressure or its density slope is non-positive, squared sound speed is non-positive, or any required value is not finite (`Math::RiceMath::Helmholtz::Error::NoValue`). A non-finite derived property also gives `Math::RiceMath::Helmholtz::Error::NoValue`.
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $out = Math::RiceMath::Helmholtz::state_derived_f32( $fluid, 202.2, 0.5 );
  printf "kappa_t=%.6g alpha_p=%.6g mu_jt=%.6g kappa_s=%.6g\n", $out->{kappa_t}, $out->{alpha_p}, $out->{mu_jt}, $out->{kappa_s};
  printf "gamma=%.6g kappa_isentropic=%.6g\n", $out->{gamma}, $out->{kappa_isentropic};
  ```

  ```text
  kappa_t=0.00119069 alpha_p=0.00495137 mu_jt=7.08595e-05 kappa_s=0.000889927
  gamma=1.33797 kappa_isentropic=1.33737
  ```

- **Method:** Calls `state`, then calculates the six response properties from its values.

### `density_pt`

- **In plain words:** Finds how much substance fits in a unit of space at a known pressure and temperature. Choose a liquid, vapor or stable state.

- **Call:** `Math::RiceMath::Helmholtz::density_pt( $fluid, $p, $t, $phase )` returns a number. The twin `density_pt_f32` takes the same arguments and calculates in 32-bit floats. Import the name with `use Math::RiceMath::Helmholtz qw(density_pt);`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `fluid` | hashref | none | Hashref with the fields `t_red`, `rho_red`, `r`, `molar_mass`, `t_crit`, `p_crit`, `rho_crit`, `rho_max`, `ideal` and `residual`. | a model under the shared fluid rules |
  | `p` | numeric scalar | Pa | Pressure. | finite pressure > 0 Pa |
  | `t` | numeric scalar | K | Temperature. | finite temperature > 0 K |
  | `phase` | integer scalar | none | Root to choose. Use 0 for liquid, 1 for vapor or 2 for stable. | 0, 1 or 2 |

- **Result:** A number. Molar density in mol/m³ within `(0, rho_max]`; an unavailable requested branch can fall back to the other.

- **Errors:** A fluid field or input is invalid (`Math::RiceMath::Helmholtz::Error::InvalidInput`), or neither branch finds an acceptable root (`Math::RiceMath::Helmholtz::Error::NoValue`); energy evaluation errors also pass through.
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $value = Math::RiceMath::Helmholtz::density_pt( $fluid, 156325.0, 283.1, 1 );
  printf "%.6g\n", $value;
  ```

  ```text
  68.7941
  ```

- **Method:** Uses Newton steps from the ideal-gas density and the density limit, and compares Gibbs energies for the stable choice.

### `density_pt_f32`

- **In plain words:** Finds how much substance fits in a unit of space at a known pressure and temperature. Choose a liquid, vapor or stable state.

- **Call:** `Math::RiceMath::Helmholtz::density_pt_f32( $fluid, $p, $t, $phase )` returns a number. This function rounds inputs and calculates in 32-bit floats. Use the unsuffixed function for more precision.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `fluid` | hashref | none | Hashref with the fields `t_red`, `rho_red`, `r`, `molar_mass`, `t_crit`, `p_crit`, `rho_crit`, `rho_max`, `ideal` and `residual`. | a model under the shared fluid rules |
  | `p` | numeric scalar | Pa | Pressure. | finite pressure > 0 Pa |
  | `t` | numeric scalar | K | Temperature. | finite temperature > 0 K |
  | `phase` | integer scalar | none | Root to choose. Use 0 for liquid, 1 for vapor or 2 for stable. | 0, 1 or 2 |

- **Result:** A number. Molar density in mol/m³ within `(0, rho_max]`; an unavailable requested branch can fall back to the other.

- **Errors:** A fluid field or input is invalid (`Math::RiceMath::Helmholtz::Error::InvalidInput`), or neither branch finds an acceptable root (`Math::RiceMath::Helmholtz::Error::NoValue`); energy evaluation errors also pass through.
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $value = Math::RiceMath::Helmholtz::density_pt_f32( $fluid, 156325.0, 283.1, 1 );
  printf "%.6g\n", $value;
  ```

  ```text
  68.7941
  ```

- **Method:** Uses Newton steps from the ideal-gas density and the density limit, and compares Gibbs energies for the stable choice.

### `spinodal_densities`

- **In plain words:** Finds the density limits of the region where a uniform fluid loses mechanical stability. Use it to study liquid and vapor separation.

- **Call:** `Math::RiceMath::Helmholtz::spinodal_densities( $fluid, $t )` returns a hashref. The twin `spinodal_densities_f32` takes the same arguments and calculates in 32-bit floats. Import the name with `use Math::RiceMath::Helmholtz qw(spinodal_densities);`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `fluid` | hashref | none | Hashref with the fields `t_red`, `rho_red`, `r`, `molar_mass`, `t_crit`, `p_crit`, `rho_crit`, `rho_max`, `ideal` and `residual`. | a model under the shared fluid rules |
  | `t` | numeric scalar | K | Temperature. | finite temperature > 0 K |

- **Result:** A hashref with the keys `rho_v`, `rho_l`. Two densities in mol/m³, least then greatest; searches from `rho_max` times 2 to the power -40 up to `rho_max`.

- **Errors:** A fluid field or temperature is invalid (`Math::RiceMath::Helmholtz::Error::InvalidInput`), no pressure-slope root is bracketed (`Math::RiceMath::Helmholtz::Error::NoValue`), or the search does not converge (`Math::RiceMath::Helmholtz::Error::NoConvergence`); energy errors pass through.
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - `Math::RiceMath::Helmholtz::Error::NoConvergence`: Give start values that are closer to the answer, or check that the state is inside the model range.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $out = Math::RiceMath::Helmholtz::spinodal_densities( $fluid, 202.2 );
  printf "rho_v=%.6g rho_l=%.6g\n", $out->{rho_v}, $out->{rho_l};
  ```

  ```text
  rho_v=605.837 rho_l=8145.78
  ```

- **Method:** Scans density on a logarithmic grid, then bisects zeros of the pressure slope.

### `spinodal_densities_f32`

- **In plain words:** Finds the density limits of the region where a uniform fluid loses mechanical stability. Use it to study liquid and vapor separation.

- **Call:** `Math::RiceMath::Helmholtz::spinodal_densities_f32( $fluid, $t )` returns a hashref. This function rounds inputs and calculates in 32-bit floats. Use the unsuffixed function for more precision.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `fluid` | hashref | none | Hashref with the fields `t_red`, `rho_red`, `r`, `molar_mass`, `t_crit`, `p_crit`, `rho_crit`, `rho_max`, `ideal` and `residual`. | a model under the shared fluid rules |
  | `t` | numeric scalar | K | Temperature. | finite temperature > 0 K |

- **Result:** A hashref with the keys `rho_v`, `rho_l`. Two densities in mol/m³, least then greatest; searches from `rho_max` times 2 to the power -40 up to `rho_max`.

- **Errors:** A fluid field or temperature is invalid (`Math::RiceMath::Helmholtz::Error::InvalidInput`), no pressure-slope root is bracketed (`Math::RiceMath::Helmholtz::Error::NoValue`), or the search does not converge (`Math::RiceMath::Helmholtz::Error::NoConvergence`); energy errors pass through.
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - `Math::RiceMath::Helmholtz::Error::NoConvergence`: Give start values that are closer to the answer, or check that the state is inside the model range.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $out = Math::RiceMath::Helmholtz::spinodal_densities_f32( $fluid, 202.2 );
  printf "rho_v=%.6g rho_l=%.6g\n", $out->{rho_v}, $out->{rho_l};
  ```

  ```text
  rho_v=605.837 rho_l=8145.78
  ```

- **Method:** Scans density on a logarithmic grid, then bisects zeros of the pressure slope.

### `flash_pt`

- **In plain words:** Finds the stable state when you know pressure and temperature. Use it when you need properties and a liquid or vapor label together.

- **Call:** `Math::RiceMath::Helmholtz::flash_pt( $fluid, $p, $t )` returns a hashref. The twin `flash_pt_f32` takes the same arguments and calculates in 32-bit floats. Import the name with `use Math::RiceMath::Helmholtz qw(flash_pt);`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `fluid` | hashref | none | Hashref with the fields `t_red`, `rho_red`, `r`, `molar_mass`, `t_crit`, `p_crit`, `rho_crit`, `rho_max`, `ideal` and `residual`. | a model under the shared fluid rules |
  | `p` | numeric scalar | Pa | Pressure. | finite pressure > 0 Pa |
  | `t` | numeric scalar | K | Temperature. | finite temperature > 0 K |

- **Result:** A hashref with the keys `phase`, `rho`, and the `State` keys with the prefix `state_` (for example `state_p`). `rho` is the density in mol/m³. `phase` is 0 for liquid, 1 for vapor or 2 for supercritical. The `state_` keys have the units of `state`. On the saturation line the result is vapor.

- **Errors:** The input, density search or state calculation fails; passes on their `Math::RiceMath::Helmholtz::Error::InvalidInput` and `Math::RiceMath::Helmholtz::Error::NoValue` errors.
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $out = Math::RiceMath::Helmholtz::flash_pt( $fluid, 156325.0, 283.1 );
  printf "phase=%d rho=%.6g state_p=%.6g state_z=%.6g\n", $out->{phase}, $out->{rho}, $out->{state_p}, $out->{state_z};
  printf "state_u=%.6g state_h=%.6g state_s=%.6g state_a=%.6g\n", $out->{state_u}, $out->{state_h}, $out->{state_s}, $out->{state_a};
  printf "state_g=%.6g state_cv=%.6g state_cp=%.6g state_w=%.6g\n", $out->{state_g}, $out->{state_cv}, $out->{state_cp}, $out->{state_w};
  printf "state_dp_drho=%.6g state_dp_dt=%.6g state_ln_phi=%.6g\n", $out->{state_dp_drho}, $out->{state_dp_dt}, $out->{state_ln_phi};
  ```

  ```text
  phase=1 rho=68.7941 state_p=156325 state_z=0.965391
  state_u=21336.9 state_h=23609.2 state_s=77.0107 state_a=-464.853
  state_g=1807.51 state_cv=27.3185 state_cp=36.6881 state_w=242.612
  state_dp_drho=2191.43 state_dp_dt=585.876 state_ln_phi=-0.0341098
  ```

- **Method:** Calls the stable density solver and `state`, then labels the phase using the model critical values.

### `flash_pt_f32`

- **In plain words:** Finds the stable state when you know pressure and temperature. Use it when you need properties and a liquid or vapor label together.

- **Call:** `Math::RiceMath::Helmholtz::flash_pt_f32( $fluid, $p, $t )` returns a hashref. This function rounds inputs and calculates in 32-bit floats. Use the unsuffixed function for more precision.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `fluid` | hashref | none | Hashref with the fields `t_red`, `rho_red`, `r`, `molar_mass`, `t_crit`, `p_crit`, `rho_crit`, `rho_max`, `ideal` and `residual`. | a model under the shared fluid rules |
  | `p` | numeric scalar | Pa | Pressure. | finite pressure > 0 Pa |
  | `t` | numeric scalar | K | Temperature. | finite temperature > 0 K |

- **Result:** A hashref with the keys `phase`, `rho`, and the `State` keys with the prefix `state_` (for example `state_p`). `rho` is the density in mol/m³. `phase` is 0 for liquid, 1 for vapor or 2 for supercritical. The `state_` keys have the units of `state`. On the saturation line the result is vapor.

- **Errors:** The input, density search or state calculation fails; passes on their `Math::RiceMath::Helmholtz::Error::InvalidInput` and `Math::RiceMath::Helmholtz::Error::NoValue` errors.
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $out = Math::RiceMath::Helmholtz::flash_pt_f32( $fluid, 156325.0, 283.1 );
  printf "phase=%d rho=%.6g state_p=%.6g state_z=%.6g\n", $out->{phase}, $out->{rho}, $out->{state_p}, $out->{state_z};
  printf "state_u=%.6g state_h=%.6g state_s=%.6g state_a=%.6g\n", $out->{state_u}, $out->{state_h}, $out->{state_s}, $out->{state_a};
  printf "state_g=%.6g state_cv=%.6g state_cp=%.6g state_w=%.6g\n", $out->{state_g}, $out->{state_cv}, $out->{state_cp}, $out->{state_w};
  printf "state_dp_drho=%.6g state_dp_dt=%.6g state_ln_phi=%.6g\n", $out->{state_dp_drho}, $out->{state_dp_dt}, $out->{state_ln_phi};
  ```

  ```text
  phase=1 rho=68.7941 state_p=156325 state_z=0.965391
  state_u=21336.9 state_h=23609.2 state_s=77.0107 state_a=-464.854
  state_g=1807.51 state_cv=27.3185 state_cp=36.6881 state_w=242.612
  state_dp_drho=2191.43 state_dp_dt=585.876 state_ln_phi=-0.0341098
  ```

- **Method:** Calls the stable density solver and `state`, then labels the phase using the model critical values.

### `saturation_t`

- **In plain words:** Finds the pressure at which a liquid boils at a given temperature. It also tells you the liquid and vapor densities at that point.

- **Call:** `Math::RiceMath::Helmholtz::saturation_t( $fluid, $t, $rho_l0, $vapor_start )` returns a hashref. The twin `saturation_t_f32` takes the same arguments and calculates in 32-bit floats. Import the name with `use Math::RiceMath::Helmholtz qw(saturation_t);`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `fluid` | hashref | none | Hashref with the fields `t_red`, `rho_red`, `r`, `molar_mass`, `t_crit`, `p_crit`, `rho_crit`, `rho_max`, `ideal` and `residual`. | a model under the shared fluid rules |
  | `t` | numeric scalar | K | Temperature. | finite temperature with `0 < t < fluid.t_crit`, in K |
  | `rho_l0` | numeric scalar | mol/m³ | Start value for the liquid density. | finite liquid start density > 0 mol/m³ |
  | `vapor_start` | numeric scalar | mol/m³ | Start value for the vapor density. | finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence |

- **Result:** A hashref with the keys `p`, `rho_l`, `rho_v`, `iterations`. It holds `p` in Pa, `rho_l, rho_v` in mol/m³, and an iteration count from 1 to 100.

- **Errors:** A field or input is invalid (`Math::RiceMath::Helmholtz::Error::InvalidInput`); a required value is not finite (`Math::RiceMath::Helmholtz::Error::NoValue`); or the solver fails to converge to distinct phases (`Math::RiceMath::Helmholtz::Error::NoConvergence`).
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - `Math::RiceMath::Helmholtz::Error::NoConvergence`: Give start values that are closer to the answer, or check that the state is inside the model range.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $out = Math::RiceMath::Helmholtz::saturation_t( $fluid, 202.2, 10860.0, 12.4 );
  printf "p=%.6g rho_l=%.6g rho_v=%.6g iterations=%d\n", $out->{p}, $out->{rho_l}, $out->{rho_v}, $out->{iterations};
  ```

  ```text
  p=22816.3 rho_l=10343.7 rho_v=13.7386 iterations=6
  ```

- **Method:** Uses Newton steps on liquid and vapor densities to match pressure and Gibbs energy.

### `saturation_t_f32`

- **In plain words:** Finds the pressure at which a liquid boils at a given temperature. It also tells you the liquid and vapor densities at that point.

- **Call:** `Math::RiceMath::Helmholtz::saturation_t_f32( $fluid, $t, $rho_l0, $vapor_start )` returns a hashref. This function rounds inputs and calculates in 32-bit floats. Use the unsuffixed function for more precision.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `fluid` | hashref | none | Hashref with the fields `t_red`, `rho_red`, `r`, `molar_mass`, `t_crit`, `p_crit`, `rho_crit`, `rho_max`, `ideal` and `residual`. | a model under the shared fluid rules |
  | `t` | numeric scalar | K | Temperature. | finite temperature with `0 < t < fluid.t_crit`, in K |
  | `rho_l0` | numeric scalar | mol/m³ | Start value for the liquid density. | finite liquid start density > 0 mol/m³ |
  | `vapor_start` | numeric scalar | mol/m³ | Start value for the vapor density. | finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence |

- **Result:** A hashref with the keys `p`, `rho_l`, `rho_v`, `iterations`. It holds `p` in Pa, `rho_l, rho_v` in mol/m³, and an iteration count from 1 to 100.

- **Errors:** A field or input is invalid (`Math::RiceMath::Helmholtz::Error::InvalidInput`); a required value is not finite (`Math::RiceMath::Helmholtz::Error::NoValue`); or the solver fails to converge to distinct phases (`Math::RiceMath::Helmholtz::Error::NoConvergence`).
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - `Math::RiceMath::Helmholtz::Error::NoConvergence`: Give start values that are closer to the answer, or check that the state is inside the model range.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $out = Math::RiceMath::Helmholtz::saturation_t_f32( $fluid, 202.2, 10860.0, 12.4 );
  printf "p=%.6g rho_l=%.6g rho_v=%.6g iterations=%d\n", $out->{p}, $out->{rho_l}, $out->{rho_v}, $out->{iterations};
  ```

  ```text
  p=22816.3 rho_l=10343.7 rho_v=13.7386 iterations=5
  ```

- **Method:** Uses Newton steps on liquid and vapor densities to match pressure and Gibbs energy.

### `saturation_p`

- **In plain words:** Finds the boiling temperature at a given pressure. Use it when the system pressure is fixed.

- **Call:** `Math::RiceMath::Helmholtz::saturation_p( $fluid, $p, $t0, $rho_l0, $vapor_start )` returns a hashref. The twin `saturation_p_f32` takes the same arguments and calculates in 32-bit floats. Import the name with `use Math::RiceMath::Helmholtz qw(saturation_p);`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `fluid` | hashref | none | Hashref with the fields `t_red`, `rho_red`, `r`, `molar_mass`, `t_crit`, `p_crit`, `rho_crit`, `rho_max`, `ideal` and `residual`. | a model under the shared fluid rules |
  | `p` | numeric scalar | Pa | Pressure. | finite pressure with `0 < p < fluid.p_crit`, in Pa |
  | `t0` | numeric scalar | K | Start temperature for the solver. | finite start temperature with `0 < t0 < fluid.t_crit`, in K |
  | `rho_l0` | numeric scalar | mol/m³ | Start value for the liquid density. | finite liquid start density > 0 mol/m³ |
  | `vapor_start` | numeric scalar | mol/m³ | Start value for the vapor density. | finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence |

- **Result:** A hashref with the keys `t`, `rho_l`, `rho_v`, `iterations`. It holds `t` in K, `rho_l, rho_v` in mol/m³, and an iteration count from 1 to 100.

- **Errors:** A field or input is invalid (`Math::RiceMath::Helmholtz::Error::InvalidInput`); a required value is not finite (`Math::RiceMath::Helmholtz::Error::NoValue`); or the solver fails to converge to distinct phases (`Math::RiceMath::Helmholtz::Error::NoConvergence`).
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - `Math::RiceMath::Helmholtz::Error::NoConvergence`: Give start values that are closer to the answer, or check that the state is inside the model range.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $out = Math::RiceMath::Helmholtz::saturation_p( $fluid, 195007.0, 250.0, 9600.0, 100.0 );
  printf "t=%.6g rho_l=%.6g rho_v=%.6g iterations=%d\n", $out->{t}, $out->{rho_l}, $out->{rho_v}, $out->{iterations};
  ```

  ```text
  t=250 rho_l=9597.59 rho_v=100.004 iterations=4
  ```

- **Method:** Uses Newton steps on temperature and both densities, with step halving to keep valid states.

### `saturation_p_f32`

- **In plain words:** Finds the boiling temperature at a given pressure. Use it when the system pressure is fixed.

- **Call:** `Math::RiceMath::Helmholtz::saturation_p_f32( $fluid, $p, $t0, $rho_l0, $vapor_start )` returns a hashref. This function rounds inputs and calculates in 32-bit floats. Use the unsuffixed function for more precision.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `fluid` | hashref | none | Hashref with the fields `t_red`, `rho_red`, `r`, `molar_mass`, `t_crit`, `p_crit`, `rho_crit`, `rho_max`, `ideal` and `residual`. | a model under the shared fluid rules |
  | `p` | numeric scalar | Pa | Pressure. | finite pressure with `0 < p < fluid.p_crit`, in Pa |
  | `t0` | numeric scalar | K | Start temperature for the solver. | finite start temperature with `0 < t0 < fluid.t_crit`, in K |
  | `rho_l0` | numeric scalar | mol/m³ | Start value for the liquid density. | finite liquid start density > 0 mol/m³ |
  | `vapor_start` | numeric scalar | mol/m³ | Start value for the vapor density. | finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence |

- **Result:** A hashref with the keys `t`, `rho_l`, `rho_v`, `iterations`. It holds `t` in K, `rho_l, rho_v` in mol/m³, and an iteration count from 1 to 100.

- **Errors:** A field or input is invalid (`Math::RiceMath::Helmholtz::Error::InvalidInput`); a required value is not finite (`Math::RiceMath::Helmholtz::Error::NoValue`); or the solver fails to converge to distinct phases (`Math::RiceMath::Helmholtz::Error::NoConvergence`).
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - `Math::RiceMath::Helmholtz::Error::NoConvergence`: Give start values that are closer to the answer, or check that the state is inside the model range.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $out = Math::RiceMath::Helmholtz::saturation_p_f32( $fluid, 195007.0, 250.0, 9600.0, 100.0 );
  printf "t=%.6g rho_l=%.6g rho_v=%.6g iterations=%d\n", $out->{t}, $out->{rho_l}, $out->{rho_v}, $out->{iterations};
  ```

  ```text
  t=250 rho_l=9597.59 rho_v=100.004 iterations=2
  ```

- **Method:** Uses Newton steps on temperature and both densities, with step halving to keep valid states.

### `vaporization`

- **In plain words:** Finds the heat needed to turn liquid into vapor at its boiling point. It also finds how boiling pressure changes with temperature.

- **Call:** `Math::RiceMath::Helmholtz::vaporization( $fluid, $t, $rho_l0, $rho_v0 )` returns a hashref. The twin `vaporization_f32` takes the same arguments and calculates in 32-bit floats. Import the name with `use Math::RiceMath::Helmholtz qw(vaporization);`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `fluid` | hashref | none | Hashref with the fields `t_red`, `rho_red`, `r`, `molar_mass`, `t_crit`, `p_crit`, `rho_crit`, `rho_max`, `ideal` and `residual`. | a model under the shared fluid rules |
  | `t` | numeric scalar | K | Temperature. | finite temperature with `0 < t < fluid.t_crit`, in K |
  | `rho_l0` | numeric scalar | mol/m³ | Start value for the liquid density. | finite liquid start density > 0 mol/m³ |
  | `rho_v0` | numeric scalar | mol/m³ | Start value for the vapor density. | see the other rows |

- **Result:** A hashref with the keys `sat_p`, `sat_rho_l`, `sat_rho_v`, `sat_iterations`, `dh`, `ds`, `dp_dt`. It holds saturation values, `dh` in J/mol, `ds` in J/(mol K), and `dp_dt` in Pa/K.

- **Errors:** A field or input is invalid (`Math::RiceMath::Helmholtz::Error::InvalidInput`); a required value is not finite (`Math::RiceMath::Helmholtz::Error::NoValue`); or the solver fails to converge to distinct phases (`Math::RiceMath::Helmholtz::Error::NoConvergence`). Errors from either endpoint state also pass through.
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - `Math::RiceMath::Helmholtz::Error::NoConvergence`: Give start values that are closer to the answer, or check that the state is inside the model range.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $out = Math::RiceMath::Helmholtz::vaporization( $fluid, 202.2, 10860.0, 12.4 );
  printf "sat_p=%.6g sat_rho_l=%.6g sat_rho_v=%.6g sat_iterations=%d\n", $out->{sat_p}, $out->{sat_rho_l}, $out->{sat_rho_v}, $out->{sat_iterations};
  printf "dh=%.6g ds=%.6g dp_dt=%.6g\n", $out->{dh}, $out->{ds}, $out->{dp_dt};
  ```

  ```text
  sat_p=22816.3 sat_rho_l=10343.7 sat_rho_v=13.7386 sat_iterations=6
  dh=19756.8 ds=97.709 dp_dt=1344.17
  ```

- **Method:** Solves saturation, evaluates both states, and uses the energy difference and volume difference for the pressure slope.

### `vaporization_f32`

- **In plain words:** Finds the heat needed to turn liquid into vapor at its boiling point. It also finds how boiling pressure changes with temperature.

- **Call:** `Math::RiceMath::Helmholtz::vaporization_f32( $fluid, $t, $rho_l0, $rho_v0 )` returns a hashref. This function rounds inputs and calculates in 32-bit floats. Use the unsuffixed function for more precision.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `fluid` | hashref | none | Hashref with the fields `t_red`, `rho_red`, `r`, `molar_mass`, `t_crit`, `p_crit`, `rho_crit`, `rho_max`, `ideal` and `residual`. | a model under the shared fluid rules |
  | `t` | numeric scalar | K | Temperature. | finite temperature with `0 < t < fluid.t_crit`, in K |
  | `rho_l0` | numeric scalar | mol/m³ | Start value for the liquid density. | finite liquid start density > 0 mol/m³ |
  | `rho_v0` | numeric scalar | mol/m³ | Start value for the vapor density. | see the other rows |

- **Result:** A hashref with the keys `sat_p`, `sat_rho_l`, `sat_rho_v`, `sat_iterations`, `dh`, `ds`, `dp_dt`. It holds saturation values, `dh` in J/mol, `ds` in J/(mol K), and `dp_dt` in Pa/K.

- **Errors:** A field or input is invalid (`Math::RiceMath::Helmholtz::Error::InvalidInput`); a required value is not finite (`Math::RiceMath::Helmholtz::Error::NoValue`); or the solver fails to converge to distinct phases (`Math::RiceMath::Helmholtz::Error::NoConvergence`). Errors from either endpoint state also pass through.
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - `Math::RiceMath::Helmholtz::Error::NoConvergence`: Give start values that are closer to the answer, or check that the state is inside the model range.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $out = Math::RiceMath::Helmholtz::vaporization_f32( $fluid, 202.2, 10860.0, 12.4 );
  printf "sat_p=%.6g sat_rho_l=%.6g sat_rho_v=%.6g sat_iterations=%d\n", $out->{sat_p}, $out->{sat_rho_l}, $out->{sat_rho_v}, $out->{sat_iterations};
  printf "dh=%.6g ds=%.6g dp_dt=%.6g\n", $out->{dh}, $out->{ds}, $out->{dp_dt};
  ```

  ```text
  sat_p=22816.3 sat_rho_l=10343.7 sat_rho_v=13.7386 sat_iterations=5
  dh=19756.8 ds=97.7091 dp_dt=1344.17
  ```

- **Method:** Solves saturation, evaluates both states, and uses the energy difference and volume difference for the pressure slope.

### `saturation_slopes`

- **In plain words:** Finds how liquid and vapor properties change as the boiling temperature changes. Use it to follow a substance along its boiling curve.

- **Call:** `Math::RiceMath::Helmholtz::saturation_slopes( $fluid, $t, $liquid0, $vapor0 )` returns a hashref. The twin `saturation_slopes_f32` takes the same arguments and calculates in 32-bit floats. Import the name with `use Math::RiceMath::Helmholtz qw(saturation_slopes);`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `fluid` | hashref | none | Hashref with the fields `t_red`, `rho_red`, `r`, `molar_mass`, `t_crit`, `p_crit`, `rho_crit`, `rho_max`, `ideal` and `residual`. | a model under the shared fluid rules |
  | `t` | numeric scalar | K | Temperature. | finite temperature with `0 < t < fluid.t_crit`, in K |
  | `liquid0` | numeric scalar | mol/m³ | Start value for the liquid density. | finite starts with `0 < vapor0 < liquid0`, in mol/m³; close enough for convergence |
  | `vapor0` | numeric scalar | mol/m³ | Start value for the vapor density. | finite starts with `0 < vapor0 < liquid0`, in mol/m³; close enough for convergence |

- **Result:** A hashref with the keys `vap_sat_p`, `vap_sat_rho_l`, `vap_sat_rho_v`, `vap_sat_iterations`, `vap_dh`, `vap_ds`, `vap_dp_dt`, `drho_l_dt`, `drho_v_dt`, `dh_l_dt`, `dh_v_dt`, `c_sat_l`, `c_sat_v`. It holds vaporization values, `drho_l_dt, drho_v_dt` in mol/(m³ K), `dh_l_dt, dh_v_dt, c_sat_l, c_sat_v` in J/(mol K).

- **Errors:** A field or input is invalid (`Math::RiceMath::Helmholtz::Error::InvalidInput`); a required value is not finite (`Math::RiceMath::Helmholtz::Error::NoValue`); or the solver fails to converge to distinct phases (`Math::RiceMath::Helmholtz::Error::NoConvergence`). Endpoint state failures and non-finite slopes give `Math::RiceMath::Helmholtz::Error::NoValue`.
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - `Math::RiceMath::Helmholtz::Error::NoConvergence`: Give start values that are closer to the answer, or check that the state is inside the model range.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $out = Math::RiceMath::Helmholtz::saturation_slopes( $fluid, 202.2, 10860.0, 12.4 );
  printf "vap_sat_p=%.6g vap_sat_rho_l=%.6g vap_sat_rho_v=%.6g vap_sat_iterations=%d\n", $out->{vap_sat_p}, $out->{vap_sat_rho_l}, $out->{vap_sat_rho_v}, $out->{vap_sat_iterations};
  printf "vap_dh=%.6g vap_ds=%.6g vap_dp_dt=%.6g drho_l_dt=%.6g\n", $out->{vap_dh}, $out->{vap_ds}, $out->{vap_dp_dt}, $out->{drho_l_dt};
  printf "drho_v_dt=%.6g dh_l_dt=%.6g dh_v_dt=%.6g c_sat_l=%.6g\n", $out->{drho_v_dt}, $out->{dh_l_dt}, $out->{dh_v_dt}, $out->{c_sat_l};
  printf "c_sat_v=%.6g\n", $out->{c_sat_v};
  ```

  ```text
  vap_sat_p=22816.3 vap_sat_rho_l=10343.7 vap_sat_rho_v=13.7386 vap_sat_iterations=6
  vap_dh=19756.8 vap_ds=97.709 vap_dp_dt=1344.17 drho_l_dt=-16.5125
  drho_v_dt=0.749278 dh_l_dt=107.204 dh_v_dt=30.1686 c_sat_l=107.074
  c_sat_v=-67.6704
  ```

- **Method:** Uses vaporization and state derivatives to calculate rates along the saturation curve.

### `saturation_slopes_f32`

- **In plain words:** Finds how liquid and vapor properties change as the boiling temperature changes. Use it to follow a substance along its boiling curve.

- **Call:** `Math::RiceMath::Helmholtz::saturation_slopes_f32( $fluid, $t, $liquid0, $vapor0 )` returns a hashref. This function rounds inputs and calculates in 32-bit floats. Use the unsuffixed function for more precision.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `fluid` | hashref | none | Hashref with the fields `t_red`, `rho_red`, `r`, `molar_mass`, `t_crit`, `p_crit`, `rho_crit`, `rho_max`, `ideal` and `residual`. | a model under the shared fluid rules |
  | `t` | numeric scalar | K | Temperature. | finite temperature with `0 < t < fluid.t_crit`, in K |
  | `liquid0` | numeric scalar | mol/m³ | Start value for the liquid density. | finite starts with `0 < vapor0 < liquid0`, in mol/m³; close enough for convergence |
  | `vapor0` | numeric scalar | mol/m³ | Start value for the vapor density. | finite starts with `0 < vapor0 < liquid0`, in mol/m³; close enough for convergence |

- **Result:** A hashref with the keys `vap_sat_p`, `vap_sat_rho_l`, `vap_sat_rho_v`, `vap_sat_iterations`, `vap_dh`, `vap_ds`, `vap_dp_dt`, `drho_l_dt`, `drho_v_dt`, `dh_l_dt`, `dh_v_dt`, `c_sat_l`, `c_sat_v`. It holds vaporization values, `drho_l_dt, drho_v_dt` in mol/(m³ K), `dh_l_dt, dh_v_dt, c_sat_l, c_sat_v` in J/(mol K).

- **Errors:** A field or input is invalid (`Math::RiceMath::Helmholtz::Error::InvalidInput`); a required value is not finite (`Math::RiceMath::Helmholtz::Error::NoValue`); or the solver fails to converge to distinct phases (`Math::RiceMath::Helmholtz::Error::NoConvergence`). Endpoint state failures and non-finite slopes give `Math::RiceMath::Helmholtz::Error::NoValue`.
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - `Math::RiceMath::Helmholtz::Error::NoConvergence`: Give start values that are closer to the answer, or check that the state is inside the model range.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $out = Math::RiceMath::Helmholtz::saturation_slopes_f32( $fluid, 202.2, 10860.0, 12.4 );
  printf "vap_sat_p=%.6g vap_sat_rho_l=%.6g vap_sat_rho_v=%.6g vap_sat_iterations=%d\n", $out->{vap_sat_p}, $out->{vap_sat_rho_l}, $out->{vap_sat_rho_v}, $out->{vap_sat_iterations};
  printf "vap_dh=%.6g vap_ds=%.6g vap_dp_dt=%.6g drho_l_dt=%.6g\n", $out->{vap_dh}, $out->{vap_ds}, $out->{vap_dp_dt}, $out->{drho_l_dt};
  printf "drho_v_dt=%.6g dh_l_dt=%.6g dh_v_dt=%.6g c_sat_l=%.6g\n", $out->{drho_v_dt}, $out->{dh_l_dt}, $out->{dh_v_dt}, $out->{c_sat_l};
  printf "c_sat_v=%.6g\n", $out->{c_sat_v};
  ```

  ```text
  vap_sat_p=22816.3 vap_sat_rho_l=10343.7 vap_sat_rho_v=13.7386 vap_sat_iterations=5
  vap_dh=19756.8 vap_ds=97.7091 vap_dp_dt=1344.17 drho_l_dt=-16.5125
  drho_v_dt=0.749277 dh_l_dt=107.204 dh_v_dt=30.1686 c_sat_l=107.074
  c_sat_v=-67.6704
  ```

- **Method:** Uses vaporization and state derivatives to calculate rates along the saturation curve.

### `flash_ph`

- **In plain words:** Finds temperature and density from pressure and enthalpy. It can also find how much vapor is present when liquid and vapor coexist.

- **Call:** `Math::RiceMath::Helmholtz::flash_ph( $fluid, $p, $h, $t_lo, $t_hi )` returns a hashref. The twin `flash_ph_f32` takes the same arguments and calculates in 32-bit floats. Import the name with `use Math::RiceMath::Helmholtz qw(flash_ph);`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `fluid` | hashref | none | Hashref with the fields `t_red`, `rho_red`, `r`, `molar_mass`, `t_crit`, `p_crit`, `rho_crit`, `rho_max`, `ideal` and `residual`. | a model under the shared fluid rules |
  | `p` | numeric scalar | Pa | Pressure. | finite pressure > 0 Pa |
  | `h` | numeric scalar | J/mol | Molar enthalpy. | finite molar enthalpy in J/mol, either sign |
  | `t_lo` | numeric scalar | K | Lowest temperature to search. | finite bracket temperatures in K with `0 < t_lo < t_hi` |
  | `t_hi` | numeric scalar | K | Highest temperature to search. | finite bracket temperatures in K with `0 < t_lo < t_hi` |

- **Result:** A hashref with the keys `t`, `rho`, `quality`. It holds `t` in K, `rho` in mol/m³ and optional molar vapor `quality` without units; `NaN` means a single phase.

- **Errors:** An input is invalid (`Math::RiceMath::Helmholtz::Error::InvalidInput`), the bracket does not contain an acceptable target (`Math::RiceMath::Helmholtz::Error::NoValue`), or a called state or solver fails; exhausted iterations give `Math::RiceMath::Helmholtz::Error::NoConvergence`.
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - `Math::RiceMath::Helmholtz::Error::NoConvergence`: Give start values that are closer to the answer, or check that the state is inside the model range.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $out = Math::RiceMath::Helmholtz::flash_ph( $fluid, 156325.0, 9000.0, 150.0, 400.0 );
  printf "t=%.6g rho=%.6g quality=%.6g\n", $out->{t}, $out->{rho}, $out->{quality};
  ```

  ```text
  t=243.752 rho=356.029 quality=0.222155
  ```

- **Method:** Searches for coexistence and applies phase fractions there, otherwise bisects the stable-state property error in temperature.

### `flash_ph_f32`

- **In plain words:** Finds temperature and density from pressure and enthalpy. It can also find how much vapor is present when liquid and vapor coexist.

- **Call:** `Math::RiceMath::Helmholtz::flash_ph_f32( $fluid, $p, $h, $t_lo, $t_hi )` returns a hashref. This function rounds inputs and calculates in 32-bit floats. Use the unsuffixed function for more precision.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `fluid` | hashref | none | Hashref with the fields `t_red`, `rho_red`, `r`, `molar_mass`, `t_crit`, `p_crit`, `rho_crit`, `rho_max`, `ideal` and `residual`. | a model under the shared fluid rules |
  | `p` | numeric scalar | Pa | Pressure. | finite pressure > 0 Pa |
  | `h` | numeric scalar | J/mol | Molar enthalpy. | finite molar enthalpy in J/mol, either sign |
  | `t_lo` | numeric scalar | K | Lowest temperature to search. | finite bracket temperatures in K with `0 < t_lo < t_hi` |
  | `t_hi` | numeric scalar | K | Highest temperature to search. | finite bracket temperatures in K with `0 < t_lo < t_hi` |

- **Result:** A hashref with the keys `t`, `rho`, `quality`. It holds `t` in K, `rho` in mol/m³ and optional molar vapor `quality` without units; `NaN` means a single phase.

- **Errors:** An input is invalid (`Math::RiceMath::Helmholtz::Error::InvalidInput`), the bracket does not contain an acceptable target (`Math::RiceMath::Helmholtz::Error::NoValue`), or a called state or solver fails; exhausted iterations give `Math::RiceMath::Helmholtz::Error::NoConvergence`.
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - `Math::RiceMath::Helmholtz::Error::NoConvergence`: Give start values that are closer to the answer, or check that the state is inside the model range.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $out = Math::RiceMath::Helmholtz::flash_ph_f32( $fluid, 156325.0, 9000.0, 150.0, 400.0 );
  printf "t=%.6g rho=%.6g quality=%.6g\n", $out->{t}, $out->{rho}, $out->{quality};
  ```

  ```text
  t=243.752 rho=356.029 quality=0.222155
  ```

- **Method:** Searches for coexistence and applies phase fractions there, otherwise bisects the stable-state property error in temperature.

### `flash_ps`

- **In plain words:** Finds temperature and density from pressure and entropy. It can also find how much vapor is present when liquid and vapor coexist.

- **Call:** `Math::RiceMath::Helmholtz::flash_ps( $fluid, $p, $s, $t_lo, $t_hi )` returns a hashref. The twin `flash_ps_f32` takes the same arguments and calculates in 32-bit floats. Import the name with `use Math::RiceMath::Helmholtz qw(flash_ps);`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `fluid` | hashref | none | Hashref with the fields `t_red`, `rho_red`, `r`, `molar_mass`, `t_crit`, `p_crit`, `rho_crit`, `rho_max`, `ideal` and `residual`. | a model under the shared fluid rules |
  | `p` | numeric scalar | Pa | Pressure. | finite pressure > 0 Pa |
  | `s` | numeric scalar | J/(mol K) | Molar entropy. | finite molar entropy in J/(mol K), either sign |
  | `t_lo` | numeric scalar | K | Lowest temperature to search. | finite bracket temperatures in K with `0 < t_lo < t_hi` |
  | `t_hi` | numeric scalar | K | Highest temperature to search. | finite bracket temperatures in K with `0 < t_lo < t_hi` |

- **Result:** A hashref with the keys `t`, `rho`, `quality`. Its keys are described under [`flash_ph`](#flash_ph). It holds `t` in K, `rho` in mol/m³ and optional molar vapor `quality` without units; `NaN` means a single phase.

- **Errors:** An input is invalid (`Math::RiceMath::Helmholtz::Error::InvalidInput`), the bracket does not contain an acceptable target (`Math::RiceMath::Helmholtz::Error::NoValue`), or a called state or solver fails; exhausted iterations give `Math::RiceMath::Helmholtz::Error::NoConvergence`.
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - `Math::RiceMath::Helmholtz::Error::NoConvergence`: Give start values that are closer to the answer, or check that the state is inside the model range.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $out = Math::RiceMath::Helmholtz::flash_ps( $fluid, 156325.0, 60.0, 150.0, 400.0 );
  printf "t=%.6g rho=%.6g quality=%.6g\n", $out->{t}, $out->{rho}, $out->{quality};
  ```

  ```text
  t=243.752 rho=97.493 quality=0.833744
  ```

- **Method:** Searches for coexistence and applies phase fractions there, otherwise bisects the stable-state property error in temperature.

### `flash_ps_f32`

- **In plain words:** Finds temperature and density from pressure and entropy. It can also find how much vapor is present when liquid and vapor coexist.

- **Call:** `Math::RiceMath::Helmholtz::flash_ps_f32( $fluid, $p, $s, $t_lo, $t_hi )` returns a hashref. This function rounds inputs and calculates in 32-bit floats. Use the unsuffixed function for more precision.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `fluid` | hashref | none | Hashref with the fields `t_red`, `rho_red`, `r`, `molar_mass`, `t_crit`, `p_crit`, `rho_crit`, `rho_max`, `ideal` and `residual`. | a model under the shared fluid rules |
  | `p` | numeric scalar | Pa | Pressure. | finite pressure > 0 Pa |
  | `s` | numeric scalar | J/(mol K) | Molar entropy. | finite molar entropy in J/(mol K), either sign |
  | `t_lo` | numeric scalar | K | Lowest temperature to search. | finite bracket temperatures in K with `0 < t_lo < t_hi` |
  | `t_hi` | numeric scalar | K | Highest temperature to search. | finite bracket temperatures in K with `0 < t_lo < t_hi` |

- **Result:** A hashref with the keys `t`, `rho`, `quality`. Its keys are described under [`flash_ph`](#flash_ph). It holds `t` in K, `rho` in mol/m³ and optional molar vapor `quality` without units; `NaN` means a single phase.

- **Errors:** An input is invalid (`Math::RiceMath::Helmholtz::Error::InvalidInput`), the bracket does not contain an acceptable target (`Math::RiceMath::Helmholtz::Error::NoValue`), or a called state or solver fails; exhausted iterations give `Math::RiceMath::Helmholtz::Error::NoConvergence`.
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - `Math::RiceMath::Helmholtz::Error::NoConvergence`: Give start values that are closer to the answer, or check that the state is inside the model range.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $out = Math::RiceMath::Helmholtz::flash_ps_f32( $fluid, 156325.0, 60.0, 150.0, 400.0 );
  printf "t=%.6g rho=%.6g quality=%.6g\n", $out->{t}, $out->{rho}, $out->{quality};
  ```

  ```text
  t=243.752 rho=97.493 quality=0.833744
  ```

- **Method:** Searches for coexistence and applies phase fractions there, otherwise bisects the stable-state property error in temperature.

### `flash_tq`

- **In plain words:** Finds the properties of a boiling mixture when you know its temperature and vapor amount. Use it for a specified liquid and vapor share.

- **Call:** `Math::RiceMath::Helmholtz::flash_tq( $fluid, $t, $quality, $rho_l0, $vapor_start )` returns a hashref. The twin `flash_tq_f32` takes the same arguments and calculates in 32-bit floats. Import the name with `use Math::RiceMath::Helmholtz qw(flash_tq);`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `fluid` | hashref | none | Hashref with the fields `t_red`, `rho_red`, `r`, `molar_mass`, `t_crit`, `p_crit`, `rho_crit`, `rho_max`, `ideal` and `residual`. | a model under the shared fluid rules |
  | `t` | numeric scalar | K | Temperature. | finite temperature with `0 < t < fluid.t_crit`, in K |
  | `quality` | numeric scalar | none | Vapor fraction of the mixture, from 0 to 1. | finite vapor mole fraction from 0 to 1, without units |
  | `rho_l0` | numeric scalar | mol/m³ | Start value for the liquid density. | finite liquid start density > 0 mol/m³ |
  | `vapor_start` | numeric scalar | mol/m³ | Start value for the vapor density. | finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence |

- **Result:** A hashref with the keys `t`, `p`, `rho_l`, `rho_v`, `rho`, `u`, `h`, `s`. `t` in K; `p` in Pa; `rho_l, rho_v, rho` in mol/m³; `u, h` in J/mol; `s` in J/(mol K).

- **Errors:** A field or input is invalid (`Math::RiceMath::Helmholtz::Error::InvalidInput`); a required value is not finite (`Math::RiceMath::Helmholtz::Error::NoValue`); or the solver fails to converge to distinct phases (`Math::RiceMath::Helmholtz::Error::NoConvergence`). Endpoint state errors also pass through.
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - `Math::RiceMath::Helmholtz::Error::NoConvergence`: Give start values that are closer to the answer, or check that the state is inside the model range.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $out = Math::RiceMath::Helmholtz::flash_tq( $fluid, 202.2, 0.5, 10860.0, 12.4 );
  printf "t=%.6g p=%.6g rho_l=%.6g rho_v=%.6g\n", $out->{t}, $out->{p}, $out->{rho_l}, $out->{rho_v};
  printf "rho=%.6g u=%.6g h=%.6g s=%.6g\n", $out->{rho}, $out->{u}, $out->{h}, $out->{s};
  ```

  ```text
  t=202.2 p=22816.3 rho_l=10343.7 rho_v=13.7386
  rho=27.4408 u=10297.4 h=11128.9 s=32.992
  ```

- **Method:** Solves saturation at temperature, then combines the two states by their mole fractions.

### `flash_tq_f32`

- **In plain words:** Finds the properties of a boiling mixture when you know its temperature and vapor amount. Use it for a specified liquid and vapor share.

- **Call:** `Math::RiceMath::Helmholtz::flash_tq_f32( $fluid, $t, $quality, $rho_l0, $vapor_start )` returns a hashref. This function rounds inputs and calculates in 32-bit floats. Use the unsuffixed function for more precision.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `fluid` | hashref | none | Hashref with the fields `t_red`, `rho_red`, `r`, `molar_mass`, `t_crit`, `p_crit`, `rho_crit`, `rho_max`, `ideal` and `residual`. | a model under the shared fluid rules |
  | `t` | numeric scalar | K | Temperature. | finite temperature with `0 < t < fluid.t_crit`, in K |
  | `quality` | numeric scalar | none | Vapor fraction of the mixture, from 0 to 1. | finite vapor mole fraction from 0 to 1, without units |
  | `rho_l0` | numeric scalar | mol/m³ | Start value for the liquid density. | finite liquid start density > 0 mol/m³ |
  | `vapor_start` | numeric scalar | mol/m³ | Start value for the vapor density. | finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence |

- **Result:** A hashref with the keys `t`, `p`, `rho_l`, `rho_v`, `rho`, `u`, `h`, `s`. `t` in K; `p` in Pa; `rho_l, rho_v, rho` in mol/m³; `u, h` in J/mol; `s` in J/(mol K).

- **Errors:** A field or input is invalid (`Math::RiceMath::Helmholtz::Error::InvalidInput`); a required value is not finite (`Math::RiceMath::Helmholtz::Error::NoValue`); or the solver fails to converge to distinct phases (`Math::RiceMath::Helmholtz::Error::NoConvergence`). Endpoint state errors also pass through.
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - `Math::RiceMath::Helmholtz::Error::NoConvergence`: Give start values that are closer to the answer, or check that the state is inside the model range.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $out = Math::RiceMath::Helmholtz::flash_tq_f32( $fluid, 202.2, 0.5, 10860.0, 12.4 );
  printf "t=%.6g p=%.6g rho_l=%.6g rho_v=%.6g\n", $out->{t}, $out->{p}, $out->{rho_l}, $out->{rho_v};
  printf "rho=%.6g u=%.6g h=%.6g s=%.6g\n", $out->{rho}, $out->{u}, $out->{h}, $out->{s};
  ```

  ```text
  t=202.2 p=22816.3 rho_l=10343.7 rho_v=13.7386
  rho=27.4407 u=10297.4 h=11128.9 s=32.992
  ```

- **Method:** Solves saturation at temperature, then combines the two states by their mole fractions.

### `flash_pq`

- **In plain words:** Finds the properties of a boiling mixture when you know its pressure and vapor amount. Use it when the mixture pressure is fixed.

- **Call:** `Math::RiceMath::Helmholtz::flash_pq( $fluid, $p, $quality, $t0, $rho_l0, $vapor_start )` returns a hashref. The twin `flash_pq_f32` takes the same arguments and calculates in 32-bit floats. Import the name with `use Math::RiceMath::Helmholtz qw(flash_pq);`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `fluid` | hashref | none | Hashref with the fields `t_red`, `rho_red`, `r`, `molar_mass`, `t_crit`, `p_crit`, `rho_crit`, `rho_max`, `ideal` and `residual`. | a model under the shared fluid rules |
  | `p` | numeric scalar | Pa | Pressure. | finite pressure with `0 < p < fluid.p_crit`, in Pa |
  | `quality` | numeric scalar | none | Vapor fraction of the mixture, from 0 to 1. | finite vapor mole fraction from 0 to 1, without units |
  | `t0` | numeric scalar | K | Start temperature for the solver. | finite start temperature with `0 < t0 < fluid.t_crit`, in K |
  | `rho_l0` | numeric scalar | mol/m³ | Start value for the liquid density. | finite liquid start density > 0 mol/m³ |
  | `vapor_start` | numeric scalar | mol/m³ | Start value for the vapor density. | finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence |

- **Result:** A hashref with the keys `t`, `p`, `rho_l`, `rho_v`, `rho`, `u`, `h`, `s`. Its keys are described under [`flash_tq`](#flash_tq). `t` in K; `p` in Pa; `rho_l, rho_v, rho` in mol/m³; `u, h` in J/mol; `s` in J/(mol K).

- **Errors:** A field or input is invalid (`Math::RiceMath::Helmholtz::Error::InvalidInput`); a required value is not finite (`Math::RiceMath::Helmholtz::Error::NoValue`); or the solver fails to converge to distinct phases (`Math::RiceMath::Helmholtz::Error::NoConvergence`). Endpoint state errors also pass through.
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - `Math::RiceMath::Helmholtz::Error::NoConvergence`: Give start values that are closer to the answer, or check that the state is inside the model range.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $out = Math::RiceMath::Helmholtz::flash_pq( $fluid, 195007.0, 0.5, 250.0, 9600.0, 100.0 );
  printf "t=%.6g p=%.6g rho_l=%.6g rho_v=%.6g\n", $out->{t}, $out->{p}, $out->{rho_l}, $out->{rho_v};
  printf "rho=%.6g u=%.6g h=%.6g s=%.6g\n", $out->{rho}, $out->{u}, $out->{h}, $out->{s};
  ```

  ```text
  t=250 p=195007 rho_l=9597.59 rho_v=100.004
  rho=197.946 u=13065.8 h=14050.9 s=37.3353
  ```

- **Method:** Solves saturation at pressure, then combines the two states by their mole fractions.

### `flash_pq_f32`

- **In plain words:** Finds the properties of a boiling mixture when you know its pressure and vapor amount. Use it when the mixture pressure is fixed.

- **Call:** `Math::RiceMath::Helmholtz::flash_pq_f32( $fluid, $p, $quality, $t0, $rho_l0, $vapor_start )` returns a hashref. This function rounds inputs and calculates in 32-bit floats. Use the unsuffixed function for more precision.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `fluid` | hashref | none | Hashref with the fields `t_red`, `rho_red`, `r`, `molar_mass`, `t_crit`, `p_crit`, `rho_crit`, `rho_max`, `ideal` and `residual`. | a model under the shared fluid rules |
  | `p` | numeric scalar | Pa | Pressure. | finite pressure with `0 < p < fluid.p_crit`, in Pa |
  | `quality` | numeric scalar | none | Vapor fraction of the mixture, from 0 to 1. | finite vapor mole fraction from 0 to 1, without units |
  | `t0` | numeric scalar | K | Start temperature for the solver. | finite start temperature with `0 < t0 < fluid.t_crit`, in K |
  | `rho_l0` | numeric scalar | mol/m³ | Start value for the liquid density. | finite liquid start density > 0 mol/m³ |
  | `vapor_start` | numeric scalar | mol/m³ | Start value for the vapor density. | finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence |

- **Result:** A hashref with the keys `t`, `p`, `rho_l`, `rho_v`, `rho`, `u`, `h`, `s`. Its keys are described under [`flash_tq`](#flash_tq). `t` in K; `p` in Pa; `rho_l, rho_v, rho` in mol/m³; `u, h` in J/mol; `s` in J/(mol K).

- **Errors:** A field or input is invalid (`Math::RiceMath::Helmholtz::Error::InvalidInput`); a required value is not finite (`Math::RiceMath::Helmholtz::Error::NoValue`); or the solver fails to converge to distinct phases (`Math::RiceMath::Helmholtz::Error::NoConvergence`). Endpoint state errors also pass through.
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - `Math::RiceMath::Helmholtz::Error::NoConvergence`: Give start values that are closer to the answer, or check that the state is inside the model range.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $out = Math::RiceMath::Helmholtz::flash_pq_f32( $fluid, 195007.0, 0.5, 250.0, 9600.0, 100.0 );
  printf "t=%.6g p=%.6g rho_l=%.6g rho_v=%.6g\n", $out->{t}, $out->{p}, $out->{rho_l}, $out->{rho_v};
  printf "rho=%.6g u=%.6g h=%.6g s=%.6g\n", $out->{rho}, $out->{u}, $out->{h}, $out->{s};
  ```

  ```text
  t=250 p=195007 rho_l=9597.59 rho_v=100.004
  rho=197.946 u=13065.8 h=14050.9 s=37.3353
  ```

- **Method:** Solves saturation at pressure, then combines the two states by their mole fractions.

### `flash_trho`

- **In plain words:** Finds whether a given amount of fluid in a fixed space splits into liquid and vapor. It returns mixture properties when a split occurs.

- **Call:** `Math::RiceMath::Helmholtz::flash_trho( $fluid, $t, $rho, $rho_l0, $vapor_start )` returns a hashref. The twin `flash_trho_f32` takes the same arguments and calculates in 32-bit floats. Import the name with `use Math::RiceMath::Helmholtz qw(flash_trho);`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `fluid` | hashref | none | Hashref with the fields `t_red`, `rho_red`, `r`, `molar_mass`, `t_crit`, `p_crit`, `rho_crit`, `rho_max`, `ideal` and `residual`. | a model under the shared fluid rules |
  | `t` | numeric scalar | K | Temperature. | finite temperature > 0 K |
  | `rho` | numeric scalar | mol/m³ | Molar density. | finite bulk molar density > 0 mol/m³ |
  | `rho_l0` | numeric scalar | mol/m³ | Start value for the liquid density. | finite liquid start density > 0 mol/m³ |
  | `vapor_start` | numeric scalar | mol/m³ | Start value for the vapor density. | finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence. The start checks apply even at or above the critical temperature |

- **Result:** A hashref with the keys `phase`, `quality`, the `State` keys with the prefix `state_`, and the `flash_tq` keys with the prefix `flash_` (for example `flash_t`). `phase` is 0 for one phase or 1 for two phases. `quality` is the vapor share. Keys that do not apply to the result are zero. Units are those of `state` and `flash_tq`.

- **Errors:** A field or input is invalid (`Math::RiceMath::Helmholtz::Error::InvalidInput`); a required value is not finite (`Math::RiceMath::Helmholtz::Error::NoValue`); or the solver fails to converge to distinct phases (`Math::RiceMath::Helmholtz::Error::NoConvergence`). State and quality calculations can also fail.
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - `Math::RiceMath::Helmholtz::Error::NoConvergence`: Give start values that are closer to the answer, or check that the state is inside the model range.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $out = Math::RiceMath::Helmholtz::flash_trho( $fluid, 202.2, 5000.0, 10860.0, 12.4 );
  printf "phase=%d quality=%.6g state_p=%.6g state_z=%.6g\n", $out->{phase}, $out->{quality}, $out->{state_p}, $out->{state_z};
  printf "state_u=%.6g state_h=%.6g state_s=%.6g state_a=%.6g\n", $out->{state_u}, $out->{state_h}, $out->{state_s}, $out->{state_a};
  printf "state_g=%.6g state_cv=%.6g state_cp=%.6g state_w=%.6g\n", $out->{state_g}, $out->{state_cv}, $out->{state_cp}, $out->{state_w};
  printf "state_dp_drho=%.6g state_dp_dt=%.6g state_ln_phi=%.6g flash_t=%.6g\n", $out->{state_dp_drho}, $out->{state_dp_dt}, $out->{state_ln_phi}, $out->{flash_t};
  printf "flash_p=%.6g flash_rho_l=%.6g flash_rho_v=%.6g flash_rho=%.6g\n", $out->{flash_p}, $out->{flash_rho_l}, $out->{flash_rho_v}, $out->{flash_rho};
  printf "flash_u=%.6g flash_h=%.6g flash_s=%.6g\n", $out->{flash_u}, $out->{flash_h}, $out->{flash_s};
  ```

  ```text
  phase=1 quality=0.0014214 state_p=0 state_z=0
  state_u=0 state_h=0 state_s=0 state_a=0
  state_g=0 state_cv=0 state_cp=0 state_w=0
  state_dp_drho=0 state_dp_dt=0 state_ln_phi=0 flash_t=202.2
  flash_p=22816.3 flash_rho_l=10343.7 flash_rho_v=13.7386 flash_rho=5000
  flash_u=1274.01 flash_h=1278.58 flash_s=-15.7237
  ```

- **Method:** Below the critical temperature, solves saturation and compares the bulk density with its endpoints; otherwise evaluates a uniform state.

### `flash_trho_f32`

- **In plain words:** Finds whether a given amount of fluid in a fixed space splits into liquid and vapor. It returns mixture properties when a split occurs.

- **Call:** `Math::RiceMath::Helmholtz::flash_trho_f32( $fluid, $t, $rho, $rho_l0, $vapor_start )` returns a hashref. This function rounds inputs and calculates in 32-bit floats. Use the unsuffixed function for more precision.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `fluid` | hashref | none | Hashref with the fields `t_red`, `rho_red`, `r`, `molar_mass`, `t_crit`, `p_crit`, `rho_crit`, `rho_max`, `ideal` and `residual`. | a model under the shared fluid rules |
  | `t` | numeric scalar | K | Temperature. | finite temperature > 0 K |
  | `rho` | numeric scalar | mol/m³ | Molar density. | finite bulk molar density > 0 mol/m³ |
  | `rho_l0` | numeric scalar | mol/m³ | Start value for the liquid density. | finite liquid start density > 0 mol/m³ |
  | `vapor_start` | numeric scalar | mol/m³ | Start value for the vapor density. | finite vapor start density with `0 < vapor_start < rho_l0`, in mol/m³ (reported as `rho_v0` in errors). Starts must be close enough for convergence. The start checks apply even at or above the critical temperature |

- **Result:** A hashref with the keys `phase`, `quality`, the `State` keys with the prefix `state_`, and the `flash_tq` keys with the prefix `flash_` (for example `flash_t`). `phase` is 0 for one phase or 1 for two phases. `quality` is the vapor share. Keys that do not apply to the result are zero. Units are those of `state` and `flash_tq`.

- **Errors:** A field or input is invalid (`Math::RiceMath::Helmholtz::Error::InvalidInput`); a required value is not finite (`Math::RiceMath::Helmholtz::Error::NoValue`); or the solver fails to converge to distinct phases (`Math::RiceMath::Helmholtz::Error::NoConvergence`). State and quality calculations can also fail.
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - `Math::RiceMath::Helmholtz::Error::NoConvergence`: Give start values that are closer to the answer, or check that the state is inside the model range.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $out = Math::RiceMath::Helmholtz::flash_trho_f32( $fluid, 202.2, 5000.0, 10860.0, 12.4 );
  printf "phase=%d quality=%.6g state_p=%.6g state_z=%.6g\n", $out->{phase}, $out->{quality}, $out->{state_p}, $out->{state_z};
  printf "state_u=%.6g state_h=%.6g state_s=%.6g state_a=%.6g\n", $out->{state_u}, $out->{state_h}, $out->{state_s}, $out->{state_a};
  printf "state_g=%.6g state_cv=%.6g state_cp=%.6g state_w=%.6g\n", $out->{state_g}, $out->{state_cv}, $out->{state_cp}, $out->{state_w};
  printf "state_dp_drho=%.6g state_dp_dt=%.6g state_ln_phi=%.6g flash_t=%.6g\n", $out->{state_dp_drho}, $out->{state_dp_dt}, $out->{state_ln_phi}, $out->{flash_t};
  printf "flash_p=%.6g flash_rho_l=%.6g flash_rho_v=%.6g flash_rho=%.6g\n", $out->{flash_p}, $out->{flash_rho_l}, $out->{flash_rho_v}, $out->{flash_rho};
  printf "flash_u=%.6g flash_h=%.6g flash_s=%.6g\n", $out->{flash_u}, $out->{flash_h}, $out->{flash_s};
  ```

  ```text
  phase=1 quality=0.0014214 state_p=0 state_z=0
  state_u=0 state_h=0 state_s=0 state_a=0
  state_g=0 state_cv=0 state_cp=0 state_w=0
  state_dp_drho=0 state_dp_dt=0 state_ln_phi=0 flash_t=202.2
  flash_p=22816.3 flash_rho_l=10343.7 flash_rho_v=13.7386 flash_rho=5000
  flash_u=1274.01 flash_h=1278.57 flash_s=-15.7237
  ```

- **Method:** Below the critical temperature, solves saturation and compares the bulk density with its endpoints; otherwise evaluates a uniform state.

### `ancillary_pressure`

- **In plain words:** Estimates boiling pressure from your fitted coefficients. Use it for a quick estimate or a starting value for a saturation solver.

- **Call:** `Math::RiceMath::Helmholtz::ancillary_pressure( $terms, $t_crit, $p_crit, $t )` returns a number. The twin `ancillary_pressure_f32` takes the same arguments and calculates in 32-bit floats. Import the name with `use Math::RiceMath::Helmholtz qw(ancillary_pressure);`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `terms` | arrayref of hashrefs | none | Arrayref of hashrefs, one for each term. | ancillary terms under the shared rules |
  | `t_crit` | numeric scalar | K | Critical temperature. | finite critical temperature > 0 K |
  | `p_crit` | numeric scalar | Pa | Critical pressure. | finite critical pressure > 0 Pa |
  | `t` | numeric scalar | K | Temperature. | finite temperature with `0 < t <= t_crit`, in K |

- **Result:** A number. Pressure in Pa. This is a fitted estimate, not a phase-balance solve.

- **Errors:** A coefficient or input is invalid (`Math::RiceMath::Helmholtz::Error::InvalidInput`), or the result is not finite (`Math::RiceMath::Helmholtz::Error::NoValue`).
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $value = Math::RiceMath::Helmholtz::ancillary_pressure( $fit, 404.45, 5036424.5, 300.0 );
  printf "%.6g\n", $value;
  ```

  ```text
  574032
  ```

- **Method:** Scales the exponential of a power sum by critical pressure.

### `ancillary_pressure_f32`

- **In plain words:** Estimates boiling pressure from your fitted coefficients. Use it for a quick estimate or a starting value for a saturation solver.

- **Call:** `Math::RiceMath::Helmholtz::ancillary_pressure_f32( $terms, $t_crit, $p_crit, $t )` returns a number. This function rounds inputs and calculates in 32-bit floats. Use the unsuffixed function for more precision.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `terms` | arrayref of hashrefs | none | Arrayref of hashrefs, one for each term. | ancillary terms under the shared rules |
  | `t_crit` | numeric scalar | K | Critical temperature. | finite critical temperature > 0 K |
  | `p_crit` | numeric scalar | Pa | Critical pressure. | finite critical pressure > 0 Pa |
  | `t` | numeric scalar | K | Temperature. | finite temperature with `0 < t <= t_crit`, in K |

- **Result:** A number. Pressure in Pa. This is a fitted estimate, not a phase-balance solve.

- **Errors:** A coefficient or input is invalid (`Math::RiceMath::Helmholtz::Error::InvalidInput`), or the result is not finite (`Math::RiceMath::Helmholtz::Error::NoValue`).
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $value = Math::RiceMath::Helmholtz::ancillary_pressure_f32( $fit, 404.45, 5036424.5, 300.0 );
  printf "%.6g\n", $value;
  ```

  ```text
  574031
  ```

- **Method:** Scales the exponential of a power sum by critical pressure.

### `ancillary_liquid_density`

- **In plain words:** Estimates boiling liquid density from your fitted coefficients. Use it for a quick estimate or a starting value for a saturation solver.

- **Call:** `Math::RiceMath::Helmholtz::ancillary_liquid_density( $terms, $t_crit, $rho_crit, $t )` returns a number. The twin `ancillary_liquid_density_f32` takes the same arguments and calculates in 32-bit floats. Import the name with `use Math::RiceMath::Helmholtz qw(ancillary_liquid_density);`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `terms` | arrayref of hashrefs | none | Arrayref of hashrefs, one for each term. | ancillary terms under the shared rules |
  | `t_crit` | numeric scalar | K | Critical temperature. | finite critical temperature > 0 K |
  | `rho_crit` | numeric scalar | mol/m³ | Critical density. | finite critical density > 0 mol/m³ |
  | `t` | numeric scalar | K | Temperature. | finite temperature with `0 < t <= t_crit`, in K |

- **Result:** A number. Liquid molar density in mol/m³. This is a fitted estimate, not a phase-balance solve.

- **Errors:** A coefficient or input is invalid (`Math::RiceMath::Helmholtz::Error::InvalidInput`), or the result is not finite (`Math::RiceMath::Helmholtz::Error::NoValue`).
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $value = Math::RiceMath::Helmholtz::ancillary_liquid_density( $liquid_fit, 404.45, 5178.6, 300.0 );
  printf "%.6g\n", $value;
  ```

  ```text
  9071.53
  ```

- **Method:** Scales one plus a power sum by critical density.

### `ancillary_liquid_density_f32`

- **In plain words:** Estimates boiling liquid density from your fitted coefficients. Use it for a quick estimate or a starting value for a saturation solver.

- **Call:** `Math::RiceMath::Helmholtz::ancillary_liquid_density_f32( $terms, $t_crit, $rho_crit, $t )` returns a number. This function rounds inputs and calculates in 32-bit floats. Use the unsuffixed function for more precision.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `terms` | arrayref of hashrefs | none | Arrayref of hashrefs, one for each term. | ancillary terms under the shared rules |
  | `t_crit` | numeric scalar | K | Critical temperature. | finite critical temperature > 0 K |
  | `rho_crit` | numeric scalar | mol/m³ | Critical density. | finite critical density > 0 mol/m³ |
  | `t` | numeric scalar | K | Temperature. | finite temperature with `0 < t <= t_crit`, in K |

- **Result:** A number. Liquid molar density in mol/m³. This is a fitted estimate, not a phase-balance solve.

- **Errors:** A coefficient or input is invalid (`Math::RiceMath::Helmholtz::Error::InvalidInput`), or the result is not finite (`Math::RiceMath::Helmholtz::Error::NoValue`).
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $value = Math::RiceMath::Helmholtz::ancillary_liquid_density_f32( $liquid_fit, 404.45, 5178.6, 300.0 );
  printf "%.6g\n", $value;
  ```

  ```text
  9071.53
  ```

- **Method:** Scales one plus a power sum by critical density.

### `ancillary_vapor_density`

- **In plain words:** Estimates boiling vapor density from your fitted coefficients. Use it for a quick estimate or a starting value for a saturation solver.

- **Call:** `Math::RiceMath::Helmholtz::ancillary_vapor_density( $terms, $t_crit, $rho_crit, $t )` returns a number. The twin `ancillary_vapor_density_f32` takes the same arguments and calculates in 32-bit floats. Import the name with `use Math::RiceMath::Helmholtz qw(ancillary_vapor_density);`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `terms` | arrayref of hashrefs | none | Arrayref of hashrefs, one for each term. | ancillary terms under the shared rules |
  | `t_crit` | numeric scalar | K | Critical temperature. | finite critical temperature > 0 K |
  | `rho_crit` | numeric scalar | mol/m³ | Critical density. | finite critical density > 0 mol/m³ |
  | `t` | numeric scalar | K | Temperature. | finite temperature with `0 < t <= t_crit`, in K |

- **Result:** A number. Vapor molar density in mol/m³. This is a fitted estimate, not a phase-balance solve.

- **Errors:** A coefficient or input is invalid (`Math::RiceMath::Helmholtz::Error::InvalidInput`), or the result is not finite (`Math::RiceMath::Helmholtz::Error::NoValue`).
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $value = Math::RiceMath::Helmholtz::ancillary_vapor_density( $fit, 404.45, 5178.6, 300.0 );
  printf "%.6g\n", $value;
  ```

  ```text
  1034.2
  ```

- **Method:** Scales the exponential of a power sum by critical density.

### `ancillary_vapor_density_f32`

- **In plain words:** Estimates boiling vapor density from your fitted coefficients. Use it for a quick estimate or a starting value for a saturation solver.

- **Call:** `Math::RiceMath::Helmholtz::ancillary_vapor_density_f32( $terms, $t_crit, $rho_crit, $t )` returns a number. This function rounds inputs and calculates in 32-bit floats. Use the unsuffixed function for more precision.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `terms` | arrayref of hashrefs | none | Arrayref of hashrefs, one for each term. | ancillary terms under the shared rules |
  | `t_crit` | numeric scalar | K | Critical temperature. | finite critical temperature > 0 K |
  | `rho_crit` | numeric scalar | mol/m³ | Critical density. | finite critical density > 0 mol/m³ |
  | `t` | numeric scalar | K | Temperature. | finite temperature with `0 < t <= t_crit`, in K |

- **Result:** A number. Vapor molar density in mol/m³. This is a fitted estimate, not a phase-balance solve.

- **Errors:** A coefficient or input is invalid (`Math::RiceMath::Helmholtz::Error::InvalidInput`), or the result is not finite (`Math::RiceMath::Helmholtz::Error::NoValue`).
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $value = Math::RiceMath::Helmholtz::ancillary_vapor_density_f32( $fit, 404.45, 5178.6, 300.0 );
  printf "%.6g\n", $value;
  ```

  ```text
  1034.2
  ```

- **Method:** Scales the exponential of a power sum by critical density.

### `ancillary_pressure_dt`

- **In plain words:** Finds how a fitted boiling pressure changes with temperature. Use it when you need the slope of your fit.

- **Call:** `Math::RiceMath::Helmholtz::ancillary_pressure_dt( $terms, $t_crit, $p_crit, $t )` returns a number. The twin `ancillary_pressure_dt_f32` takes the same arguments and calculates in 32-bit floats. Import the name with `use Math::RiceMath::Helmholtz qw(ancillary_pressure_dt);`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `terms` | arrayref of hashrefs | none | Arrayref of hashrefs, one for each term. | ancillary terms under the shared rules |
  | `t_crit` | numeric scalar | K | Critical temperature. | finite critical temperature > 0 K |
  | `p_crit` | numeric scalar | Pa | Critical pressure. | finite critical value > 0 Pa |
  | `t` | numeric scalar | K | Temperature. | finite temperature with `0 < t <= t_crit`, in K |

- **Result:** A number. Temperature slope in Pa/K.

- **Errors:** A coefficient or input is invalid (`Math::RiceMath::Helmholtz::Error::InvalidInput`), or the result is not finite (`Math::RiceMath::Helmholtz::Error::NoValue`). At the critical temperature, an exponent below one can make the slope non-finite.
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $value = Math::RiceMath::Helmholtz::ancillary_pressure_dt( $fit, 404.45, 5036424.5, 300.0 );
  printf "%.6g\n", $value;
  ```

  ```text
  15361.8
  ```

- **Method:** Differentiates the fitted power sum and applies the scale and exponential factors.

### `ancillary_pressure_dt_f32`

- **In plain words:** Finds how a fitted boiling pressure changes with temperature. Use it when you need the slope of your fit.

- **Call:** `Math::RiceMath::Helmholtz::ancillary_pressure_dt_f32( $terms, $t_crit, $p_crit, $t )` returns a number. This function rounds inputs and calculates in 32-bit floats. Use the unsuffixed function for more precision.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `terms` | arrayref of hashrefs | none | Arrayref of hashrefs, one for each term. | ancillary terms under the shared rules |
  | `t_crit` | numeric scalar | K | Critical temperature. | finite critical temperature > 0 K |
  | `p_crit` | numeric scalar | Pa | Critical pressure. | finite critical value > 0 Pa |
  | `t` | numeric scalar | K | Temperature. | finite temperature with `0 < t <= t_crit`, in K |

- **Result:** A number. Temperature slope in Pa/K.

- **Errors:** A coefficient or input is invalid (`Math::RiceMath::Helmholtz::Error::InvalidInput`), or the result is not finite (`Math::RiceMath::Helmholtz::Error::NoValue`). At the critical temperature, an exponent below one can make the slope non-finite.
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $value = Math::RiceMath::Helmholtz::ancillary_pressure_dt_f32( $fit, 404.45, 5036424.5, 300.0 );
  printf "%.6g\n", $value;
  ```

  ```text
  15361.8
  ```

- **Method:** Differentiates the fitted power sum and applies the scale and exponential factors.

### `ancillary_liquid_density_dt`

- **In plain words:** Finds how a fitted boiling liquid density changes with temperature. Use it when you need the slope of your fit.

- **Call:** `Math::RiceMath::Helmholtz::ancillary_liquid_density_dt( $terms, $t_crit, $rho_crit, $t )` returns a number. The twin `ancillary_liquid_density_dt_f32` takes the same arguments and calculates in 32-bit floats. Import the name with `use Math::RiceMath::Helmholtz qw(ancillary_liquid_density_dt);`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `terms` | arrayref of hashrefs | none | Arrayref of hashrefs, one for each term. | ancillary terms under the shared rules |
  | `t_crit` | numeric scalar | K | Critical temperature. | finite critical temperature > 0 K |
  | `rho_crit` | numeric scalar | mol/m³ | Critical density. | finite critical value > 0 mol/m³ |
  | `t` | numeric scalar | K | Temperature. | finite temperature with `0 < t <= t_crit`, in K |

- **Result:** A number. Temperature slope in mol/(m³ K).

- **Errors:** A coefficient or input is invalid (`Math::RiceMath::Helmholtz::Error::InvalidInput`), or the result is not finite (`Math::RiceMath::Helmholtz::Error::NoValue`). At the critical temperature, an exponent below one can make the slope non-finite.
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $value = Math::RiceMath::Helmholtz::ancillary_liquid_density_dt( $fit, 404.45, 5178.6, 300.0 );
  printf "%.6g\n", $value;
  ```

  ```text
  74.988
  ```

- **Method:** Differentiates the fitted power sum and applies the scale and exponential factors.

### `ancillary_liquid_density_dt_f32`

- **In plain words:** Finds how a fitted boiling liquid density changes with temperature. Use it when you need the slope of your fit.

- **Call:** `Math::RiceMath::Helmholtz::ancillary_liquid_density_dt_f32( $terms, $t_crit, $rho_crit, $t )` returns a number. This function rounds inputs and calculates in 32-bit floats. Use the unsuffixed function for more precision.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `terms` | arrayref of hashrefs | none | Arrayref of hashrefs, one for each term. | ancillary terms under the shared rules |
  | `t_crit` | numeric scalar | K | Critical temperature. | finite critical temperature > 0 K |
  | `rho_crit` | numeric scalar | mol/m³ | Critical density. | finite critical value > 0 mol/m³ |
  | `t` | numeric scalar | K | Temperature. | finite temperature with `0 < t <= t_crit`, in K |

- **Result:** A number. Temperature slope in mol/(m³ K).

- **Errors:** A coefficient or input is invalid (`Math::RiceMath::Helmholtz::Error::InvalidInput`), or the result is not finite (`Math::RiceMath::Helmholtz::Error::NoValue`). At the critical temperature, an exponent below one can make the slope non-finite.
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $value = Math::RiceMath::Helmholtz::ancillary_liquid_density_dt_f32( $fit, 404.45, 5178.6, 300.0 );
  printf "%.6g\n", $value;
  ```

  ```text
  74.988
  ```

- **Method:** Differentiates the fitted power sum and applies the scale and exponential factors.

### `ancillary_vapor_density_dt`

- **In plain words:** Finds how a fitted boiling vapor density changes with temperature. Use it when you need the slope of your fit.

- **Call:** `Math::RiceMath::Helmholtz::ancillary_vapor_density_dt( $terms, $t_crit, $rho_crit, $t )` returns a number. The twin `ancillary_vapor_density_dt_f32` takes the same arguments and calculates in 32-bit floats. Import the name with `use Math::RiceMath::Helmholtz qw(ancillary_vapor_density_dt);`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `terms` | arrayref of hashrefs | none | Arrayref of hashrefs, one for each term. | ancillary terms under the shared rules |
  | `t_crit` | numeric scalar | K | Critical temperature. | finite critical temperature > 0 K |
  | `rho_crit` | numeric scalar | mol/m³ | Critical density. | finite critical value > 0 mol/m³ |
  | `t` | numeric scalar | K | Temperature. | finite temperature with `0 < t <= t_crit`, in K |

- **Result:** A number. Temperature slope in mol/(m³ K).

- **Errors:** A coefficient or input is invalid (`Math::RiceMath::Helmholtz::Error::InvalidInput`), or the result is not finite (`Math::RiceMath::Helmholtz::Error::NoValue`). At the critical temperature, an exponent below one can make the slope non-finite.
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $value = Math::RiceMath::Helmholtz::ancillary_vapor_density_dt( $fit, 404.45, 5178.6, 300.0 );
  printf "%.6g\n", $value;
  ```

  ```text
  14.9756
  ```

- **Method:** Differentiates the fitted power sum and applies the scale and exponential factors.

### `ancillary_vapor_density_dt_f32`

- **In plain words:** Finds how a fitted boiling vapor density changes with temperature. Use it when you need the slope of your fit.

- **Call:** `Math::RiceMath::Helmholtz::ancillary_vapor_density_dt_f32( $terms, $t_crit, $rho_crit, $t )` returns a number. This function rounds inputs and calculates in 32-bit floats. Use the unsuffixed function for more precision.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `terms` | arrayref of hashrefs | none | Arrayref of hashrefs, one for each term. | ancillary terms under the shared rules |
  | `t_crit` | numeric scalar | K | Critical temperature. | finite critical temperature > 0 K |
  | `rho_crit` | numeric scalar | mol/m³ | Critical density. | finite critical value > 0 mol/m³ |
  | `t` | numeric scalar | K | Temperature. | finite temperature with `0 < t <= t_crit`, in K |

- **Result:** A number. Temperature slope in mol/(m³ K).

- **Errors:** A coefficient or input is invalid (`Math::RiceMath::Helmholtz::Error::InvalidInput`), or the result is not finite (`Math::RiceMath::Helmholtz::Error::NoValue`). At the critical temperature, an exponent below one can make the slope non-finite.
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $value = Math::RiceMath::Helmholtz::ancillary_vapor_density_dt_f32( $fit, 404.45, 5178.6, 300.0 );
  printf "%.6g\n", $value;
  ```

  ```text
  14.9756
  ```

- **Method:** Differentiates the fitted power sum and applies the scale and exponential factors.

### `surface_tension`

- **In plain words:** Estimates the force along a liquid surface from your fitted data. Use it when you need the surface tension at a given temperature.

- **Call:** `Math::RiceMath::Helmholtz::surface_tension( $terms, $t_crit, $t )` returns a number. The twin `surface_tension_f32` takes the same arguments and calculates in 32-bit floats. Import the name with `use Math::RiceMath::Helmholtz qw(surface_tension);`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `terms` | arrayref of hashrefs | none | Arrayref of hashrefs, one for each term. | ancillary terms under the shared rules; Here `n` is in N/m |
  | `t_crit` | numeric scalar | K | Critical temperature. | finite critical temperature > 0 K |
  | `t` | numeric scalar | K | Temperature. | finite temperature with `0 < t <= t_crit`, in K |

- **Result:** A number. Surface tension in N/m; zero at the critical temperature.

- **Errors:** A coefficient or input is invalid (`Math::RiceMath::Helmholtz::Error::InvalidInput`), or the result is not finite (`Math::RiceMath::Helmholtz::Error::NoValue`).
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $value = Math::RiceMath::Helmholtz::surface_tension( $liquid_fit, 404.45, 300.0 );
  printf "%.6g\n", $value;
  ```

  ```text
  0.751735
  ```

- **Method:** Adds powers of the reduced distance below the critical temperature in list order.

### `surface_tension_f32`

- **In plain words:** Estimates the force along a liquid surface from your fitted data. Use it when you need the surface tension at a given temperature.

- **Call:** `Math::RiceMath::Helmholtz::surface_tension_f32( $terms, $t_crit, $t )` returns a number. This function rounds inputs and calculates in 32-bit floats. Use the unsuffixed function for more precision.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `terms` | arrayref of hashrefs | none | Arrayref of hashrefs, one for each term. | ancillary terms under the shared rules; Here `n` is in N/m |
  | `t_crit` | numeric scalar | K | Critical temperature. | finite critical temperature > 0 K |
  | `t` | numeric scalar | K | Temperature. | finite temperature with `0 < t <= t_crit`, in K |

- **Result:** A number. Surface tension in N/m; zero at the critical temperature.

- **Errors:** A coefficient or input is invalid (`Math::RiceMath::Helmholtz::Error::InvalidInput`), or the result is not finite (`Math::RiceMath::Helmholtz::Error::NoValue`).
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $value = Math::RiceMath::Helmholtz::surface_tension_f32( $liquid_fit, 404.45, 300.0 );
  printf "%.6g\n", $value;
  ```

  ```text
  0.751735
  ```

- **Method:** Adds powers of the reduced distance below the critical temperature in list order.

### `surface_tension_dt`

- **In plain words:** Finds how surface tension changes as temperature rises. Use it to find the slope of your surface-tension fit.

- **Call:** `Math::RiceMath::Helmholtz::surface_tension_dt( $terms, $t_crit, $t )` returns a number. The twin `surface_tension_dt_f32` takes the same arguments and calculates in 32-bit floats. Import the name with `use Math::RiceMath::Helmholtz qw(surface_tension_dt);`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `terms` | arrayref of hashrefs | none | Arrayref of hashrefs, one for each term. | ancillary terms under the shared rules; Here `n` is in N/m |
  | `t_crit` | numeric scalar | K | Critical temperature. | finite critical temperature > 0 K |
  | `t` | numeric scalar | K | Temperature. | finite temperature with `0 < t <= t_crit`, in K |

- **Result:** A number. Surface-tension slope in N/(m K).

- **Errors:** A coefficient or input is invalid (`Math::RiceMath::Helmholtz::Error::InvalidInput`), or the result is not finite (`Math::RiceMath::Helmholtz::Error::NoValue`). At the critical temperature, an exponent below one can make the slope non-finite.
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $value = Math::RiceMath::Helmholtz::surface_tension_dt( $liquid_fit, 404.45, 300.0 );
  printf "%.6g\n", $value;
  ```

  ```text
  -0.00332254
  ```

- **Method:** Differentiates the power sum with respect to temperature.

### `surface_tension_dt_f32`

- **In plain words:** Finds how surface tension changes as temperature rises. Use it to find the slope of your surface-tension fit.

- **Call:** `Math::RiceMath::Helmholtz::surface_tension_dt_f32( $terms, $t_crit, $t )` returns a number. This function rounds inputs and calculates in 32-bit floats. Use the unsuffixed function for more precision.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `terms` | arrayref of hashrefs | none | Arrayref of hashrefs, one for each term. | ancillary terms under the shared rules; Here `n` is in N/m |
  | `t_crit` | numeric scalar | K | Critical temperature. | finite critical temperature > 0 K |
  | `t` | numeric scalar | K | Temperature. | finite temperature with `0 < t <= t_crit`, in K |

- **Result:** A number. Surface-tension slope in N/(m K).

- **Errors:** A coefficient or input is invalid (`Math::RiceMath::Helmholtz::Error::InvalidInput`), or the result is not finite (`Math::RiceMath::Helmholtz::Error::NoValue`). At the critical temperature, an exponent below one can make the slope non-finite.
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $value = Math::RiceMath::Helmholtz::surface_tension_dt_f32( $liquid_fit, 404.45, 300.0 );
  printf "%.6g\n", $value;
  ```

  ```text
  -0.00332254
  ```

- **Method:** Differentiates the power sum with respect to temperature.

### `ancillary_temperature`

- **In plain words:** Finds a boiling temperature from a fitted pressure curve. Use it to get a starting temperature for a more detailed solve.

- **Call:** `Math::RiceMath::Helmholtz::ancillary_temperature( $terms, $t_crit, $p_crit, $t_min, $p )` returns a number. The twin `ancillary_temperature_f32` takes the same arguments and calculates in 32-bit floats. Import the name with `use Math::RiceMath::Helmholtz qw(ancillary_temperature);`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `terms` | arrayref of hashrefs | none | Arrayref of hashrefs, one for each term. | ancillary terms under the shared rules |
  | `t_crit` | numeric scalar | K | Critical temperature. | finite critical temperature > 0 K |
  | `p_crit` | numeric scalar | Pa | Critical pressure. | finite critical pressure > 0 Pa |
  | `t_min` | numeric scalar | K | Lowest temperature of the search. | finite lower bracket temperature with `0 < t_min < t_crit`, in K |
  | `p` | numeric scalar | Pa | Pressure. | finite target pressure with `0 < p < p_crit`, in Pa. The pressure fit must increase across the interval |

- **Result:** A number. Estimated temperature in K within `[t_min, t_crit]`.

- **Errors:** An input or fit term is invalid (`Math::RiceMath::Helmholtz::Error::InvalidInput`), target pressure is below the fitted lower endpoint or an evaluation is non-finite (`Math::RiceMath::Helmholtz::Error::NoValue`), or 200 steps do not converge (`Math::RiceMath::Helmholtz::Error::NoConvergence`).
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - `Math::RiceMath::Helmholtz::Error::NoConvergence`: Give start values that are closer to the answer, or check that the state is inside the model range.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $value = Math::RiceMath::Helmholtz::ancillary_temperature( $fit, 404.45, 5036424.5, 200.0, 1000000.0 );
  printf "%.6g\n", $value;
  ```

  ```text
  322.097
  ```

- **Method:** Bisects temperature using the logarithm of fitted pressure divided by target pressure.

### `ancillary_temperature_f32`

- **In plain words:** Finds a boiling temperature from a fitted pressure curve. Use it to get a starting temperature for a more detailed solve.

- **Call:** `Math::RiceMath::Helmholtz::ancillary_temperature_f32( $terms, $t_crit, $p_crit, $t_min, $p )` returns a number. This function rounds inputs and calculates in 32-bit floats. Use the unsuffixed function for more precision.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `terms` | arrayref of hashrefs | none | Arrayref of hashrefs, one for each term. | ancillary terms under the shared rules |
  | `t_crit` | numeric scalar | K | Critical temperature. | finite critical temperature > 0 K |
  | `p_crit` | numeric scalar | Pa | Critical pressure. | finite critical pressure > 0 Pa |
  | `t_min` | numeric scalar | K | Lowest temperature of the search. | finite lower bracket temperature with `0 < t_min < t_crit`, in K |
  | `p` | numeric scalar | Pa | Pressure. | finite target pressure with `0 < p < p_crit`, in Pa. The pressure fit must increase across the interval |

- **Result:** A number. Estimated temperature in K within `[t_min, t_crit]`.

- **Errors:** An input or fit term is invalid (`Math::RiceMath::Helmholtz::Error::InvalidInput`), target pressure is below the fitted lower endpoint or an evaluation is non-finite (`Math::RiceMath::Helmholtz::Error::NoValue`), or 200 steps do not converge (`Math::RiceMath::Helmholtz::Error::NoConvergence`).
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - `Math::RiceMath::Helmholtz::Error::NoConvergence`: Give start values that are closer to the answer, or check that the state is inside the model range.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $value = Math::RiceMath::Helmholtz::ancillary_temperature_f32( $fit, 404.45, 5036424.5, 200.0, 1000000.0 );
  printf "%.6g\n", $value;
  ```

  ```text
  322.097
  ```

- **Method:** Bisects temperature using the logarithm of fitted pressure divided by target pressure.

### `saturation_p_from_ancillary`

- **In plain words:** Finds a boiling state at a known pressure with fitted curves to supply the starting values. Use it when you do not have starting densities.

- **Call:** `Math::RiceMath::Helmholtz::saturation_p_from_ancillary( $fluid, $pressure, $liquid, $vapor, $t_min, $p )` returns a hashref. The twin `saturation_p_from_ancillary_f32` takes the same arguments and calculates in 32-bit floats. Import the name with `use Math::RiceMath::Helmholtz qw(saturation_p_from_ancillary);`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `fluid` | hashref | none | Hashref with the fields `t_red`, `rho_red`, `r`, `molar_mass`, `t_crit`, `p_crit`, `rho_crit`, `rho_max`, `ideal` and `residual`. | a model under the shared fluid rules |
  | `pressure` | arrayref of hashrefs | none | List of mappings with `n` and `t` (a fit of the boiling pressure). | ancillary term lists for pressure, liquid density and vapor density under the shared rules |
  | `liquid` | arrayref of hashrefs | none | List of mappings with `n` and `t` (a fit of the liquid density). | ancillary term lists for pressure, liquid density and vapor density under the shared rules |
  | `vapor` | arrayref of hashrefs | none | List of mappings with `n` and `t` (a fit of the vapor density). | ancillary term lists for pressure, liquid density and vapor density under the shared rules |
  | `t_min` | numeric scalar | K | Lowest temperature of the search. | finite lower bracket temperature with `0 < t_min < fluid.t_crit`, in K |
  | `p` | numeric scalar | Pa | Pressure. | finite target pressure with `0 < p < fluid.p_crit`, in Pa. The pressure fit must increase and cover the target; density fits must give ordered positive starts |

- **Result:** A hashref with the keys `t`, `rho_l`, `rho_v`, `iterations`. Its keys are described under [`saturation_p`](#saturation_p). It holds temperature in K, both densities in mol/m³ and an iteration count.

- **Errors:** Fit inversion, either density fit, the fluid check or saturation solving fails; propagates `Math::RiceMath::Helmholtz::Error::InvalidInput`, `Math::RiceMath::Helmholtz::Error::NoValue` and `Math::RiceMath::Helmholtz::Error::NoConvergence`.
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - `Math::RiceMath::Helmholtz::Error::NoConvergence`: Give start values that are closer to the answer, or check that the state is inside the model range.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $out = Math::RiceMath::Helmholtz::saturation_p_from_ancillary( $fluid, $fit, $liquid_fit, $vapor_fit, 200.0, 1000000.0 );
  printf "t=%.6g rho_l=%.6g rho_v=%.6g iterations=%d\n", $out->{t}, $out->{rho_l}, $out->{rho_v}, $out->{iterations};
  ```

  ```text
  t=311.082 rho_l=8657.82 rho_v=481.735 iterations=6
  ```

- **Method:** Inverts the pressure fit, evaluates both density fits, then calls `saturation_p` with these starts.

### `saturation_p_from_ancillary_f32`

- **In plain words:** Finds a boiling state at a known pressure with fitted curves to supply the starting values. Use it when you do not have starting densities.

- **Call:** `Math::RiceMath::Helmholtz::saturation_p_from_ancillary_f32( $fluid, $pressure, $liquid, $vapor, $t_min, $p )` returns a hashref. This function rounds inputs and calculates in 32-bit floats. Use the unsuffixed function for more precision.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `fluid` | hashref | none | Hashref with the fields `t_red`, `rho_red`, `r`, `molar_mass`, `t_crit`, `p_crit`, `rho_crit`, `rho_max`, `ideal` and `residual`. | a model under the shared fluid rules |
  | `pressure` | arrayref of hashrefs | none | List of mappings with `n` and `t` (a fit of the boiling pressure). | ancillary term lists for pressure, liquid density and vapor density under the shared rules |
  | `liquid` | arrayref of hashrefs | none | List of mappings with `n` and `t` (a fit of the liquid density). | ancillary term lists for pressure, liquid density and vapor density under the shared rules |
  | `vapor` | arrayref of hashrefs | none | List of mappings with `n` and `t` (a fit of the vapor density). | ancillary term lists for pressure, liquid density and vapor density under the shared rules |
  | `t_min` | numeric scalar | K | Lowest temperature of the search. | finite lower bracket temperature with `0 < t_min < fluid.t_crit`, in K |
  | `p` | numeric scalar | Pa | Pressure. | finite target pressure with `0 < p < fluid.p_crit`, in Pa. The pressure fit must increase and cover the target; density fits must give ordered positive starts |

- **Result:** A hashref with the keys `t`, `rho_l`, `rho_v`, `iterations`. Its keys are described under [`saturation_p`](#saturation_p). It holds temperature in K, both densities in mol/m³ and an iteration count.

- **Errors:** Fit inversion, either density fit, the fluid check or saturation solving fails; propagates `Math::RiceMath::Helmholtz::Error::InvalidInput`, `Math::RiceMath::Helmholtz::Error::NoValue` and `Math::RiceMath::Helmholtz::Error::NoConvergence`.
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - `Math::RiceMath::Helmholtz::Error::NoConvergence`: Give start values that are closer to the answer, or check that the state is inside the model range.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $out = Math::RiceMath::Helmholtz::saturation_p_from_ancillary_f32( $fluid, $fit, $liquid_fit, $vapor_fit, 200.0, 1000000.0 );
  printf "t=%.6g rho_l=%.6g rho_v=%.6g iterations=%d\n", $out->{t}, $out->{rho_l}, $out->{rho_v}, $out->{iterations};
  ```

  ```text
  t=311.082 rho_l=8657.82 rho_v=481.735 iterations=5
  ```

- **Method:** Inverts the pressure fit, evaluates both density fits, then calls `saturation_p` with these starts.

### `virial_b`

- **In plain words:** Finds the first correction to ideal-gas behavior as density rises. Use it for a gas at low density.

- **Call:** `Math::RiceMath::Helmholtz::virial_b( $fluid, $t )` returns a number. The twin `virial_b_f32` takes the same arguments and calculates in 32-bit floats. Import the name with `use Math::RiceMath::Helmholtz qw(virial_b);`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `fluid` | hashref | none | Hashref with the fields `t_red`, `rho_red`, `r`, `molar_mass`, `t_crit`, `p_crit`, `rho_crit`, `rho_max`, `ideal` and `residual`. | a model under the shared fluid rules |
  | `t` | numeric scalar | K | Temperature. | finite temperature > 0 K |

- **Result:** A number. Second virial coefficient in m³/mol; either sign is allowed.

- **Errors:** A fluid field or temperature is invalid (`Math::RiceMath::Helmholtz::Error::InvalidInput`), or a required value is not finite (`Math::RiceMath::Helmholtz::Error::NoValue`); energy errors pass through.
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $value = Math::RiceMath::Helmholtz::virial_b( $fluid, 200.0 );
  printf "%.6g\n", $value;
  ```

  ```text
  -0.000901791
  ```

- **Method:** Evaluates the first residual density derivative at zero density and divides by the reference density.

### `virial_b_f32`

- **In plain words:** Finds the first correction to ideal-gas behavior as density rises. Use it for a gas at low density.

- **Call:** `Math::RiceMath::Helmholtz::virial_b_f32( $fluid, $t )` returns a number. This function rounds inputs and calculates in 32-bit floats. Use the unsuffixed function for more precision.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `fluid` | hashref | none | Hashref with the fields `t_red`, `rho_red`, `r`, `molar_mass`, `t_crit`, `p_crit`, `rho_crit`, `rho_max`, `ideal` and `residual`. | a model under the shared fluid rules |
  | `t` | numeric scalar | K | Temperature. | finite temperature > 0 K |

- **Result:** A number. Second virial coefficient in m³/mol; either sign is allowed.

- **Errors:** A fluid field or temperature is invalid (`Math::RiceMath::Helmholtz::Error::InvalidInput`), or a required value is not finite (`Math::RiceMath::Helmholtz::Error::NoValue`); energy errors pass through.
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $value = Math::RiceMath::Helmholtz::virial_b_f32( $fluid, 200.0 );
  printf "%.6g\n", $value;
  ```

  ```text
  -0.000901791
  ```

- **Method:** Evaluates the first residual density derivative at zero density and divides by the reference density.

### `virial_c`

- **In plain words:** Finds the next correction to ideal-gas behavior at low density. Use it when the first correction alone is not enough.

- **Call:** `Math::RiceMath::Helmholtz::virial_c( $fluid, $t )` returns a number. The twin `virial_c_f32` takes the same arguments and calculates in 32-bit floats. Import the name with `use Math::RiceMath::Helmholtz qw(virial_c);`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `fluid` | hashref | none | Hashref with the fields `t_red`, `rho_red`, `r`, `molar_mass`, `t_crit`, `p_crit`, `rho_crit`, `rho_max`, `ideal` and `residual`. | a model under the shared fluid rules |
  | `t` | numeric scalar | K | Temperature. | finite temperature > 0 K |

- **Result:** A number. Third virial coefficient in m⁶/mol²; either sign is allowed.

- **Errors:** A fluid field or temperature is invalid (`Math::RiceMath::Helmholtz::Error::InvalidInput`), or a required value is not finite (`Math::RiceMath::Helmholtz::Error::NoValue`); energy errors pass through.
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $value = Math::RiceMath::Helmholtz::virial_c( $fluid, 200.0 );
  printf "%.6g\n", $value;
  ```

  ```text
  6.4e-08
  ```

- **Method:** Evaluates the second residual density derivative at zero density and divides by the squared reference density.

### `virial_c_f32`

- **In plain words:** Finds the next correction to ideal-gas behavior at low density. Use it when the first correction alone is not enough.

- **Call:** `Math::RiceMath::Helmholtz::virial_c_f32( $fluid, $t )` returns a number. This function rounds inputs and calculates in 32-bit floats. Use the unsuffixed function for more precision.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `fluid` | hashref | none | Hashref with the fields `t_red`, `rho_red`, `r`, `molar_mass`, `t_crit`, `p_crit`, `rho_crit`, `rho_max`, `ideal` and `residual`. | a model under the shared fluid rules |
  | `t` | numeric scalar | K | Temperature. | finite temperature > 0 K |

- **Result:** A number. Third virial coefficient in m⁶/mol²; either sign is allowed.

- **Errors:** A fluid field or temperature is invalid (`Math::RiceMath::Helmholtz::Error::InvalidInput`), or a required value is not finite (`Math::RiceMath::Helmholtz::Error::NoValue`); energy errors pass through.
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $value = Math::RiceMath::Helmholtz::virial_c_f32( $fluid, 200.0 );
  printf "%.6g\n", $value;
  ```

  ```text
  6.4e-08
  ```

- **Method:** Evaluates the second residual density derivative at zero density and divides by the squared reference density.

### `virial_b_dt`

- **In plain words:** Finds how the first low-density gas correction changes with temperature. Use it to study temperature effects in a dilute gas.

- **Call:** `Math::RiceMath::Helmholtz::virial_b_dt( $fluid, $t )` returns a number. The twin `virial_b_dt_f32` takes the same arguments and calculates in 32-bit floats. Import the name with `use Math::RiceMath::Helmholtz qw(virial_b_dt);`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `fluid` | hashref | none | Hashref with the fields `t_red`, `rho_red`, `r`, `molar_mass`, `t_crit`, `p_crit`, `rho_crit`, `rho_max`, `ideal` and `residual`. | a model under the shared fluid rules |
  | `t` | numeric scalar | K | Temperature. | finite temperature > 0 K |

- **Result:** A number. Temperature derivative of the second virial coefficient in m³/(mol K).

- **Errors:** A fluid field or temperature is invalid (`Math::RiceMath::Helmholtz::Error::InvalidInput`), or a required value is not finite (`Math::RiceMath::Helmholtz::Error::NoValue`); energy errors pass through.
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $value = Math::RiceMath::Helmholtz::virial_b_dt( $fluid, 200.0 );
  printf "%.6g\n", $value;
  ```

  ```text
  7.36371e-06
  ```

- **Method:** Uses the mixed residual derivative at zero density and changes from reduced to physical temperature.

### `virial_b_dt_f32`

- **In plain words:** Finds how the first low-density gas correction changes with temperature. Use it to study temperature effects in a dilute gas.

- **Call:** `Math::RiceMath::Helmholtz::virial_b_dt_f32( $fluid, $t )` returns a number. This function rounds inputs and calculates in 32-bit floats. Use the unsuffixed function for more precision.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `fluid` | hashref | none | Hashref with the fields `t_red`, `rho_red`, `r`, `molar_mass`, `t_crit`, `p_crit`, `rho_crit`, `rho_max`, `ideal` and `residual`. | a model under the shared fluid rules |
  | `t` | numeric scalar | K | Temperature. | finite temperature > 0 K |

- **Result:** A number. Temperature derivative of the second virial coefficient in m³/(mol K).

- **Errors:** A fluid field or temperature is invalid (`Math::RiceMath::Helmholtz::Error::InvalidInput`), or a required value is not finite (`Math::RiceMath::Helmholtz::Error::NoValue`); energy errors pass through.
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $value = Math::RiceMath::Helmholtz::virial_b_dt_f32( $fluid, 200.0 );
  printf "%.6g\n", $value;
  ```

  ```text
  7.36371e-06
  ```

- **Method:** Uses the mixed residual derivative at zero density and changes from reduced to physical temperature.

### `joule_thomson_zero_density`

- **In plain words:** Finds whether a very dilute gas cools or warms during a pressure drop at fixed enthalpy. Use it for the limit as gas density approaches zero.

- **Call:** `Math::RiceMath::Helmholtz::joule_thomson_zero_density( $fluid, $t )` returns a number. The twin `joule_thomson_zero_density_f32` takes the same arguments and calculates in 32-bit floats. Import the name with `use Math::RiceMath::Helmholtz qw(joule_thomson_zero_density);`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `fluid` | hashref | none | Hashref with the fields `t_red`, `rho_red`, `r`, `molar_mass`, `t_crit`, `p_crit`, `rho_crit`, `rho_max`, `ideal` and `residual`. | a model under the shared fluid rules |
  | `t` | numeric scalar | K | Temperature. | finite temperature > 0 K |

- **Result:** A number. Limiting Joule-Thomson coefficient in K/Pa.

- **Errors:** A fluid field or temperature is invalid (`Math::RiceMath::Helmholtz::Error::InvalidInput`), or a required value is not finite (`Math::RiceMath::Helmholtz::Error::NoValue`); energy errors pass through.
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $value = Math::RiceMath::Helmholtz::joule_thomson_zero_density( $fluid, 300.0 );
  printf "%.6g\n", $value;
  ```

  ```text
  3.47697e-05
  ```

- **Method:** Combines the second virial coefficient and its temperature derivative with the ideal-gas heat capacity.

### `joule_thomson_zero_density_f32`

- **In plain words:** Finds whether a very dilute gas cools or warms during a pressure drop at fixed enthalpy. Use it for the limit as gas density approaches zero.

- **Call:** `Math::RiceMath::Helmholtz::joule_thomson_zero_density_f32( $fluid, $t )` returns a number. This function rounds inputs and calculates in 32-bit floats. Use the unsuffixed function for more precision.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `fluid` | hashref | none | Hashref with the fields `t_red`, `rho_red`, `r`, `molar_mass`, `t_crit`, `p_crit`, `rho_crit`, `rho_max`, `ideal` and `residual`. | a model under the shared fluid rules |
  | `t` | numeric scalar | K | Temperature. | finite temperature > 0 K |

- **Result:** A number. Limiting Joule-Thomson coefficient in K/Pa.

- **Errors:** A fluid field or temperature is invalid (`Math::RiceMath::Helmholtz::Error::InvalidInput`), or a required value is not finite (`Math::RiceMath::Helmholtz::Error::NoValue`); energy errors pass through.
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $value = Math::RiceMath::Helmholtz::joule_thomson_zero_density_f32( $fluid, 300.0 );
  printf "%.6g\n", $value;
  ```

  ```text
  3.47697e-05
  ```

- **Method:** Combines the second virial coefficient and its temperature derivative with the ideal-gas heat capacity.

### `boyle_temperature`

- **In plain words:** Finds a temperature where the first low-density correction to ideal-gas behavior is zero. Use it to locate a Boyle temperature within your chosen limits.

- **Call:** `Math::RiceMath::Helmholtz::boyle_temperature( $fluid, $t_lo, $t_hi )` returns a number. The twin `boyle_temperature_f32` takes the same arguments and calculates in 32-bit floats. Import the name with `use Math::RiceMath::Helmholtz qw(boyle_temperature);`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `fluid` | hashref | none | Hashref with the fields `t_red`, `rho_red`, `r`, `molar_mass`, `t_crit`, `p_crit`, `rho_crit`, `rho_max`, `ideal` and `residual`. | a model under the shared fluid rules |
  | `t_lo` | numeric scalar | K | Lowest temperature to search. | finite bracket temperatures in K with `0 < t_lo < t_hi`; the target must change sign or be zero at an endpoint |
  | `t_hi` | numeric scalar | K | Highest temperature to search. | finite bracket temperatures in K with `0 < t_lo < t_hi`; the target must change sign or be zero at an endpoint |

- **Result:** A number. A root temperature in K within the bracket; the interval can contain more than one root.

- **Errors:** A field or endpoint is invalid (`Math::RiceMath::Helmholtz::Error::InvalidInput`), the endpoint signs agree without a zero, or a required value is not finite (`Math::RiceMath::Helmholtz::Error::NoValue`).
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $value = Math::RiceMath::Helmholtz::boyle_temperature( $fluid, 500.0, 3000.0 );
  printf "%.6g\n", $value;
  ```

  ```text
  1436.35
  ```

- **Method:** Bisects until a zero or adjacent stored temperatures are reached, and returns the last midpoint after at most 200 steps.

### `boyle_temperature_f32`

- **In plain words:** Finds a temperature where the first low-density correction to ideal-gas behavior is zero. Use it to locate a Boyle temperature within your chosen limits.

- **Call:** `Math::RiceMath::Helmholtz::boyle_temperature_f32( $fluid, $t_lo, $t_hi )` returns a number. This function rounds inputs and calculates in 32-bit floats. Use the unsuffixed function for more precision.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `fluid` | hashref | none | Hashref with the fields `t_red`, `rho_red`, `r`, `molar_mass`, `t_crit`, `p_crit`, `rho_crit`, `rho_max`, `ideal` and `residual`. | a model under the shared fluid rules |
  | `t_lo` | numeric scalar | K | Lowest temperature to search. | finite bracket temperatures in K with `0 < t_lo < t_hi`; the target must change sign or be zero at an endpoint |
  | `t_hi` | numeric scalar | K | Highest temperature to search. | finite bracket temperatures in K with `0 < t_lo < t_hi`; the target must change sign or be zero at an endpoint |

- **Result:** A number. A root temperature in K within the bracket; the interval can contain more than one root.

- **Errors:** A field or endpoint is invalid (`Math::RiceMath::Helmholtz::Error::InvalidInput`), the endpoint signs agree without a zero, or a required value is not finite (`Math::RiceMath::Helmholtz::Error::NoValue`).
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $value = Math::RiceMath::Helmholtz::boyle_temperature_f32( $fluid, 500.0, 3000.0 );
  printf "%.6g\n", $value;
  ```

  ```text
  1436.35
  ```

- **Method:** Bisects until a zero or adjacent stored temperatures are reached, and returns the last midpoint after at most 200 steps.

### `joule_thomson_inversion_zero_density`

- **In plain words:** Finds where a very dilute gas changes between cooling and warming during a pressure drop. Use it to locate this change within a temperature interval.

- **Call:** `Math::RiceMath::Helmholtz::joule_thomson_inversion_zero_density( $fluid, $t_lo, $t_hi )` returns a number. The twin `joule_thomson_inversion_zero_density_f32` takes the same arguments and calculates in 32-bit floats. Import the name with `use Math::RiceMath::Helmholtz qw(joule_thomson_inversion_zero_density);`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `fluid` | hashref | none | Hashref with the fields `t_red`, `rho_red`, `r`, `molar_mass`, `t_crit`, `p_crit`, `rho_crit`, `rho_max`, `ideal` and `residual`. | a model under the shared fluid rules |
  | `t_lo` | numeric scalar | K | Lowest temperature to search. | finite bracket temperatures in K with `0 < t_lo < t_hi`; the target must change sign or be zero at an endpoint |
  | `t_hi` | numeric scalar | K | Highest temperature to search. | finite bracket temperatures in K with `0 < t_lo < t_hi`; the target must change sign or be zero at an endpoint |

- **Result:** A number. A root temperature in K within the bracket; the interval can contain more than one root.

- **Errors:** A field or endpoint is invalid (`Math::RiceMath::Helmholtz::Error::InvalidInput`), the endpoint signs agree without a zero, or a required value is not finite (`Math::RiceMath::Helmholtz::Error::NoValue`).
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $value = Math::RiceMath::Helmholtz::joule_thomson_inversion_zero_density( $fluid, 1000.0, 6000.0 );
  printf "%.6g\n", $value;
  ```

  ```text
  2500.78
  ```

- **Method:** Bisects until a zero or adjacent stored temperatures are reached, and returns the last midpoint after at most 200 steps.

### `joule_thomson_inversion_zero_density_f32`

- **In plain words:** Finds where a very dilute gas changes between cooling and warming during a pressure drop. Use it to locate this change within a temperature interval.

- **Call:** `Math::RiceMath::Helmholtz::joule_thomson_inversion_zero_density_f32( $fluid, $t_lo, $t_hi )` returns a number. This function rounds inputs and calculates in 32-bit floats. Use the unsuffixed function for more precision.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `fluid` | hashref | none | Hashref with the fields `t_red`, `rho_red`, `r`, `molar_mass`, `t_crit`, `p_crit`, `rho_crit`, `rho_max`, `ideal` and `residual`. | a model under the shared fluid rules |
  | `t_lo` | numeric scalar | K | Lowest temperature to search. | finite bracket temperatures in K with `0 < t_lo < t_hi`; the target must change sign or be zero at an endpoint |
  | `t_hi` | numeric scalar | K | Highest temperature to search. | finite bracket temperatures in K with `0 < t_lo < t_hi`; the target must change sign or be zero at an endpoint |

- **Result:** A number. A root temperature in K within the bracket; the interval can contain more than one root.

- **Errors:** A field or endpoint is invalid (`Math::RiceMath::Helmholtz::Error::InvalidInput`), the endpoint signs agree without a zero, or a required value is not finite (`Math::RiceMath::Helmholtz::Error::NoValue`).
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $value = Math::RiceMath::Helmholtz::joule_thomson_inversion_zero_density_f32( $fluid, 1000.0, 6000.0 );
  printf "%.6g\n", $value;
  ```

  ```text
  2500.78
  ```

- **Method:** Bisects until a zero or adjacent stored temperatures are reached, and returns the last midpoint after at most 200 steps.

### Measured inputs

Use this section when the temperature comes from a measurement with a known standard deviation.
The plain calls do not change. Plain numbers give the same result, type and errors as before.
Eight calls (and their `_f32` forms) take a hash `{ value => ..., std_dev => ... }` in place of the temperature `t`:
`ancillary_pressure`, `ancillary_liquid_density`, `ancillary_vapor_density`, their `_dt` forms,
`surface_tension` and `surface_tension_dt`. The constants, such as `t_crit`, and the term list stay plain numbers.

```perl
my $terms = [ { n => -4.0, t => 1.5 }, { n => 1.25, t => 2.5 }, { n => 0.75, t => 1.75 } ];  # synthetic terms
my $plain    = ancillary_pressure( $terms, 250, 2e6, 200 );                                    # a number
my $measured = ancillary_pressure( $terms, 250, 2e6, { value => 200, std_dev => 0.5 } );
# $measured->{value} equals $plain (same bits); $measured->{std_dev} is the deviation of the pressure
# $measured->{gradient} is [dp/dt]; $measured->{unavailable} is an empty hash for these calls
```

The call treats the inputs as independent and adds their variances: `std_dev**2 = gradient[0]**2 * 0.5**2`.
An input with `std_dev => 0` is exact. A negative, infinite or NaN `std_dev` raises an error that names `std_dev`.
A RiceMath Uncertain object raises an error, because a plain hash cannot keep its correlations.

Two results that share a cause are not independent. Use the gradient to add the correlation yourself.
For two temperatures with correlation `$rho`, the variance of the difference of the two pressures is
`g1**2 * s1**2 + g2**2 * s2**2 - 2 * rho * g1 * g2 * s1 * s2`:

```perl
my $a   = ancillary_pressure( $terms, 250, 2e6, { value => 200, std_dev => 0.5 } );
my $b   = ancillary_pressure( $terms, 250, 2e6, { value => 210, std_dev => 0.5 } );
my $rho = 0.8;
my $variance = ( $a->{gradient}[0] * 0.5 )**2 + ( $b->{gradient}[0] * 0.5 )**2
    - 2 * $rho * $a->{gradient}[0] * $b->{gradient}[0] * 0.5 * 0.5;
```

A two-deviation interval of `t` that leaves the range of the function still returns the result.
The call also warns with `carp`: `near_limit: t`. A slope that is infinite at `t = t_crit` with `std_dev > 0`
leaves no output: the call raises an error that starts with `unavailable`.

### `water_viscosity`

- **In plain words:** Finds how strongly ordinary water resists flow, without the extra effect near its critical point.

- **Call:** `Math::RiceMath::Helmholtz::water_viscosity( $t, $rho )` returns a number. The twin `water_viscosity_f32` takes the same arguments and calculates in 32-bit floats. Import the name with `use Math::RiceMath::Helmholtz qw(water_viscosity);`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `t` | numeric scalar | K | Temperature. | finite, > 0 K |
  | `rho` | numeric scalar | kg/m³ | Density. | finite, >= 0 kg/m³ |

- **Result:** A plain number: the viscosity in Pa s.

- **Errors:** an input is invalid (`Math::RiceMath::Helmholtz::Error::InvalidInput`); a value is not finite or the result is not usable (`Math::RiceMath::Helmholtz::Error::NoValue`).
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $out = Math::RiceMath::Helmholtz::water_viscosity( 298.15, 998.0 );
  printf "viscosity=%.6g\n", $out;
  ```

  ```text
  viscosity=0.000889735
  ```

- **Method:** IAPWS R12-08 base correlation.

### `water_viscosity_f32`

- **In plain words:** Finds how strongly ordinary water resists flow, without the extra effect near its critical point.

- **Call:** `Math::RiceMath::Helmholtz::water_viscosity_f32( $t, $rho )` returns a number. This function rounds inputs and calculates in 32-bit floats. Use the unsuffixed function for more precision.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `t` | numeric scalar | K | Temperature. | finite, > 0 K |
  | `rho` | numeric scalar | kg/m³ | Density. | finite, >= 0 kg/m³ |

- **Result:** A plain number: the viscosity in Pa s.

- **Errors:** an input is invalid (`Math::RiceMath::Helmholtz::Error::InvalidInput`); a value is not finite or the result is not usable (`Math::RiceMath::Helmholtz::Error::NoValue`).
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $out = Math::RiceMath::Helmholtz::water_viscosity_f32( 298.15, 998.0 );
  printf "viscosity=%.6g\n", $out;
  ```

  ```text
  viscosity=0.000889734
  ```

- **Method:** IAPWS R12-08 base correlation.

### `water_viscosity_enhanced`

- **In plain words:** Finds how strongly ordinary water resists flow, with the extra effect near its critical point.

- **Call:** `Math::RiceMath::Helmholtz::water_viscosity_enhanced( $t, $rho, $drho_dp, $drho_dp_ref )` returns a number. The twin `water_viscosity_enhanced_f32` takes the same arguments and calculates in 32-bit floats. Import the name with `use Math::RiceMath::Helmholtz qw(water_viscosity_enhanced);`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `t` | numeric scalar | K | Temperature. | finite, > 0 K |
  | `rho` | numeric scalar | kg/m³ | Density. | finite, >= 0 kg/m³ |
  | `drho_dp` | numeric scalar | kg/(m³ Pa) | Slope of density with pressure at `t`. | finite, >= 0 |
  | `drho_dp_ref` | numeric scalar | kg/(m³ Pa) | The same slope at 970.644 K and the same density. | finite, >= 0 |

- **Result:** A plain number: the viscosity in Pa s.

- **Errors:** an input is invalid (`Math::RiceMath::Helmholtz::Error::InvalidInput`); a value is not finite or the result is not usable (`Math::RiceMath::Helmholtz::Error::NoValue`).
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $out = Math::RiceMath::Helmholtz::water_viscosity_enhanced( 298.15, 998.0, 0.0, 0.0 );
  printf "viscosity=%.6g\n", $out;
  ```

  ```text
  viscosity=0.000889735
  ```

- **Method:** IAPWS R12-08 scientific critical enhancement.

### `water_viscosity_enhanced_f32`

- **In plain words:** Finds how strongly ordinary water resists flow, with the extra effect near its critical point.

- **Call:** `Math::RiceMath::Helmholtz::water_viscosity_enhanced_f32( $t, $rho, $drho_dp, $drho_dp_ref )` returns a number. This function rounds inputs and calculates in 32-bit floats. Use the unsuffixed function for more precision.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `t` | numeric scalar | K | Temperature. | finite, > 0 K |
  | `rho` | numeric scalar | kg/m³ | Density. | finite, >= 0 kg/m³ |
  | `drho_dp` | numeric scalar | kg/(m³ Pa) | Slope of density with pressure at `t`. | finite, >= 0 |
  | `drho_dp_ref` | numeric scalar | kg/(m³ Pa) | The same slope at 970.644 K and the same density. | finite, >= 0 |

- **Result:** A plain number: the viscosity in Pa s.

- **Errors:** an input is invalid (`Math::RiceMath::Helmholtz::Error::InvalidInput`); a value is not finite or the result is not usable (`Math::RiceMath::Helmholtz::Error::NoValue`).
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $out = Math::RiceMath::Helmholtz::water_viscosity_enhanced_f32( 298.15, 998.0, 0.0, 0.0 );
  printf "viscosity=%.6g\n", $out;
  ```

  ```text
  viscosity=0.000889734
  ```

- **Method:** IAPWS R12-08 scientific critical enhancement.

### `water_conductivity`

- **In plain words:** Finds how well ordinary water conducts heat, without the extra effect near its critical point.

- **Call:** `Math::RiceMath::Helmholtz::water_conductivity( $t, $rho )` returns a number. The twin `water_conductivity_f32` takes the same arguments and calculates in 32-bit floats. Import the name with `use Math::RiceMath::Helmholtz qw(water_conductivity);`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `t` | numeric scalar | K | Temperature. | finite, > 0 K |
  | `rho` | numeric scalar | kg/m³ | Density. | finite, >= 0 kg/m³ |

- **Result:** A plain number: the conductivity in W/(m K).

- **Errors:** an input is invalid (`Math::RiceMath::Helmholtz::Error::InvalidInput`); a value is not finite or the result is not usable (`Math::RiceMath::Helmholtz::Error::NoValue`).
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $out = Math::RiceMath::Helmholtz::water_conductivity( 298.15, 998.0 );
  printf "conductivity=%.6g\n", $out;
  ```

  ```text
  conductivity=0.607713
  ```

- **Method:** IAPWS R15-11 base correlation.

### `water_conductivity_f32`

- **In plain words:** Finds how well ordinary water conducts heat, without the extra effect near its critical point.

- **Call:** `Math::RiceMath::Helmholtz::water_conductivity_f32( $t, $rho )` returns a number. This function rounds inputs and calculates in 32-bit floats. Use the unsuffixed function for more precision.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `t` | numeric scalar | K | Temperature. | finite, > 0 K |
  | `rho` | numeric scalar | kg/m³ | Density. | finite, >= 0 kg/m³ |

- **Result:** A plain number: the conductivity in W/(m K).

- **Errors:** an input is invalid (`Math::RiceMath::Helmholtz::Error::InvalidInput`); a value is not finite or the result is not usable (`Math::RiceMath::Helmholtz::Error::NoValue`).
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $out = Math::RiceMath::Helmholtz::water_conductivity_f32( 298.15, 998.0 );
  printf "conductivity=%.6g\n", $out;
  ```

  ```text
  conductivity=0.607711
  ```

- **Method:** IAPWS R15-11 base correlation.

### `water_conductivity_enhanced`

- **In plain words:** Finds how well ordinary water conducts heat, with the extra effect near its critical point.

- **Call:** `Math::RiceMath::Helmholtz::water_conductivity_enhanced( $t, $rho, $critical )` returns a number. The twin `water_conductivity_enhanced_f32` takes the same arguments and calculates in 32-bit floats. Import the name with `use Math::RiceMath::Helmholtz qw(water_conductivity_enhanced);`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `t` | numeric scalar | K | Temperature. | finite, > 0 K |
  | `rho` | numeric scalar | kg/m³ | Density. | finite, >= 0 kg/m³ |
  | `critical` | hashref | mixed | Hashref with `cp`, `cv` (J/(kg K)), `viscosity` (Pa s), `drho_dp` and `drho_dp_ref` (kg/(m³ Pa)). | `cp >= cv > 0`, `viscosity > 0`, both slopes >= 0, all finite |

- **Result:** A plain number: the conductivity in W/(m K).

- **Errors:** an input is invalid (`Math::RiceMath::Helmholtz::Error::InvalidInput`); a value is not finite or the result is not usable (`Math::RiceMath::Helmholtz::Error::NoValue`).
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $out = Math::RiceMath::Helmholtz::water_conductivity_enhanced( 647.35, 322.0,
      { cp => 10000.0, cv => 3000.0, viscosity => 4e-5, drho_dp => 0.0, drho_dp_ref => 1e-6 } );
  printf "conductivity=%.6g\n", $out;
  ```

  ```text
  conductivity=0.256242
  ```

- **Method:** IAPWS R15-11 scientific critical enhancement.

### `water_conductivity_enhanced_f32`

- **In plain words:** Finds how well ordinary water conducts heat, with the extra effect near its critical point.

- **Call:** `Math::RiceMath::Helmholtz::water_conductivity_enhanced_f32( $t, $rho, $critical )` returns a number. This function rounds inputs and calculates in 32-bit floats. Use the unsuffixed function for more precision.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `t` | numeric scalar | K | Temperature. | finite, > 0 K |
  | `rho` | numeric scalar | kg/m³ | Density. | finite, >= 0 kg/m³ |
  | `critical` | hashref | mixed | Hashref with `cp`, `cv` (J/(kg K)), `viscosity` (Pa s), `drho_dp` and `drho_dp_ref` (kg/(m³ Pa)). | `cp >= cv > 0`, `viscosity > 0`, both slopes >= 0, all finite |

- **Result:** A plain number: the conductivity in W/(m K).

- **Errors:** an input is invalid (`Math::RiceMath::Helmholtz::Error::InvalidInput`); a value is not finite or the result is not usable (`Math::RiceMath::Helmholtz::Error::NoValue`).
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $out = Math::RiceMath::Helmholtz::water_conductivity_enhanced_f32( 647.35, 322.0,
      { cp => 10000.0, cv => 3000.0, viscosity => 4e-5, drho_dp => 0.0, drho_dp_ref => 1e-6 } );
  printf "conductivity=%.6g\n", $out;
  ```

  ```text
  conductivity=0.256242
  ```

- **Method:** IAPWS R15-11 scientific critical enhancement.

### `melting_pressure`

- **In plain words:** Finds the pressure at which ordinary water ice melts at a given temperature.

- **Call:** `Math::RiceMath::Helmholtz::melting_pressure( $ice, $t )` returns a number. The twin `melting_pressure_f32` takes the same arguments and calculates in 32-bit floats. Import the name with `use Math::RiceMath::Helmholtz qw(melting_pressure);`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `ice` | integer | none | Ice form: 0 for Ih, 1 for III, 2 for V, 3 for VI, 4 for VII. | an integer from 0 to 4 |
  | `t` | numeric scalar | K | Temperature. | finite, inside the range that `melting_range` gives for the ice form |

- **Result:** A plain number: the melting pressure in Pa.

- **Errors:** an input is invalid (`Math::RiceMath::Helmholtz::Error::InvalidInput`); a value is not finite or the result is not usable (`Math::RiceMath::Helmholtz::Error::NoValue`).
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $out = Math::RiceMath::Helmholtz::melting_pressure( 0, 260.0 );
  printf "pressure=%.6g\n", $out;
  ```

  ```text
  pressure=1.38268e+08
  ```

- **Method:** IAPWS R14-08(2011) melting-pressure equations.

### `melting_pressure_f32`

- **In plain words:** Finds the pressure at which ordinary water ice melts at a given temperature.

- **Call:** `Math::RiceMath::Helmholtz::melting_pressure_f32( $ice, $t )` returns a number. This function rounds inputs and calculates in 32-bit floats. Use the unsuffixed function for more precision.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `ice` | integer | none | Ice form: 0 for Ih, 1 for III, 2 for V, 3 for VI, 4 for VII. | an integer from 0 to 4 |
  | `t` | numeric scalar | K | Temperature. | finite, inside the range that `melting_range` gives for the ice form |

- **Result:** A plain number: the melting pressure in Pa.

- **Errors:** an input is invalid (`Math::RiceMath::Helmholtz::Error::InvalidInput`); a value is not finite or the result is not usable (`Math::RiceMath::Helmholtz::Error::NoValue`).
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $out = Math::RiceMath::Helmholtz::melting_pressure_f32( 0, 260.0 );
  printf "pressure=%.6g\n", $out;
  ```

  ```text
  pressure=1.38268e+08
  ```

- **Method:** IAPWS R14-08(2011) melting-pressure equations.

### `melting_range`

- **In plain words:** Gives the lowest and highest temperature for which the melting curve of an ice form is valid.

- **Call:** `Math::RiceMath::Helmholtz::melting_range( $ice )` returns a hashref. The twin `melting_range_f32` takes the same arguments and calculates in 32-bit floats. Import the name with `use Math::RiceMath::Helmholtz qw(melting_range);`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `ice` | integer | none | Ice form: 0 for Ih, 1 for III, 2 for V, 3 for VI, 4 for VII. | an integer from 0 to 4 |

- **Result:** A hashref with the keys `lo` and `hi`: the lowest and highest temperature in K.

- **Errors:** an input is invalid (`Math::RiceMath::Helmholtz::Error::InvalidInput`).
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $out = Math::RiceMath::Helmholtz::melting_range(0);
  printf "lo=%.6g hi=%.6g\n", $out->{lo}, $out->{hi};
  ```

  ```text
  lo=251.165 hi=273.16
  ```

- **Method:** Temperature limits from IAPWS R14-08(2011), Section 3.

### `melting_range_f32`

- **In plain words:** Gives the lowest and highest temperature for which the melting curve of an ice form is valid.

- **Call:** `Math::RiceMath::Helmholtz::melting_range_f32( $ice )` returns a hashref. This function rounds inputs and calculates in 32-bit floats. Use the unsuffixed function for more precision.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `ice` | integer | none | Ice form: 0 for Ih, 1 for III, 2 for V, 3 for VI, 4 for VII. | an integer from 0 to 4 |

- **Result:** A hashref with the keys `lo` and `hi`: the lowest and highest temperature in K.

- **Errors:** an input is invalid (`Math::RiceMath::Helmholtz::Error::InvalidInput`).
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $out = Math::RiceMath::Helmholtz::melting_range_f32(0);
  printf "lo=%.6g hi=%.6g\n", $out->{lo}, $out->{hi};
  ```

  ```text
  lo=251.165 hi=273.16
  ```

- **Method:** Temperature limits from IAPWS R14-08(2011), Section 3.

### `sublimation_pressure`

- **In plain words:** Finds the pressure at which ordinary water ice Ih turns directly to vapor at a given temperature.

- **Call:** `Math::RiceMath::Helmholtz::sublimation_pressure( $t )` returns a number. The twin `sublimation_pressure_f32` takes the same arguments and calculates in 32-bit floats. Import the name with `use Math::RiceMath::Helmholtz qw(sublimation_pressure);`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `t` | numeric scalar | K | Temperature. | finite, from 50 K to 273.16 K |

- **Result:** A plain number: the sublimation pressure in Pa.

- **Errors:** an input is invalid (`Math::RiceMath::Helmholtz::Error::InvalidInput`); a value is not finite or the result is not usable (`Math::RiceMath::Helmholtz::Error::NoValue`).
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $out = Math::RiceMath::Helmholtz::sublimation_pressure(250.0);
  printf "pressure=%.6g\n", $out;
  ```

  ```text
  pressure=76.0127
  ```

- **Method:** IAPWS R14-08(2011) Eq. 6.

### `sublimation_pressure_f32`

- **In plain words:** Finds the pressure at which ordinary water ice Ih turns directly to vapor at a given temperature.

- **Call:** `Math::RiceMath::Helmholtz::sublimation_pressure_f32( $t )` returns a number. This function rounds inputs and calculates in 32-bit floats. Use the unsuffixed function for more precision.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `t` | numeric scalar | K | Temperature. | finite, from 50 K to 273.16 K |

- **Result:** A plain number: the sublimation pressure in Pa.

- **Errors:** an input is invalid (`Math::RiceMath::Helmholtz::Error::InvalidInput`); a value is not finite or the result is not usable (`Math::RiceMath::Helmholtz::Error::NoValue`).
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $out = Math::RiceMath::Helmholtz::sublimation_pressure_f32(250.0);
  printf "pressure=%.6g\n", $out;
  ```

  ```text
  pressure=76.0125
  ```

- **Method:** IAPWS R14-08(2011) Eq. 6.

### `critical_point`

- **In plain words:** Finds the critical point, where liquid and vapor become the same. Use it to find or check the critical values of your model.

- **Call:** `Math::RiceMath::Helmholtz::critical_point( $fluid, $t0, $rho0 )` returns a hashref. The twin `critical_point_f32` takes the same arguments and calculates in 32-bit floats. Import the name with `use Math::RiceMath::Helmholtz qw(critical_point);`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `fluid` | hashref | none | Hashref with the fields `t_red`, `rho_red`, `r`, `molar_mass`, `t_crit`, `p_crit`, `rho_crit`, `rho_max`, `ideal` and `residual`. | a model under the shared fluid rules |
  | `t0` | numeric scalar | K | Start temperature. | finite, > 0 K |
  | `rho0` | numeric scalar | mol/m³ | Start density. | finite, > 0 and at most `fluid.rho_max` |

- **Result:** A hashref with the keys `t`, `rho`, `p`, `iterations`: the critical temperature in K, the density in mol/m³, the pressure in Pa and the step count.

- **Errors:** an input is invalid (`Math::RiceMath::Helmholtz::Error::InvalidInput`); a value is not finite or the result is not usable (`Math::RiceMath::Helmholtz::Error::NoValue`); the solver does not converge (`Math::RiceMath::Helmholtz::Error::NoConvergence`).
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - `Math::RiceMath::Helmholtz::Error::NoConvergence`: Give a start that is closer to the answer, or check that the state is inside the model range.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $out = Math::RiceMath::Helmholtz::critical_point( $fluid, 408.0, 5200.0 );
  printf "t=%.6g rho=%.6g p=%.6g iterations=%d\n", $out->{t}, $out->{rho}, $out->{p}, $out->{iterations};
  ```

  ```text
  t=404.453 rho=5178.6 p=5.03642e+06 iterations=6
  ```

- **Method:** Newton steps until the first and second density slopes of the pressure are zero.

### `critical_point_f32`

- **In plain words:** Finds the critical point, where liquid and vapor become the same. Use it to find or check the critical values of your model.

- **Call:** `Math::RiceMath::Helmholtz::critical_point_f32( $fluid, $t0, $rho0 )` returns a hashref. This function rounds inputs and calculates in 32-bit floats. Use the unsuffixed function for more precision.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `fluid` | hashref | none | Hashref with the fields `t_red`, `rho_red`, `r`, `molar_mass`, `t_crit`, `p_crit`, `rho_crit`, `rho_max`, `ideal` and `residual`. | a model under the shared fluid rules |
  | `t0` | numeric scalar | K | Start temperature. | finite, > 0 K |
  | `rho0` | numeric scalar | mol/m³ | Start density. | finite, > 0 and at most `fluid.rho_max` |

- **Result:** A hashref with the keys `t`, `rho`, `p`, `iterations`: the critical temperature in K, the density in mol/m³, the pressure in Pa and the step count.

- **Errors:** an input is invalid (`Math::RiceMath::Helmholtz::Error::InvalidInput`); a value is not finite or the result is not usable (`Math::RiceMath::Helmholtz::Error::NoValue`); the solver does not converge (`Math::RiceMath::Helmholtz::Error::NoConvergence`).
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - `Math::RiceMath::Helmholtz::Error::NoConvergence`: Give a start that is closer to the answer, or check that the state is inside the model range.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $out = Math::RiceMath::Helmholtz::critical_point_f32( $fluid, 408.0, 5200.0 );
  printf "t=%.6g rho=%.6g p=%.6g iterations=%d\n", $out->{t}, $out->{rho}, $out->{p}, $out->{iterations};
  ```

  ```text
  t=404.453 rho=5178.68 p=5.03642e+06 iterations=5
  ```

- **Method:** Newton steps until the first and second density slopes of the pressure are zero.

### `saturation_t_from_ancillary`

- **In plain words:** Finds the liquid and vapor that coexist at a temperature, with starts from your fitted curves. Use it when you have density fits.

- **Call:** `Math::RiceMath::Helmholtz::saturation_t_from_ancillary( $fluid, $liquid, $vapor, $t )` returns a hashref. The twin `saturation_t_from_ancillary_f32` takes the same arguments and calculates in 32-bit floats. Import the name with `use Math::RiceMath::Helmholtz qw(saturation_t_from_ancillary);`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `fluid` | hashref | none | Hashref with the fields `t_red`, `rho_red`, `r`, `molar_mass`, `t_crit`, `p_crit`, `rho_crit`, `rho_max`, `ideal` and `residual`. | a model under the shared fluid rules |
  | `liquid` | arrayref | none | Fit terms for the liquid density. | array of hashes with `n` and `t` |
  | `vapor` | arrayref | none | Fit terms for the vapor density. | array of hashes with `n` and `t` |
  | `t` | numeric scalar | K | Temperature. | finite, > 0 and below `fluid.t_crit`, in K |

- **Result:** A hashref with the keys `p`, `rho_l`, `rho_v`, `iterations`: the pressure in Pa, both densities in mol/m³ and the step count.

- **Errors:** an input is invalid (`Math::RiceMath::Helmholtz::Error::InvalidInput`); a value is not finite or the result is not usable (`Math::RiceMath::Helmholtz::Error::NoValue`); the solver does not converge (`Math::RiceMath::Helmholtz::Error::NoConvergence`).
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - `Math::RiceMath::Helmholtz::Error::NoConvergence`: Give a start that is closer to the answer, or check that the state is inside the model range.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $liquid = [ { n => 1.8, t => 0.35 }, { n => 0.8, t => 0.8 }, { n => -0.3, t => 2.0 } ];
  my $vapor  = [ { n => -2.5, t => 0.38 }, { n => -6.0, t => 1.2 }, { n => -15.0, t => 3.0 } ];
  my $out = Math::RiceMath::Helmholtz::saturation_t_from_ancillary( $fluid, $liquid, $vapor, 242.67 );
  printf "p=%.6g rho_l=%.6g rho_v=%.6g iterations=%d\n", $out->{p}, $out->{rho_l}, $out->{rho_v}, $out->{iterations};
  ```

  ```text
  p=150239 rho_l=9708.26 rho_v=78.474 iterations=10
  ```

- **Method:** Evaluates both density fits, then runs `saturation_t`.

### `saturation_t_from_ancillary_f32`

- **In plain words:** Finds the liquid and vapor that coexist at a temperature, with starts from your fitted curves. Use it when you have density fits.

- **Call:** `Math::RiceMath::Helmholtz::saturation_t_from_ancillary_f32( $fluid, $liquid, $vapor, $t )` returns a hashref. This function rounds inputs and calculates in 32-bit floats. Use the unsuffixed function for more precision.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `fluid` | hashref | none | Hashref with the fields `t_red`, `rho_red`, `r`, `molar_mass`, `t_crit`, `p_crit`, `rho_crit`, `rho_max`, `ideal` and `residual`. | a model under the shared fluid rules |
  | `liquid` | arrayref | none | Fit terms for the liquid density. | array of hashes with `n` and `t` |
  | `vapor` | arrayref | none | Fit terms for the vapor density. | array of hashes with `n` and `t` |
  | `t` | numeric scalar | K | Temperature. | finite, > 0 and below `fluid.t_crit`, in K |

- **Result:** A hashref with the keys `p`, `rho_l`, `rho_v`, `iterations`: the pressure in Pa, both densities in mol/m³ and the step count.

- **Errors:** an input is invalid (`Math::RiceMath::Helmholtz::Error::InvalidInput`); a value is not finite or the result is not usable (`Math::RiceMath::Helmholtz::Error::NoValue`); the solver does not converge (`Math::RiceMath::Helmholtz::Error::NoConvergence`).
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - `Math::RiceMath::Helmholtz::Error::NoConvergence`: Give a start that is closer to the answer, or check that the state is inside the model range.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $liquid = [ { n => 1.8, t => 0.35 }, { n => 0.8, t => 0.8 }, { n => -0.3, t => 2.0 } ];
  my $vapor  = [ { n => -2.5, t => 0.38 }, { n => -6.0, t => 1.2 }, { n => -15.0, t => 3.0 } ];
  my $out = Math::RiceMath::Helmholtz::saturation_t_from_ancillary_f32( $fluid, $liquid, $vapor, 242.67 );
  printf "p=%.6g rho_l=%.6g rho_v=%.6g iterations=%d\n", $out->{p}, $out->{rho_l}, $out->{rho_v}, $out->{iterations};
  ```

  ```text
  p=150239 rho_l=9708.25 rho_v=78.4739 iterations=9
  ```

- **Method:** Evaluates both density fits, then runs `saturation_t`.

### `saturation_t_from_spinodal`

- **In plain words:** Finds the liquid and vapor that coexist at a temperature without any start from you. Use it when you have no fitted curves.

- **Call:** `Math::RiceMath::Helmholtz::saturation_t_from_spinodal( $fluid, $t )` returns a hashref. The twin `saturation_t_from_spinodal_f32` takes the same arguments and calculates in 32-bit floats. Import the name with `use Math::RiceMath::Helmholtz qw(saturation_t_from_spinodal);`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `fluid` | hashref | none | Hashref with the fields `t_red`, `rho_red`, `r`, `molar_mass`, `t_crit`, `p_crit`, `rho_crit`, `rho_max`, `ideal` and `residual`. | a model under the shared fluid rules |
  | `t` | numeric scalar | K | Temperature. | finite, > 0 and below `fluid.t_crit`, in K |

- **Result:** A hashref with the keys `p`, `rho_l`, `rho_v`, `iterations`: the pressure in Pa, both densities in mol/m³ and the step count.

- **Errors:** an input is invalid (`Math::RiceMath::Helmholtz::Error::InvalidInput`); a value is not finite or the result is not usable (`Math::RiceMath::Helmholtz::Error::NoValue`); the solver does not converge (`Math::RiceMath::Helmholtz::Error::NoConvergence`).
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - `Math::RiceMath::Helmholtz::Error::NoConvergence`: Give a start that is closer to the answer, or check that the state is inside the model range.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $out = Math::RiceMath::Helmholtz::saturation_t_from_spinodal( $fluid, 242.67 );
  printf "p=%.6g rho_l=%.6g rho_v=%.6g iterations=%d\n", $out->{p}, $out->{rho_l}, $out->{rho_v}, $out->{iterations};
  ```

  ```text
  p=150239 rho_l=9708.26 rho_v=78.474 iterations=2
  ```

- **Method:** Bisects the pressure between the stability limits until both phases have equal Gibbs energy, then runs `saturation_t`.

### `saturation_t_from_spinodal_f32`

- **In plain words:** Finds the liquid and vapor that coexist at a temperature without any start from you. Use it when you have no fitted curves.

- **Call:** `Math::RiceMath::Helmholtz::saturation_t_from_spinodal_f32( $fluid, $t )` returns a hashref. This function rounds inputs and calculates in 32-bit floats. Use the unsuffixed function for more precision.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `fluid` | hashref | none | Hashref with the fields `t_red`, `rho_red`, `r`, `molar_mass`, `t_crit`, `p_crit`, `rho_crit`, `rho_max`, `ideal` and `residual`. | a model under the shared fluid rules |
  | `t` | numeric scalar | K | Temperature. | finite, > 0 and below `fluid.t_crit`, in K |

- **Result:** A hashref with the keys `p`, `rho_l`, `rho_v`, `iterations`: the pressure in Pa, both densities in mol/m³ and the step count.

- **Errors:** an input is invalid (`Math::RiceMath::Helmholtz::Error::InvalidInput`); a value is not finite or the result is not usable (`Math::RiceMath::Helmholtz::Error::NoValue`); the solver does not converge (`Math::RiceMath::Helmholtz::Error::NoConvergence`).
  - `Math::RiceMath::Helmholtz::Error::InvalidInput`: Change the input that `$error->field` names so that it meets the limits above.
  - `Math::RiceMath::Helmholtz::Error::NoValue`: Use inputs where the model gives a finite result, for example a different temperature or density.
  - `Math::RiceMath::Helmholtz::Error::NoConvergence`: Give a start that is closer to the answer, or check that the state is inside the model range.
  - Library loading and C-layer errors can also occur. See [shared errors](#errors) for their causes and remedies.
  - Catch the error with `eval` and `->isa`, as shown in [Errors](#errors).

- **Example:**

  ```perl
  my $out = Math::RiceMath::Helmholtz::saturation_t_from_spinodal_f32( $fluid, 242.67 );
  printf "p=%.6g rho_l=%.6g rho_v=%.6g iterations=%d\n", $out->{p}, $out->{rho_l}, $out->{rho_v}, $out->{iterations};
  ```

  ```text
  p=150239 rho_l=9708.26 rho_v=78.4739 iterations=2
  ```

- **Method:** Bisects the pressure between the stability limits until both phases have equal Gibbs energy, then runs `saturation_t`.

### `reducing_gerg`

- **In plain words:** Finds the scaling temperature and density of a mixture with the GERG-2008 rules. Use it before you work out the energy of a mixture.

- **Call:** `Math::RiceMath::Helmholtz::reducing_gerg` takes `x, pure, pairs` and returns a hashref in double precision.

- **Inputs:** Record layouts and pair order are described in the [mixture input guide](../perl/README.md#mixtures).

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | arrayref | none | Mole fractions. | nonnegative, sum to one |
  | model records | arrayref or hashref | K, mol/m³ for critical and reducing values | Components or binary pairs as named in the call. | one component per fraction; n(n-1)/2 pairs |

- **Result:** `t_r` (K), `rho_r` (mol/m³), `dt_dx` (K), `drho_dx` (mol/m³).

- **Errors:** Invalid coefficients, fractions or array sizes throw `Math::RiceMath::Helmholtz::Error::InvalidInput`. Nonfinite results throw `Math::RiceMath::Helmholtz::Error::NoValue`. See [shared errors](#errors).

- **Example:**

  ```perl
  my $out = Math::RiceMath::Helmholtz::reducing_gerg([1], [{t_c=>200, rho_c=>8000}], []);
  printf "t_r=%.6g rho_r=%.6g\n", $out->{t_r}, $out->{rho_r};
  ```

  ```text
  t_r=200 rho_r=8000
  ```

- **Method:** Marshals call-owned native records and invokes `rm_helmholtz_reducing_gerg`; no equation is evaluated in Perl.

### `reducing_lj`

- **In plain words:** Finds the scaling temperature and density of a mixture with the Lemmon-Jacobsen rules. Use it when your pair parameters are of this kind.

- **Call:** `Math::RiceMath::Helmholtz::reducing_lj` takes `x, pure, pairs` and returns a hashref in double precision.

- **Inputs:** Record layouts and pair order are described in the [mixture input guide](../perl/README.md#mixtures).

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | arrayref | none | Mole fractions. | nonnegative, sum to one |
  | model records | arrayref or hashref | K, mol/m³ for critical and reducing values | Components or binary pairs as named in the call. | one component per fraction; n(n-1)/2 pairs |

- **Result:** `t_r` (K), `rho_r` (mol/m³), `dt_dx` (K), `drho_dx` (mol/m³).

- **Errors:** Invalid coefficients, fractions or array sizes throw `Math::RiceMath::Helmholtz::Error::InvalidInput`. Nonfinite results throw `Math::RiceMath::Helmholtz::Error::NoValue`. See [shared errors](#errors).

- **Example:**

  ```perl
  my $out = Math::RiceMath::Helmholtz::reducing_lj([1], [{t_c=>200, rho_c=>8000}], []);
  printf "t_r=%.6g rho_r=%.6g\n", $out->{t_r}, $out->{rho_r};
  ```

  ```text
  t_r=200 rho_r=8000
  ```

- **Method:** Marshals call-owned native records and invokes `rm_helmholtz_reducing_lj`; no equation is evaluated in Perl.

### `mixture_alpha`

- **In plain words:** Finds the reduced energy of a mixture and its rates of change, without a departure term. Use it when you have an equation for each component.

- **Call:** `Math::RiceMath::Helmholtz::mixture_alpha` takes `x, components, reducing, delta, tau` and returns a hashref in double precision.

- **Inputs:** Record layouts and pair order are described in the [mixture input guide](../perl/README.md#mixtures).

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | arrayref | none | Mole fractions. | nonnegative, sum to one |
  | model records | arrayref or hashref | K, mol/m³ for critical and reducing values | Components or binary pairs as named in the call. | one component per fraction; n(n-1)/2 pairs |

- **Result:** `ideal, residual` derivative hashes and `ideal_dx, residual_dx` arrays, all dimensionless.

- **Errors:** Invalid coefficients, fractions or array sizes throw `Math::RiceMath::Helmholtz::Error::InvalidInput`. Nonfinite results throw `Math::RiceMath::Helmholtz::Error::NoValue`. See [shared errors](#errors).

- **Example:**

  ```perl
  my $component = {critical=>{t_c=>200,rho_c=>8000},
      ideal=>{a1=>0,a2=>0,c=>1,power=>[],planck=>[]},
      residual=>{power=>[],gauss=>[],nonanalytic=>[]}};
  my $out = Math::RiceMath::Helmholtz::mixture_alpha([1], [$component],
      {t_r=>200,rho_r=>8000}, 0.5, 1.25);
  printf "residual=%.6g\n", $out->{residual}{a};
  ```

  ```text
  residual=0
  ```

- **Method:** Marshals call-owned native records and invokes `rm_helmholtz_mixture_alpha`; no equation is evaluated in Perl.

### `departure`

- **In plain words:** Finds the extra energy that comes from the way pairs of components interact in a mixture. Use it when your mixture model has departure terms.

- **Call:** `Math::RiceMath::Helmholtz::departure` takes `x, pairs, delta, tau` and returns a hashref in double precision.

- **Inputs:** Record layouts and pair order are described in the [mixture input guide](../perl/README.md#mixtures).

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | arrayref | none | Mole fractions. | nonnegative, sum to one |
  | model records | arrayref or hashref | K, mol/m³ for critical and reducing values | Components or binary pairs as named in the call. | one component per fraction; n(n-1)/2 pairs |

- **Result:** `a, a_d, a_t, a_dd, a_dt, a_tt` and arrayref `dx`, all dimensionless.

- **Errors:** Invalid coefficients, fractions or array sizes throw `Math::RiceMath::Helmholtz::Error::InvalidInput`. Nonfinite results throw `Math::RiceMath::Helmholtz::Error::NoValue`. See [shared errors](#errors).

- **Example:**

  ```perl
  my $out = Math::RiceMath::Helmholtz::departure([1], [], 0.5, 1.25);
  printf "a=%.6g\n", $out->{a};
  ```

  ```text
  a=0
  ```

- **Method:** Marshals call-owned native records and invokes `rm_helmholtz_departure`; no equation is evaluated in Perl.

### `mixture_alpha_departure`

- **In plain words:** Finds the reduced energy of a mixture and its rates of change, with a departure term. Use it when your mixture model has departure terms.

- **Call:** `Math::RiceMath::Helmholtz::mixture_alpha_departure` takes `x, components, reducing, delta, tau` and `pairs` and returns a hashref in double precision.

- **Inputs:** Record layouts and pair order are described in the [mixture input guide](../perl/README.md#mixtures).

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | arrayref | none | Mole fractions. | nonnegative, sum to one |
  | model records | arrayref or hashref | K, mol/m³ for critical and reducing values | Components or binary pairs as named in the call. | one component per fraction; n(n-1)/2 pairs |

- **Result:** `ideal, residual` derivative hashes and `ideal_dx, residual_dx` arrays, all dimensionless.

- **Errors:** Invalid coefficients, fractions or array sizes throw `Math::RiceMath::Helmholtz::Error::InvalidInput`. Nonfinite results throw `Math::RiceMath::Helmholtz::Error::NoValue`. See [shared errors](#errors).

- **Example:**

  ```perl
  my $component = {critical=>{t_c=>200,rho_c=>8000},
      ideal=>{a1=>0,a2=>0,c=>1,power=>[],planck=>[]},
      residual=>{power=>[],gauss=>[],nonanalytic=>[]}};
  my $out = Math::RiceMath::Helmholtz::mixture_alpha_departure([1], [$component],
      {t_r=>200,rho_r=>8000}, 0.5, 1.25, []);
  printf "residual=%.6g\n", $out->{residual}{a};
  ```

  ```text
  residual=0
  ```

- **Method:** Marshals call-owned native records and invokes `rm_helmholtz_mixture_alpha_departure`; no equation is evaluated in Perl.

## Errors

A failing call throws an object under `Math::RiceMath::Helmholtz::Error`:

| Class | Meaning | What to do |
| --- | --- | --- |
| `Math::RiceMath::Helmholtz::Error::InvalidInput` | An argument breaks a limit. | Change the input named by `field` to meet its stated limits. |
| `Math::RiceMath::Helmholtz::Error::NoValue` | The model has no finite result for this input. | Check the model range and use a different temperature or density. |
| `Math::RiceMath::Helmholtz::Error::NoConvergence` | A solver did not find a result. | Check the model range. For a call with start values, give closer estimates. |
| `Math::RiceMath::Helmholtz::Error::NullPointer` | A required value is missing (a fault of the C layer). | Check that the module and native library versions match. Report the fault if it continues. |
| `Math::RiceMath::Helmholtz::Error::Panic` | The library stopped on an internal fault. | Report the inputs and the library version. |
| `Math::RiceMath::Helmholtz::Error::UnknownError` | The library gave an error kind that this module does not know. | Use matching module and native library versions. |
| `Math::RiceMath::Helmholtz::Error::LibraryNotFound` | The shared library is missing. The message names `RICEMATH_HELMHOLTZ_LIB` and the fallback path. | Install the shared library. Set `RICEMATH_HELMHOLTZ_LIB` to its absolute path. |

Each C error has the accessors `status`, `kind`, `kind_name`, `field`, `reason` and `position`. `position` is the zero-based place of the wrong argument, or undefined. Some errors also have `expected`, `found`, `index`, `expected_value` and `found_value`. These are undefined unless the library sets them. An error object turns into a message when you print it. Each call owns its error details. There is no global last-error state.

A wrong argument count throws a text error, rather than an error object.
Use the exact argument list under **Call**.
Pass all required hash fields and arrayrefs. A wrong Perl value type can also cause a text error.
An incompatible library can cause a loader error. Use matching module and library versions.

Loading the module does not load the library. The library loads on the first numerical call.

Catch an error with `eval` and test it with `->isa`. Throw again any error that you do not expect.

```perl
use strict;
use warnings;
use Math::RiceMath::Helmholtz ();

my $terms = [ { n => 0.5, d => 1, t => 1.0, l => 0, gamma => 0.0 } ];
my $ok = eval { Math::RiceMath::Helmholtz::power_terms( $terms, -1.0, 1.2 ); 1; };
if ( !$ok ) {
    my $error = $@;
    die $error if !ref $error;
    if ( $error->isa('Math::RiceMath::Helmholtz::Error::InvalidInput') ) {
        print "position: ", $error->position, "\n";
        print "field: ", $error->field, "\n";
    }
    else {
        die $error;
    }
}
```

```text
position: 2
field: delta
```

## Number types

- A function without a suffix calculates in 64-bit floats (`f64`).
- A function with the suffix `_f32` rounds its inputs to 32-bit floats and calculates in 32-bit floats. It gives fewer digits.
- You pass Perl numbers. A result is a Perl number or a hashref of numbers.
- Inputs to a `_f32` call must remain finite after conversion to 32 bits. Positive inputs must remain above zero. Very small values can round to zero.
- A 32-bit result is promoted to Perl's own number type.
- Counts, such as `iterations` and `phase`, are Perl integers.
- For `density_pt`, the argument `phase` is 0 for liquid (the largest stable root), 1 for vapor (the smallest) or 2 for stable (least Gibbs energy, vapor on a tie).

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/validation-report.json) lists what was compared.
It covers 53 functions. For each function and number type, it gives the number of rows, the expected errors and the largest error.
Each row compares the library with a 60-digit calculation (the mpmath library) or with numpy and scipy in 64-bit floats.
Each largest error is a multiple of the rounding step of the number type, scaled by the size of the value, and stays inside its bound.
It came from `nonanalytic_terms` in 64-bit floats. The largest 32-bit error was 31.44, from `state`.
All rows use made-up model coefficients. They show no accuracy for a real substance.
The model must cover your conditions. The module does not check that a model is valid for a given state.

### Numbers with an uncertainty

To give a measured number a standard deviation, read the guide [Numbers with an uncertainty](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/guide/numbers-with-an-uncertainty.md). It shows the plain call and the uncertain call side by side. The plain call does not change.

## Release notes

### 0.1.2 — Perl 2026-12-14

- New page. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.

### 0.1.1 — Perl 2026-12-14

- The module finds the native library on Linux, macOS and Windows.
- Each result has the same bits as the result of the Rust core.

### 0.1.0 — Rust only, 2026-12-08

- The Rust crate gave these calculations first. The Perl module has them since 0.1.1.
- Supply your own fluid model. The module includes no data for real substances.

Read the [full change log](https://github.com/ricemath/ricemath-helmholtz/blob/main/CHANGELOG.md).

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-helmholtz/issues).

## Technical notes

The module uses FFI::Platypus to call the [C library](c-api.md), which calls the Rust core. There is no second implementation of the maths. FFI::Platypus 2.00 or later is the only runtime dependency outside Perl itself.

To build the library from source, run these commands from the repository root:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-helmholtz-capi
perl -Iperl/lib perl/examples/example.pl
```

The module loads `target/release/libricemath_helmholtz_capi.so` (`.dylib` on macOS) from the checkout on the first numerical call. To use another build, set `RICEMATH_HELMHOLTZ_LIB` to its absolute shared-library path. To install the module locally, run `perl Makefile.PL`, `make` and `make install` from `perl/`.

The examples use both 64-bit and 32-bit calculations.
The documentation check runs each example and compares its printed output with this page.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-helmholtz/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-helmholtz/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
