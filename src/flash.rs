//! The `(p, T)` flash of a pure fluid: the stable density and the full state.
//!
//! Status: planned. Row `PT-FLASH` writes this module and its test file `tests/flash.rs`,
//! and sets `status: implemented` in `spec/flash.yaml`. Nothing else is in this file yet. It
//! needs the functions of the modules `density` and `state`.
//!
//! Types and function to write (keep each signature exactly; the spec file holds the formula,
//! the input rules, the citations and the routes).
//!
//! ```text
//! #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)] #[non_exhaustive]
//! pub enum FlashPhase { Liquid, Vapor, Supercritical }
//! #[derive(Clone, Copy, Debug, PartialEq)]
//! pub struct PtFlash<T> { pub phase: FlashPhase, pub rho: T, pub state: State<T> }
//! pub fn flash_pt<T: Float>(fluid: &Fluid<'_, T>, p: T, t: T) -> Result<PtFlash<T>, Error>
//! ```
//!
//! | Spec | Functions | Fixture (arguments; output) |
//! |---|---|---|
//! | `spec/flash.yaml` | `flash_pt` | `flash_pt (fluid, p, t, out)`: out 0 `rho`, 1 the phase (0 `Liquid`, 1 `Vapor`, 2 `Supercritical`), `2 + j` `state.to_array()[j]` |
//!
//! Input rules (checked first, in this order): `fluid.check()`; `p` and `t` finite and
//! greater than 0 (names `p`, `t`).
//!
//! Method:
//!
//! ```text
//! rho = density_pt(fluid, p, t, Phase::Stable)?;  state = state(fluid, t, rho)?
//! phase: t > t_crit and p > p_crit: Supercritical; else rho > rho_crit: Liquid; else Vapor
//! ```
//!
//! On the saturation line the two roots have equal Gibbs energy: the result is the vapor root
//! (the tie rule of `density_pt`). No two-phase state is formed in release 0.1.
