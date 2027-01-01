# Methods of the virial module

Source file: `src/virial.rs`. `T` in K, `B` in m^3/mol, `C` in m^6/mol^2. Starting equations of the
derivations: the compressibility factor `Z = p / (rho R T) = 1 + delta alphar_d(delta, tau)` with
`delta = rho / rho_red` and `tau = t_red / T`; the virial series `Z = 1 + B rho + C rho^2 + ...`.
All functions check the fluid first. `alphar` accepts `delta = 0` and gives the limits there.

## virial_b

What it calculates: the second virial coefficient. Input rule: `T` finite and greater than 0.
Derivation. Expand `alphar_d(delta, tau)` at `delta = 0`: `alphar_d = a_d(0) + delta a_dd(0) + ...`, so
`Z - 1 = delta a_d(0) + delta^2 a_dd(0) + ...`. With `delta = rho / rho_red`, the term in `rho` is
`B = a_d(0, tau) / rho_red`. The code: `r = alphar(residual, 0, t_red / T)`, `B = r.a_d / rho_red`.
`NoValue` when not finite.

## virial_c

Derivation. The term in `rho^2` of the series above is `a_dd(0, tau) / rho_red^2`, so
`C = r.a_dd / rho_red^2` with `r = alphar(residual, 0, t_red / T)`.

## virial_b_dt

What it calculates: `dB/dT` in m^3/(mol K). Derivation. `B = a_d(0, tau) / rho_red` and
`d tau / dT = -tau / T`, so `dB/dT = (a_dt(0, tau) / rho_red) (-tau / T) = -(tau / T) r.a_dt / rho_red`.

## joule_thomson_zero_density

What it calculates: the Joule-Thomson coefficient in K/Pa in the limit of zero density. Derivation. Use the
standard relation `mu = (T (dv/dT)_p - v) / cp`. At zero density `v = R T / p + B`, so
`(dv/dT)_p = R / p + dB/dT` and `T (dv/dT)_p - v = T dB/dT - B`. The ideal-gas isobaric heat capacity is
`cp0 = cv0 + R` with `cv0 = -R tau^2 alpha0_tt` (the ideal part of the state relations), so
`cp0 = R (1 - tau^2 alpha0_tt(1, tau))`. Hence `mu0 = (T dB/dT - B) / cp0`. The code computes
`db = virial_b_dt`, `b = virial_b`, `ideal = alpha0(ideal, 1, tau)`, `cp0 = R (1 - tau^2 ideal.a_tt)`,
`(T db - b) / cp0`. `NoValue` when not finite.

## boyle_temperature

The Boyle temperature is by definition the temperature where `B(T) = 0`. Input rules: `t_lo` finite and
greater than 0, `t_hi` finite and greater than `t_lo`. Steps: `b_lo = B(t_lo)`, `b_hi = B(t_hi)`; if one is 0
return that end; if both have the same sign: `NoValue`. Bisection with `m = lo + (hi - lo) / 2`, at most 200
times; return `m` when `m <= lo` or `m >= hi` or `B(m) = 0`; else keep the half with the sign change.
The result is a root in the bracket; a bracket with several roots gives one of them.

## joule_thomson_inversion_zero_density

The inversion temperature of the zero-density limit is by definition where `mu0 = 0`, that is (as
`cp0 > 0`) where `T dB/dT - B = 0`. Input rules and bisection as `boyle_temperature`, applied to
`T dB/dT - B` over `(t_lo, t_hi]`. A bracket without a sign change is `NoValue`.

## Scalar forms with uncertainty

### virial_b_u

The value is obtained directly from `virial_b`, retaining its bits. The fluid or fit coefficients and search settings are exact caller inputs. The measured scalar arguments are independent; their variances combine as `s² = sum (df/dx_i s_i)²`. Central differences check left and right slopes and two widths before accepting a finite derivative, and use one side at a domain boundary. A failed plain call or unresolved slope returns `Unavailable`. A two-standard-deviation probe outside the domain adds `NearLimit`. This propagates measurement uncertainty in the stated inputs, not model-parameter covariance. Precision: f64.

### virial_c_u

The value is obtained directly from `virial_c`, retaining its bits. The fluid or fit coefficients and search settings are exact caller inputs. The measured scalar arguments are independent; their variances combine as `s² = sum (df/dx_i s_i)²`. Central differences check left and right slopes and two widths before accepting a finite derivative, and use one side at a domain boundary. A failed plain call or unresolved slope returns `Unavailable`. A two-standard-deviation probe outside the domain adds `NearLimit`. This propagates measurement uncertainty in the stated inputs, not model-parameter covariance. Precision: f64.

### joule_thomson_zero_density_u

The value is obtained directly from `joule_thomson_zero_density`, retaining its bits. The fluid or fit coefficients and search settings are exact caller inputs. The measured scalar arguments are independent; their variances combine as `s² = sum (df/dx_i s_i)²`. Central differences check left and right slopes and two widths before accepting a finite derivative, and use one side at a domain boundary. A failed plain call or unresolved slope returns `Unavailable`. A two-standard-deviation probe outside the domain adds `NearLimit`. This propagates measurement uncertainty in the stated inputs, not model-parameter covariance. Precision: f64.

