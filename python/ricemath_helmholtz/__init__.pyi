from collections.abc import Mapping, Sequence

from ._errors import HelmholtzError as HelmholtzError
from ._errors import InvalidInputError as InvalidInputError
from ._errors import NoConvergenceError as NoConvergenceError
from ._errors import NoValueError as NoValueError
from ._errors import NullPointerError as NullPointerError
from ._errors import PanicError as PanicError
from ._errors import UnknownError as UnknownError
from ._functions import Phase as Phase
from ._native import LibraryNotFoundError as LibraryNotFoundError

__version__: str
__all__ = [
    "alpha0",
    "alpha0_f32",
    "alphar",
    "alphar_f32",
    "ancillary_liquid_density",
    "ancillary_liquid_density_dt",
    "ancillary_liquid_density_dt_f32",
    "ancillary_liquid_density_f32",
    "ancillary_pressure",
    "ancillary_pressure_dt",
    "ancillary_pressure_dt_f32",
    "ancillary_pressure_f32",
    "ancillary_temperature",
    "ancillary_temperature_f32",
    "ancillary_vapor_density",
    "ancillary_vapor_density_dt",
    "ancillary_vapor_density_dt_f32",
    "ancillary_vapor_density_f32",
    "boyle_temperature",
    "boyle_temperature_f32",
    "density_pt",
    "density_pt_f32",
    "double_exp_terms",
    "double_exp_terms_f32",
    "flash_ph",
    "flash_ph_f32",
    "flash_pq",
    "flash_pq_f32",
    "flash_ps",
    "flash_ps_f32",
    "flash_pt",
    "flash_pt_f32",
    "flash_tq",
    "flash_tq_f32",
    "flash_trho",
    "flash_trho_f32",
    "gauss_terms",
    "gauss_terms_f32",
    "joule_thomson_inversion_zero_density",
    "joule_thomson_inversion_zero_density_f32",
    "joule_thomson_zero_density",
    "joule_thomson_zero_density_f32",
    "nonanalytic_terms",
    "nonanalytic_terms_f32",
    "power_terms",
    "power_terms_f32",
    "saturation_p",
    "saturation_p_f32",
    "saturation_p_from_ancillary",
    "saturation_p_from_ancillary_f32",
    "saturation_slopes",
    "saturation_slopes_f32",
    "saturation_t",
    "saturation_t_f32",
    "sinh_cosh_terms",
    "sinh_cosh_terms_f32",
    "spinodal_densities",
    "spinodal_densities_f32",
    "state",
    "state_derived",
    "state_derived_f32",
    "state_f32",
    "surface_tension",
    "surface_tension_dt",
    "surface_tension_dt_f32",
    "surface_tension_f32",
    "vaporization",
    "vaporization_f32",
    "virial_b",
    "virial_b_dt",
    "virial_b_dt_f32",
    "virial_b_f32",
    "virial_c",
    "virial_c_f32",
]

