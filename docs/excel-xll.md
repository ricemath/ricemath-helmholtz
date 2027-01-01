# Excel XLL

## Install

This native add-in supports **64-bit Excel for Windows only**. It is not signed and
not published. It ships no real-fluid coefficients: every model is caller data.

### Build

Build the XLL from the checkout root. It needs mingw-w64 (`x86_64-w64-mingw32-gcc`), the Rust
`x86_64-pc-windows-gnu` target and Wine for the test host. Build the C static library with
`cargo build --offline --locked -j 2 --release --target x86_64-pc-windows-gnu
-p ricemath-helmholtz-capi`, obtain native link libraries with `cargo rustc`
`--print native-static-libs`, and cross-link `excel-xll/src/xll.c` with
`-static-libgcc -shared`. The output is `target/xll/ricemath_helmholtz.xll`;
the console host is `target/xll/harness.exe`. No signing step or certificate
placeholder is part of the build.

### Install and unblock

Do these steps by hand on your computer, in Windows Excel.
The add-in is never code-signed.

1. Copy the built XLL to a trusted folder that you control.
2. For a downloaded file, right-click the XLL, select **Properties**, tick
   **Unblock**, then choose **Apply** and **OK** before adding it to Excel.
3. In Excel choose **File > Options > Add-ins**. Select **Excel Add-ins** in the
   Manage list, choose **Go**, then **Browse**, and select the XLL. Enable its checkbox.
4. Windows SmartScreen or Excel may warn about an unsigned add-in. Follow your
   organization's policy for loading it; the build supplies no signing certificate.

## Which route

