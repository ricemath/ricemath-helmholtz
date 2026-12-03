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
    "power_terms",
    "power_terms_f32",
    "gauss_terms",
    "gauss_terms_f32",
    "nonanalytic_terms",
    "nonanalytic_terms_f32",
    "ancillary_pressure",
    "ancillary_liquid_density",
    "ancillary_vapor_density",
    "density_pt",
    "saturation_p",
    "ancillary_pressure_f32",
    "ancillary_liquid_density_f32",
    "ancillary_vapor_density_f32",
    "density_pt_f32",
    "saturation_p_f32",
    "surface_tension",
    "surface_tension_dt",
    "ancillary_pressure_dt",
    "ancillary_liquid_density_dt",
    "ancillary_vapor_density_dt",
    "ancillary_temperature",
    "sinh_cosh_terms",
    "double_exp_terms",
    "spinodal_densities",
    "saturation_p_from_ancillary",
    "surface_tension_f32",
    "surface_tension_dt_f32",
    "ancillary_pressure_dt_f32",
    "ancillary_liquid_density_dt_f32",
    "ancillary_vapor_density_dt_f32",
    "ancillary_temperature_f32",
    "sinh_cosh_terms_f32",
    "double_exp_terms_f32",
    "spinodal_densities_f32",
    "saturation_p_from_ancillary_f32",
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
