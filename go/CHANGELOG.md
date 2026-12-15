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

- Helmholtz derivatives: `Alpha0`, `SinhCoshTerms`, `PowerTerms`, `GaussTerms`, `NonanalyticTerms`, `DoubleExpTerms`, `Alphar`.
- State and density: `NewState`, `NewStateDerived`, `DensityPt`, `SpinodalDensities`.
- Saturation: `SaturationT`, `NewVaporization`, `NewSaturationSlopes`, `NewSaturationP`, `SaturationPFromAncillary`.
- Ancillaries: `AncillaryTemperature`, `AncillaryPressure`, `AncillaryLiquidDensity`, `AncillaryVaporDensity`, `AncillaryPressureDt`, `AncillaryLiquidDensityDt`, `AncillaryVaporDensityDt`, `SurfaceTension`, `SurfaceTensionDt`.
- Virial properties: `VirialB`, `VirialC`, `VirialBDt`, `BoyleTemperature`, `JouleThomsonZeroDensity`, `JouleThomsonInversionZeroDensity`.
- Flash calculations: `FlashPt`, `FlashPh`, `FlashPs`, `FlashTq`, `FlashPq`, `FlashTrho`.
