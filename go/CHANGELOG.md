# Changelog

This file uses the [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) form.
Each release uses the git tag `go/v<version>`. The tag for 0.1.2 is `go/v0.1.2`.

## [0.1.2]

### Added

- First Go release.
- Pure Go calculations with the standard library only, in float32 and float64.
- Caller-supplied fluid models, typed errors, tests, and examples.
- Optional cgo wrappers for the Rust C library.

The release includes these numerical functions:

| Function | Result and units |
|---|---|
| `Alpha0` | `Derivs`, dimensionless |
| `SinhCoshTerms` | `Derivs`, dimensionless |
| `PowerTerms` | `Derivs`, dimensionless |
| `GaussTerms` | `Derivs`, dimensionless |
| `NonanalyticTerms` | `Derivs`, dimensionless |
| `DoubleExpTerms` | `Derivs`, dimensionless |
| `Alphar` | `Derivs`, dimensionless |
| `NewState` | `State`, molar SI |
| `NewStateDerived` | `StateDerived`, six response properties |
| `DensityPt` | Density, mol/m^3 |
| `SpinodalDensities` | Two densities, mol/m^3 |
| `SaturationT` | `Saturation`, Pa and mol/m^3 |
| `NewVaporization` | `Vaporization`, latent properties |
| `NewSaturationSlopes` | `SaturationSlopes`, coexistence derivatives |
| `NewSaturationP` | `SaturationP`, K and mol/m^3 |
| `AncillaryTemperature` | Temperature, K |
| `SaturationPFromAncillary` | `SaturationP`, K and mol/m^3 |
| `AncillaryPressure` | Pressure, Pa |
| `AncillaryLiquidDensity` | Density, mol/m^3 |
| `AncillaryVaporDensity` | Density, mol/m^3 |
| `AncillaryPressureDt` | Pressure slope, Pa/K |
| `AncillaryLiquidDensityDt` | Density slope, mol/(m^3 K) |
| `AncillaryVaporDensityDt` | Density slope, mol/(m^3 K) |
| `SurfaceTension` | Surface tension, N/m |
| `SurfaceTensionDt` | Surface tension slope, N/(m K) |
| `VirialB` | B, m^3/mol |
| `VirialC` | C, m^6/mol^2 |
| `VirialBDt` | B slope, m^3/(mol K) |
| `BoyleTemperature` | Temperature, K |
| `JouleThomsonZeroDensity` | Coefficient, K/Pa |
| `JouleThomsonInversionZeroDensity` | Temperature, K |
| `FlashPt` | `PtFlash`, stable density and state |
| `FlashPh` | `PxFlash`, temperature, density, optional quality |
| `FlashPs` | `PxFlash`, temperature, density, optional quality |
| `FlashTq` | `QualityFlash`, coexistence properties |
| `FlashPq` | `QualityFlash`, coexistence properties |
| `FlashTrho` | `DensityFlash`, homogeneous or split state |