def alpha0(ideal: Mapping[str, object], delta: float, tau: float) -> object: ...
def alpha0_f32(ideal: Mapping[str, object], delta: float, tau: float) -> object: ...
def alphar(res: Mapping[str, object], delta: float, tau: float) -> object: ...
def alphar_f32(res: Mapping[str, object], delta: float, tau: float) -> object: ...
def power_terms(terms: Sequence[Mapping[str, object]], delta: float, tau: float) -> object: ...
def power_terms_f32(terms: Sequence[Mapping[str, object]], delta: float, tau: float) -> object: ...
def gauss_terms(terms: Sequence[Mapping[str, object]], delta: float, tau: float) -> object: ...
def gauss_terms_f32(terms: Sequence[Mapping[str, object]], delta: float, tau: float) -> object: ...
def nonanalytic_terms(
    terms: Sequence[Mapping[str, object]], delta: float, tau: float
) -> object: ...
def nonanalytic_terms_f32(
    terms: Sequence[Mapping[str, object]], delta: float, tau: float
) -> object: ...
def ancillary_pressure(
    terms: Sequence[Mapping[str, object]], t_crit: float, p_crit: float, t: float
) -> object: ...
def ancillary_liquid_density(
    terms: Sequence[Mapping[str, object]], t_crit: float, rho_crit: float, t: float
) -> object: ...
def ancillary_vapor_density(
    terms: Sequence[Mapping[str, object]], t_crit: float, rho_crit: float, t: float
) -> object: ...
def density_pt(fluid: Mapping[str, object], p: float, t: float, phase: int) -> object: ...
def saturation_p(
    fluid: Mapping[str, object], p: float, t0: float, rho_l0: float, vapor_start: float
) -> object: ...
def ancillary_pressure_f32(
    terms: Sequence[Mapping[str, object]], t_crit: float, p_crit: float, t: float
) -> object: ...
def ancillary_liquid_density_f32(
    terms: Sequence[Mapping[str, object]], t_crit: float, rho_crit: float, t: float
) -> object: ...
def ancillary_vapor_density_f32(
    terms: Sequence[Mapping[str, object]], t_crit: float, rho_crit: float, t: float
) -> object: ...
def density_pt_f32(fluid: Mapping[str, object], p: float, t: float, phase: int) -> object: ...
def saturation_p_f32(
    fluid: Mapping[str, object], p: float, t0: float, rho_l0: float, vapor_start: float
) -> object: ...
def surface_tension(terms: Sequence[Mapping[str, object]], t_crit: float, t: float) -> object: ...
def surface_tension_dt(
    terms: Sequence[Mapping[str, object]], t_crit: float, t: float
) -> object: ...
def ancillary_pressure_dt(
    terms: Sequence[Mapping[str, object]], t_crit: float, p_crit: float, t: float
) -> object: ...
def ancillary_liquid_density_dt(
    terms: Sequence[Mapping[str, object]], t_crit: float, rho_crit: float, t: float
) -> object: ...
def ancillary_vapor_density_dt(
    terms: Sequence[Mapping[str, object]], t_crit: float, rho_crit: float, t: float
) -> object: ...
def ancillary_temperature(
    terms: Sequence[Mapping[str, object]], t_crit: float, p_crit: float, t_min: float, p: float
) -> object: ...
def sinh_cosh_terms(
    sinh: Sequence[Mapping[str, object]], cosh: Sequence[Mapping[str, object]], tau: float
) -> object: ...
def double_exp_terms(terms: Sequence[Mapping[str, object]], delta: float, tau: float) -> object: ...
def spinodal_densities(fluid: Mapping[str, object], t: float) -> object: ...
def saturation_p_from_ancillary(
    fluid: Mapping[str, object],
    pressure: Sequence[Mapping[str, object]],
    liquid: Sequence[Mapping[str, object]],
    vapor: Sequence[Mapping[str, object]],
    t_min: float,
    p: float,
) -> object: ...
def surface_tension_f32(
    terms: Sequence[Mapping[str, object]], t_crit: float, t: float
) -> object: ...
def surface_tension_dt_f32(
    terms: Sequence[Mapping[str, object]], t_crit: float, t: float
) -> object: ...
def ancillary_pressure_dt_f32(
    terms: Sequence[Mapping[str, object]], t_crit: float, p_crit: float, t: float
) -> object: ...
def ancillary_liquid_density_dt_f32(
    terms: Sequence[Mapping[str, object]], t_crit: float, rho_crit: float, t: float
) -> object: ...
def ancillary_vapor_density_dt_f32(
    terms: Sequence[Mapping[str, object]], t_crit: float, rho_crit: float, t: float
) -> object: ...
def ancillary_temperature_f32(
    terms: Sequence[Mapping[str, object]], t_crit: float, p_crit: float, t_min: float, p: float
) -> object: ...
def sinh_cosh_terms_f32(
    sinh: Sequence[Mapping[str, object]], cosh: Sequence[Mapping[str, object]], tau: float
) -> object: ...
def double_exp_terms_f32(
    terms: Sequence[Mapping[str, object]], delta: float, tau: float
) -> object: ...
def spinodal_densities_f32(fluid: Mapping[str, object], t: float) -> object: ...
def saturation_p_from_ancillary_f32(
    fluid: Mapping[str, object],
    pressure: Sequence[Mapping[str, object]],
    liquid: Sequence[Mapping[str, object]],
    vapor: Sequence[Mapping[str, object]],
    t_min: float,
    p: float,
) -> object: ...
def state_derived(fluid: Mapping[str, object], t: float, rho: float) -> object: ...
def state_derived_f32(fluid: Mapping[str, object], t: float, rho: float) -> object: ...
def vaporization(fluid: Mapping[str, object], t: float, rho_l0: float, rho_v0: float) -> object: ...
def vaporization_f32(
    fluid: Mapping[str, object], t: float, rho_l0: float, rho_v0: float
) -> object: ...
def saturation_slopes(
    fluid: Mapping[str, object], t: float, liquid0: float, vapor0: float
) -> object: ...
def saturation_slopes_f32(
    fluid: Mapping[str, object], t: float, liquid0: float, vapor0: float
) -> object: ...
def flash_ph(
    fluid: Mapping[str, object], p: float, h: float, t_lo: float, t_hi: float
) -> object: ...
def flash_ph_f32(
    fluid: Mapping[str, object], p: float, h: float, t_lo: float, t_hi: float
) -> object: ...
def flash_ps(
    fluid: Mapping[str, object], p: float, s: float, t_lo: float, t_hi: float
) -> object: ...
def flash_ps_f32(
    fluid: Mapping[str, object], p: float, s: float, t_lo: float, t_hi: float
) -> object: ...
def flash_tq(
    fluid: Mapping[str, object], t: float, quality: float, rho_l0: float, vapor_start: float
) -> object: ...
def flash_tq_f32(
    fluid: Mapping[str, object], t: float, quality: float, rho_l0: float, vapor_start: float
) -> object: ...
def flash_pq(
    fluid: Mapping[str, object],
    p: float,
    quality: float,
    t0: float,
    rho_l0: float,
    vapor_start: float,
) -> object: ...
def flash_pq_f32(
    fluid: Mapping[str, object],
    p: float,
    quality: float,
    t0: float,
    rho_l0: float,
    vapor_start: float,
) -> object: ...
def flash_trho(
    fluid: Mapping[str, object], t: float, rho: float, rho_l0: float, vapor_start: float
) -> object: ...
def flash_trho_f32(
    fluid: Mapping[str, object], t: float, rho: float, rho_l0: float, vapor_start: float
) -> object: ...
def virial_b_dt(fluid: Mapping[str, object], t: float) -> object: ...
def virial_b_dt_f32(fluid: Mapping[str, object], t: float) -> object: ...
def joule_thomson_zero_density(fluid: Mapping[str, object], t: float) -> object: ...
def joule_thomson_zero_density_f32(fluid: Mapping[str, object], t: float) -> object: ...
def joule_thomson_inversion_zero_density(
    fluid: Mapping[str, object], t_lo: float, t_hi: float
) -> object: ...
def joule_thomson_inversion_zero_density_f32(
    fluid: Mapping[str, object], t_lo: float, t_hi: float
) -> object: ...
def state(fluid: Mapping[str, object], t: float, rho: float) -> object: ...
def state_f32(fluid: Mapping[str, object], t: float, rho: float) -> object: ...
def saturation_t(
    fluid: Mapping[str, object], t: float, rho_l0: float, vapor_start: float
) -> object: ...
def saturation_t_f32(
    fluid: Mapping[str, object], t: float, rho_l0: float, vapor_start: float
) -> object: ...
def flash_pt(fluid: Mapping[str, object], p: float, t: float) -> object: ...
def flash_pt_f32(fluid: Mapping[str, object], p: float, t: float) -> object: ...
def virial_b(fluid: Mapping[str, object], t: float) -> object: ...
def virial_b_f32(fluid: Mapping[str, object], t: float) -> object: ...
def virial_c(fluid: Mapping[str, object], t: float) -> object: ...
def virial_c_f32(fluid: Mapping[str, object], t: float) -> object: ...
def boyle_temperature(fluid: Mapping[str, object], t_lo: float, t_hi: float) -> object: ...
def boyle_temperature_f32(fluid: Mapping[str, object], t_lo: float, t_hi: float) -> object: ...