The [Office.js add-in](https://github.com/ricemath/ricemath-helmholtz/blob/main/docs/excel.md) is the main Excel page: it describes every function in plain words, with inputs, results, errors and examples. It is the route for web, Mac and Windows where that
add-in is available. The XLL runs in Windows desktop Excel, needs no web server,
and is intended to be faster on large sheets by calling the native library directly;
no performance benchmark is claimed. Both routes use the same `HELMHOLTZ.<ID>`
names, so load only one at a time.

## Functions

All 40 registered plain UDFs call the double-precision C API. The last column uses the
full C name; Excel supplies ranges rather than C pointers and lengths, and the
XLL handles the C output and error-detail arguments internally.
Temperatures (`t`, `t0`, `t_min`, `t_lo`, `t_hi`, `t_crit`) are K, pressures (`p`,
`p_crit`) Pa, densities (`rho`, starts, `rho_crit`) mol/m^3, `h` J/mol, `s` J/(mol K).
Reduced `delta`, `tau` and quality are dimensionless. All scalar inputs must be
finite. Full domains are in [the specifications](../spec/).

Term ranges have one term per row, at most 64 rows per list. The column orders are:

- Ancillary and surface fits: `n, t`; surface `n` is N/m, other fit coefficients are dimensionless.
- Ideal power: `n, t`; Planck-Einstein and sinh/cosh: `v, theta`.
- Power: `n, d, t, l, gamma`.
- Gaussian: `n, d, t, eta, beta, gamma, epsilon`.
- Non-analytic: `n, a, b, beta, A, B, C, D`.
- Double exponential: `n, d, t, ld, gd, lt, gt`.

Unlike the Office.js fluid range, XLL models are **single-column vectors** of at
most 2048 numeric cells. An ideal vector starts with `a1, a2, c, power_count,
planck_count`, then the flattened ideal-power rows, then Planck-Einstein rows.
A residual vector starts with `power_count, gauss_count, nonanalytic_count`, then
the flattened rows of those three kinds. A fluid vector starts with `t_red,
rho_red, r, molar_mass, t_crit, p_crit, rho_crit, rho_max`, followed by the ideal
vector and residual vector. Counts are integers from 0 to 64; no padding cells
are allowed. `r` is J/(mol K), `molar_mass` kg/mol, and other constants use the
units above. See [the C API](c-api.md) for coefficient rules.

| Excel name | Arguments and units | C function |
|---|---|---|
| `HELMHOLTZ.VERSION` | no inputs; returns library version text | `rm_helmholtz_version` |
| `HELMHOLTZ.ANCILLARY_PRESSURE` | `terms, t_crit, p_crit, t`; K, Pa; 0 < t <= t_crit | `rm_helmholtz_ancillary_pressure` |
| `HELMHOLTZ.ANCILLARY_LIQUID_DENSITY` | `terms, t_crit, rho_crit, t`; K, mol/m^3; 0 < t <= t_crit | `rm_helmholtz_ancillary_liquid_density` |
| `HELMHOLTZ.ANCILLARY_VAPOR_DENSITY` | `terms, t_crit, rho_crit, t`; K, mol/m^3; 0 < t <= t_crit | `rm_helmholtz_ancillary_vapor_density` |
| `HELMHOLTZ.SURFACE_TENSION` | `terms, t_crit, t`; `n` in N/m; K; 0 < t <= t_crit | `rm_helmholtz_surface_tension` |
| `HELMHOLTZ.SURFACE_TENSION_DT` | `terms, t_crit, t`; N/(m K) result | `rm_helmholtz_surface_tension_dt` |
| `HELMHOLTZ.ANCILLARY_PRESSURE_DT` | `terms, t_crit, p_crit, t`; Pa/K result | `rm_helmholtz_ancillary_pressure_dt` |
| `HELMHOLTZ.ANCILLARY_LIQUID_DENSITY_DT` | `terms, t_crit, rho_crit, t`; mol/(m^3 K) result | `rm_helmholtz_ancillary_liquid_density_dt` |
| `HELMHOLTZ.ANCILLARY_VAPOR_DENSITY_DT` | `terms, t_crit, rho_crit, t`; mol/(m^3 K) result | `rm_helmholtz_ancillary_vapor_density_dt` |
| `HELMHOLTZ.ALPHA0` | `ideal, delta, tau`; delta > 0; row a, a_d, a_t, a_dd, a_dt, a_tt | `rm_helmholtz_alpha0` |
| `HELMHOLTZ.SINH_COSH_TERMS` | `sinh, cosh, tau`; rows v, theta; theta > 0 | `rm_helmholtz_sinh_cosh_terms` |
| `HELMHOLTZ.POWER_TERMS` | `terms, delta, tau`; rows n, d, t, l, gamma; delta >= 0 | `rm_helmholtz_power_terms` |
| `HELMHOLTZ.GAUSS_TERMS` | `terms, delta, tau`; rows n, d, t, eta, beta, gamma, epsilon | `rm_helmholtz_gauss_terms` |
| `HELMHOLTZ.NONANALYTIC_TERMS` | `terms, delta, tau`; rows n, a, b, beta, A, B, C, D | `rm_helmholtz_nonanalytic_terms` |
| `HELMHOLTZ.ALPHAR` | `res, delta, tau`; the three term counts, then the rows | `rm_helmholtz_alphar` |
| `HELMHOLTZ.DOUBLE_EXP_TERMS` | `terms, delta, tau`; rows n, d, t, ld, gd, lt, gt | `rm_helmholtz_double_exp_terms` |
| `HELMHOLTZ.DENSITY_PT` | `fluid, p, t, phase`; p, t > 0; phase 0 liquid, 1 vapor, 2 stable | `rm_helmholtz_density_pt` |
| `HELMHOLTZ.SPINODAL_DENSITIES` | `fluid, t`; t > 0 | `rm_helmholtz_spinodal_densities` |
| `HELMHOLTZ.SATURATION_P` | `fluid, p, t0, rho_l0, vapor_start`; 0 < p < p_crit | `rm_helmholtz_saturation_p` |
| `HELMHOLTZ.ANCILLARY_TEMPERATURE` | `terms, t_crit, p_crit, t_min, p`; 0 < t_min < t_crit, 0 < p < p_crit | `rm_helmholtz_ancillary_temperature` |
| `HELMHOLTZ.SATURATION_P_FROM_ANCILLARY` | `fluid, pressure, liquid, vapor, t_min, p`; 0 < p < p_crit | `rm_helmholtz_saturation_p_from_ancillary` |
| `HELMHOLTZ.CRITICAL_POINT` | `fluid, t0, rho0`; t0 > 0, 0 < rho0 <= rho_max | `rm_helmholtz_critical_point` |
| `HELMHOLTZ.SATURATION_T_FROM_ANCILLARY` | `fluid, liquid, vapor, t`; 0 < t < t_crit | `rm_helmholtz_saturation_t_from_ancillary` |
| `HELMHOLTZ.SATURATION_T_FROM_SPINODAL` | `fluid, t`; 0 < t < t_crit | `rm_helmholtz_saturation_t_from_spinodal` |
| `HELMHOLTZ.STATE_DERIVED` | `fluid, t, rho`; t, rho > 0 | `rm_helmholtz_state_derived` |
| `HELMHOLTZ.STATE` | `fluid, t, rho`; t, rho > 0; row p, z, u, h, s, a, g, cv, cp, w, dp_drho, dp_dt, ln_phi | `rm_helmholtz_state` |
| `HELMHOLTZ.VAPORIZATION` | `fluid, t, rho_l0, rho_v0`; 0 < t < t_crit, 0 < rho_v0 < rho_l0 | `rm_helmholtz_vaporization` |
| `HELMHOLTZ.SATURATION_SLOPES` | `fluid, t, liquid0, vapor0`; 0 < t < t_crit, 0 < vapor0 < liquid0 | `rm_helmholtz_saturation_slopes` |
| `HELMHOLTZ.SATURATION_T` | `fluid, t, rho_l0, vapor_start`; 0 < t < t_crit | `rm_helmholtz_saturation_t` |
| `HELMHOLTZ.FLASH_PT` | `fluid, p, t`; p, t > 0 | `rm_helmholtz_flash_pt` |
| `HELMHOLTZ.FLASH_PH` | `fluid, p, h, t_lo, t_hi`; J/mol; 0 < t_lo < t_hi brackets the target | `rm_helmholtz_flash_ph` |
| `HELMHOLTZ.FLASH_PS` | `fluid, p, s, t_lo, t_hi`; J/(mol K); 0 < t_lo < t_hi brackets the target | `rm_helmholtz_flash_ps` |
| `HELMHOLTZ.FLASH_TQ` | `fluid, t, quality, rho_l0, vapor_start`; quality in [0, 1]; 0 < t < t_crit | `rm_helmholtz_flash_tq` |
| `HELMHOLTZ.FLASH_PQ` | `fluid, p, quality, t0, rho_l0, vapor_start`; quality in [0, 1]; 0 < p < p_crit | `rm_helmholtz_flash_pq` |
| `HELMHOLTZ.FLASH_TRHO` | `fluid, t, rho, rho_l0, vapor_start`; t, rho > 0 | `rm_helmholtz_flash_trho` |
| `HELMHOLTZ.VIRIAL_B` | `fluid, t`; t > 0; m^3/mol | `rm_helmholtz_virial_b` |
| `HELMHOLTZ.VIRIAL_C` | `fluid, t`; t > 0; m^6/mol^2 | `rm_helmholtz_virial_c` |
| `HELMHOLTZ.BOYLE_TEMPERATURE` | `fluid, t_lo, t_hi`; 0 < t_lo < t_hi brackets the target | `rm_helmholtz_boyle_temperature` |
| `HELMHOLTZ.VIRIAL_B_DT` | `fluid, t`; t > 0; m^3/(mol K) | `rm_helmholtz_virial_b_dt` |
| `HELMHOLTZ.JOULE_THOMSON_ZERO_DENSITY` | `fluid, t`; t > 0; K/Pa | `rm_helmholtz_joule_thomson_zero_density` |
| `HELMHOLTZ.JOULE_THOMSON_INVERSION_ZERO_DENSITY` | `fluid, t_lo, t_hi`; 0 < t_lo < t_hi brackets the target | `rm_helmholtz_joule_thomson_inversion_zero_density` |
| `HELMHOLTZ.REDUCING_GERG` | `x, pure, pairs`; 1 to 8 components; t_r, rho_r, dt_dx, drho_dx | `rm_helmholtz_reducing_gerg` |
| `HELMHOLTZ.REDUCING_LJ` | `x, pure, pairs`; 1 to 8 components; t_r, rho_r, dt_dx, drho_dx | `rm_helmholtz_reducing_lj` |
| `HELMHOLTZ.MIXTURE_ALPHA` | `x, components, t_r, rho_r, delta, tau`; ideal, residual, dx | `rm_helmholtz_mixture_alpha` |
| `HELMHOLTZ.DEPARTURE` | `x, pairs, delta, tau`; a, a_d, a_t, a_dd, a_dt, a_tt, dx | `rm_helmholtz_departure` |
| `HELMHOLTZ.MIXTURE_ALPHA_DEPARTURE` | `x, components, t_r, rho_r, pairs, delta, tau`; ideal, residual, dx | `rm_helmholtz_mixture_alpha_departure` |

Density input `phase` numbers: 0 liquid, 1 vapor, 2 stable (least Gibbs energy,
vapor on a tie). Flash output `phase`: 0 liquid, 1 vapor, 2 supercritical.
`FLASH_TRHO` uses a separate selector: 0 single-phase state, 1 two-phase flash.
Quality is the molar vapor fraction from 0 to 1.

Multi-value results spill as one row, in C field order. Derivatives are
`a, a_d, a_t, a_dd, a_dt, a_tt`, dimensionless. State is
`p, z, u, h, s, a, g, cv, cp, w, dp_drho, dp_dt, ln_phi`:
energies are J/mol, entropy and heat capacities J/(mol K), speed m/s,
`dp_drho` Pa m^3/mol, `dp_dt` Pa/K; `z` and `ln_phi` are dimensionless.
`STATE_DERIVED` gives `kappa_t, alpha_p, mu_jt, kappa_s, gamma, kappa_isentropic`
in Pa^-1, K^-1, K/Pa, Pa^-1, dimensionless, dimensionless.
Saturation gives `p` (or `t` at fixed pressure), `rho_l, rho_v, iterations`.
Vaporization appends `dh, ds, dp_dt` (J/mol, J/(mol K), Pa/K); slopes append
`drho_l_dt, drho_v_dt, dh_l_dt, dh_v_dt, c_sat_l, c_sat_v` (density slopes in
mol/(m^3 K), other slopes in J/(mol K)). Flash PT gives `phase, rho`, then state;
PH/PS give `t, rho, quality` (quality is NaN for a single phase). Quality flashes
give `t, p, rho_l, rho_v, rho, u, h, s`. Flash TRHO gives selector then state,
or selector, quality then the quality-flash row. Spinodal returns `rho_v, rho_l`.

Water functions use K and **kg/m³**. Transport requires finite t > 0 and rho >= 0.
Enhanced conductivity takes a five-cell range: cp, cv in J/(kg K), viscosity in
Pa s, and drho_dp, drho_dp_ref in kg/(m³ Pa); cp >= cv > 0, viscosity > 0,
derivatives >= 0. The reference derivative is at 970.644 K and the same density.
Ice codes 0–4 mean Ih, III, V, VI, VII. Melting temperatures must lie in the
inclusive `HELMHOLTZ.MELTING_RANGE(ice)` bounds. Sublimation accepts 50–273.16 K.
Invalid numeric inputs return #NUM!; malformed ranges return #VALUE!.
Excel cells use double precision, so no separate float functions are exposed.
Pressure limits and phase stability are caller checks.

| Function | Inputs | Result units |
|---|---|---|
| `HELMHOLTZ.WATER_VISCOSITY` | t, rho | Pa s |
| `HELMHOLTZ.WATER_VISCOSITY_ENHANCED` | t, rho, drho_dp, drho_dp_ref | Pa s |
| `HELMHOLTZ.WATER_CONDUCTIVITY` | t, rho | W/(m K) |
| `HELMHOLTZ.WATER_CONDUCTIVITY_ENHANCED` | t, rho, critical | W/(m K) |
| `HELMHOLTZ.MELTING_PRESSURE` | ice, t | Pa |
| `HELMHOLTZ.MELTING_RANGE` | ice | K |
| `HELMHOLTZ.SUBLIMATION_PRESSURE` | t | Pa |

## Uncertainty

This section is optional. Existing formulas do not change: the plain functions keep their names,
arguments, errors and results. The same name cannot work for an uncertain call, because a cell holds
one number and the uncertain result has three parts. Use the function with `_U` at the end.

The arguments are the inputs in the same order, then one standard deviation for each input in the same
order. An empty standard deviation cell counts as 0. Plain formula and `_U` formula, side by side:

| Plain | Uncertain |
|---|---|
| `=HELMHOLTZ.ANCILLARY_PRESSURE(fit, 400, 200, 300)` | `=HELMHOLTZ.ANCILLARY_PRESSURE_U(fit, 400, 200, 300, , 0, 0, 0.5)` |
| `=HELMHOLTZ.SUBLIMATION_PRESSURE(230)` | `=HELMHOLTZ.SUBLIMATION_PRESSURE_U(230, 0.1)` |

The result is a row of three cells: value, std_dev, note. The value has the bits of the plain result.
The std_dev has the unit of the result. The note cell is empty, or holds the near_limit warning as text.
An XLL error cell cannot hold text, so a refused call shows only the error: `#NUM!` for a std_dev that is
negative, infinite or NaN, `#VALUE!` for a deviation that the core cannot carry (the fit terms, `t_crit`,
`p_crit`, `rho_crit` and the ice form are exact: use 0 or leave the cell empty), and `#N/A` for an output that
is unavailable (a jump at a seam; these functions have one output). The XLL tests compare every `anc`
and `wat` row of `tests/data/uncertain_reference.tsv`.

| Excel name | Arguments | Result |
|---|---|---|
| `HELMHOLTZ.ANCILLARY_PRESSURE_U` | `terms, t_crit, p_crit, t, terms_sd, t_crit_sd, p_crit_sd, t_sd` | Pa |
| `HELMHOLTZ.ANCILLARY_LIQUID_DENSITY_U` | `terms, t_crit, rho_crit, t, terms_sd, t_crit_sd, rho_crit_sd, t_sd` | mol/m^3 |
| `HELMHOLTZ.ANCILLARY_VAPOR_DENSITY_U` | `terms, t_crit, rho_crit, t, terms_sd, t_crit_sd, rho_crit_sd, t_sd` | mol/m^3 |
| `HELMHOLTZ.SURFACE_TENSION_U` | `terms, t_crit, t, terms_sd, t_crit_sd, t_sd` | N/m |
| `HELMHOLTZ.SURFACE_TENSION_DT_U` | `terms, t_crit, t, terms_sd, t_crit_sd, t_sd` | N/(m K) |
| `HELMHOLTZ.ANCILLARY_PRESSURE_DT_U` | `terms, t_crit, p_crit, t, terms_sd, t_crit_sd, p_crit_sd, t_sd` | Pa/K |
| `HELMHOLTZ.ANCILLARY_LIQUID_DENSITY_DT_U` | `terms, t_crit, rho_crit, t, terms_sd, t_crit_sd, rho_crit_sd, t_sd` | mol/(m^3 K) |
| `HELMHOLTZ.ANCILLARY_VAPOR_DENSITY_DT_U` | `terms, t_crit, rho_crit, t, terms_sd, t_crit_sd, rho_crit_sd, t_sd` | mol/(m^3 K) |
| `HELMHOLTZ.WATER_VISCOSITY_U` | `t, rho, t_sd, rho_sd` | Pa s |
| `HELMHOLTZ.WATER_VISCOSITY_ENHANCED_U` | `t, rho, drho_dp, drho_dp_ref, t_sd, rho_sd, drho_dp_sd, drho_dp_ref_sd` | Pa s |
| `HELMHOLTZ.WATER_CONDUCTIVITY_U` | `t, rho, t_sd, rho_sd` | W/(m K) |
| `HELMHOLTZ.WATER_CONDUCTIVITY_ENHANCED_U` | `t, rho, critical, t_sd, rho_sd, critical_sd` (five cells each: cp, cv, viscosity, drho_dp, drho_dp_ref) | W/(m K) |
| `HELMHOLTZ.MELTING_PRESSURE_U` | `ice, t, ice_sd, t_sd` | Pa |
| `HELMHOLTZ.SUBLIMATION_PRESSURE_U` | `t, t_sd` | Pa |

`MELTING_RANGE` returns constants and has no `_U` form. The ancillary and surface tension `_U` functions
carry the deviation of `t` only.

## Errors

Invalid numerical inputs and a core `no_value` result give `#NUM!`.
Wrong range shape, nonnumeric cells, oversized ranges, failed coercion and other
core failures (including `no_convergence`) give `#VALUE!`. Malformed model vectors
and noninteger exponents give `#NUM!`. An invalid density phase gives `#VALUE!`.

## The declarations

`excel-xll/src/xll_abi.h` contains our own declarations of interoperability facts
from the public Excel C API reference, recalled without fetching source text.
No Microsoft SDK file or sample was read, copied, added to the tree or fetched.
These declarations are covered by the project's MIT OR Apache-2.0 licence;
there is no bundled Microsoft SDK licence. See [provenance](../PROVENANCE.md).
Compile-time size checks pin 8-byte pointers, the `XLOPER12` type offset of 24,
and the 32-byte record size. They check layout, not compatibility with unsupported
Excel versions or platforms.

## Example

The harness uses made-up caller inputs, not a real-fluid model. The ancillary
range is one row `0.125, 1.5`; call `HELMHOLTZ.ANCILLARY_PRESSURE(terms,400,200,300)`.
The ideal vector is the column `0, 0, 2.5, 0, 0`; call
`HELMHOLTZ.ALPHA0(ideal,0.5,1.25)`. The power range is one row
`0.125, 2, 1.5, 0, 1`; call `HELMHOLTZ.POWER_TERMS(terms,0.5,1.25)`.
For the two derivative results the example prints only the first (`a`) cell.
The last call repeats the pressure example with invalid `t_crit = 0`.
Numbers are formatted with 12 significant digits (`%.12g`).

<!-- expected output of the XLL harness example -->
```text
HELMHOLTZ.ANCILLARY_PRESSURE = 204.210372429
HELMHOLTZ.ALPHA0 (a) = -0.135288302274
HELMHOLTZ.POWER_TERMS (a) = 0.0436732026855
HELMHOLTZ.ANCILLARY_PRESSURE (invalid t_crit) = #NUM!
```

## Water examples

Enter `=HELMHOLTZ.WATER_VISCOSITY(298.15,998)` and
`=HELMHOLTZ.WATER_CONDUCTIVITY(298.15,998)` first.
For enhancement enter `=HELMHOLTZ.WATER_VISCOSITY_ENHANCED(298.15,998,0,0)`
and `=HELMHOLTZ.WATER_CONDUCTIVITY_ENHANCED(298.15,998,A1:A5)` with
A1:A5 holding 4200, 4000, 0.001, 0, 0 (illustrative caller inputs).
Use `=HELMHOLTZ.MELTING_PRESSURE(0,260)`, `=HELMHOLTZ.MELTING_RANGE(0)`,
and `=HELMHOLTZ.SUBLIMATION_PRESSURE(230)` for the phase boundaries.
The range spills lower and upper bounds. The XLL harness checks these results:

```text
viscosity = 0.00088973510015
enhanced viscosity = 0.00088973510015
conductivity = 0.607712867588
enhanced conductivity = 0.607712867588
melting pressure = 138268113.002
sublimation pressure = 8.94735274019
melting lower = 251.165
melting upper = 273.16
```

## Technical notes

### Gate build

From the checkout root, run the project gate:

```sh
nice -n 10 tools/gate.sh
```

The XLL steps require mingw-w64 (`x86_64-w64-mingw32-gcc`), the Rust
`x86_64-pc-windows-gnu` target, clang-tidy, cppcheck and Wine, in addition to the
other project gate prerequisites. The gate builds the C static library with
`cargo build --offline --locked -j 2 --release --target x86_64-pc-windows-gnu
-p ricemath-helmholtz-capi`, obtains native link libraries with `cargo rustc`
`--print native-static-libs`, and cross-links `excel-xll/src/xll.c` with
`-static-libgcc -shared`. The output is `target/xll/ricemath_helmholtz.xll`;
the console host is `target/xll/harness.exe`. No signing step or certificate
placeholder is part of the build. A successful gate ends with `GATE GREEN`.

### Lint and tests

The gate compiles both XLL and harness with these gcc flags:

```text
-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion
-Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align
-Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer
-Icapi/include -Iexcel-xll/src
```

It runs clang-tidy with `excel-xll/.clang-tidy` and the mingw system headers,
and cppcheck with `--platform=win64 --enable=warning,style,performance,portability
--error-exitcode=1 --inline-suppr --std=c11`. Lint exceptions use only
`// NOLINT(<check>): <reason>` or `// cppcheck-suppress <id> ; <reason>`.
The Wine host verifies registration, argument conversion, error mapping and all
f64 fixture results against the native result stream, preserving numerical bits.
`docs.c` checks each registered name in the function table and compares the example
below with live exported UDF results, printing the first differing line.

The gate generates `target/xll/fixture_results.tsv` with the wasm crate's native
`fixture_results` example, then runs:

```sh
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" \
  wine target/xll/harness.exe target/xll/ricemath_helmholtz.xll target/xll/fixture_results.tsv tests/fixtures
```

The prefix is isolated in `target/xll/wine`; the DLL overrides disable Mono and
HTML engine loading. For a focused document check after building, replace the
result-stream argument and fixture-directory argument with `--docs`.
