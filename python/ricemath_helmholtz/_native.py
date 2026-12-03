"""C layouts and prototypes in header export order; no retained error state."""

import ctypes as ct
import os
import sys
from pathlib import Path


class LibraryNotFoundError(OSError):
    """The explicit library path or repository build is missing."""


def load() -> ct.CDLL:
    """Load the explicit path, or the platform repository release artifact."""
    root = Path(__file__).resolve().parents[2]
    filename = {
        "darwin": "libricemath_helmholtz_capi.dylib",
        "win32": "ricemath_helmholtz_capi.dll",
    }.get(sys.platform, "libricemath_helmholtz_capi.so")
    default = root / "target" / "release" / filename
    explicit = os.environ.get("RICEMATH_HELMHOLTZ_LIB")
    path = Path(explicit) if explicit else default
    try:
        return ct.CDLL(str(path))
    except OSError as error:
        message = f"Cannot load RICEMATH_HELMHOLTZ_LIB={explicit!r}; repository default: {default}"
        raise LibraryNotFoundError(message) from error


TYPES = {
    "double": ct.c_double,
    "float": ct.c_float,
    "uint32_t": ct.c_uint32,
    "int32_t": ct.c_int32,
    "uint64_t": ct.c_uint64,
    "size_t": ct.c_size_t,
    "char": ct.c_char,
}


def ctype(name: str) -> type:
    """Resolve the deliberately small C header type vocabulary."""
    if name.endswith("*"):
        return (
            ct.c_char_p
            if name == "const char *"
            else ct.POINTER(ctype(name[:-1].removeprefix("const ").strip()))
        )
    return TYPES[name.removeprefix("rm_helmholtz_")]


LAYOUTS = [
    (
        "error_detail",
        [
            ("code", "int32_t"),
            ("set", "uint32_t"),
            ("expected", "uint64_t"),
            ("found", "uint64_t"),
            ("index", "uint64_t"),
            ("expected_value", "double"),
            ("found_value", "double"),
            ("field[32]", "char"),
            ("reason[128]", "char"),
        ],
    ),
    ("ideal_power", [("n", "double"), ("t", "double")]),
    ("ideal_power_f32", [("n", "float"), ("t", "float")]),
    ("planck_einstein", [("v", "double"), ("theta", "double")]),
    ("planck_einstein_f32", [("v", "float"), ("theta", "float")]),
    (
        "power_term",
        [
            ("n", "double"),
            ("d", "uint32_t"),
            ("t", "double"),
            ("l", "uint32_t"),
            ("gamma", "double"),
        ],
    ),
    (
        "power_term_f32",
        [("n", "float"), ("d", "uint32_t"), ("t", "float"), ("l", "uint32_t"), ("gamma", "float")],
    ),
    (
        "gauss_term",
        [
            ("n", "double"),
            ("d", "uint32_t"),
            ("t", "double"),
            ("eta", "double"),
            ("beta", "double"),
            ("gamma", "double"),
            ("epsilon", "double"),
        ],
    ),
    (
        "gauss_term_f32",
        [
            ("n", "float"),
            ("d", "uint32_t"),
            ("t", "float"),
            ("eta", "float"),
            ("beta", "float"),
            ("gamma", "float"),
            ("epsilon", "float"),
        ],
    ),
    (
        "nonanalytic_term",
        [
            ("n", "double"),
            ("a", "double"),
            ("b", "double"),
            ("beta", "double"),
            ("big_a", "double"),
            ("big_b", "double"),
            ("big_c", "double"),
            ("big_d", "double"),
        ],
    ),
    (
        "nonanalytic_term_f32",
        [
            ("n", "float"),
            ("a", "float"),
            ("b", "float"),
            ("beta", "float"),
            ("big_a", "float"),
            ("big_b", "float"),
            ("big_c", "float"),
            ("big_d", "float"),
        ],
    ),
    (
        "ideal",
        [
            ("a1", "double"),
            ("a2", "double"),
            ("c", "double"),
            ("power", "const rm_helmholtz_ideal_power *"),
            ("power_len", "size_t"),
            ("planck", "const rm_helmholtz_planck_einstein *"),
            ("planck_len", "size_t"),
        ],
    ),
    (
        "ideal_f32",
        [
            ("a1", "float"),
            ("a2", "float"),
            ("c", "float"),
            ("power", "const rm_helmholtz_ideal_power_f32 *"),
            ("power_len", "size_t"),
            ("planck", "const rm_helmholtz_planck_einstein_f32 *"),
            ("planck_len", "size_t"),
        ],
    ),
    (
        "residual",
        [
            ("power", "const rm_helmholtz_power_term *"),
            ("power_len", "size_t"),
            ("gauss", "const rm_helmholtz_gauss_term *"),
            ("gauss_len", "size_t"),
            ("nonanalytic", "const rm_helmholtz_nonanalytic_term *"),
            ("nonanalytic_len", "size_t"),
        ],
    ),
    (
        "residual_f32",
        [
            ("power", "const rm_helmholtz_power_term_f32 *"),
            ("power_len", "size_t"),
            ("gauss", "const rm_helmholtz_gauss_term_f32 *"),
            ("gauss_len", "size_t"),
            ("nonanalytic", "const rm_helmholtz_nonanalytic_term_f32 *"),
            ("nonanalytic_len", "size_t"),
        ],
    ),
    (
        "derivs",
        [
            ("a", "double"),
            ("a_d", "double"),
            ("a_t", "double"),
            ("a_dd", "double"),
            ("a_dt", "double"),
            ("a_tt", "double"),
        ],
    ),
    (
        "derivs_f32",
        [
            ("a", "float"),
            ("a_d", "float"),
            ("a_t", "float"),
            ("a_dd", "float"),
            ("a_dt", "float"),
            ("a_tt", "float"),
        ],
    ),
    ("ancillary_term", [("n", "double"), ("t", "double")]),
    ("ancillary_term_f32", [("n", "float"), ("t", "float")]),
    (
        "fluid",
        [
            ("t_red", "double"),
            ("rho_red", "double"),
            ("r", "double"),
            ("molar_mass", "double"),
            ("t_crit", "double"),
            ("p_crit", "double"),
            ("rho_crit", "double"),
            ("rho_max", "double"),
            ("ideal", "rm_helmholtz_ideal"),
            ("residual", "rm_helmholtz_residual"),
        ],
    ),
    (
        "fluid_f32",
        [
            ("t_red", "float"),
            ("rho_red", "float"),
            ("r", "float"),
            ("molar_mass", "float"),
            ("t_crit", "float"),
            ("p_crit", "float"),
            ("rho_crit", "float"),
            ("rho_max", "float"),
            ("ideal", "rm_helmholtz_ideal_f32"),
            ("residual", "rm_helmholtz_residual_f32"),
        ],
    ),
    (
        "state_values",
        [
            ("p", "double"),
            ("z", "double"),
            ("u", "double"),
            ("h", "double"),
            ("s", "double"),
            ("a", "double"),
            ("g", "double"),
            ("cv", "double"),
            ("cp", "double"),
            ("w", "double"),
            ("dp_drho", "double"),
            ("dp_dt", "double"),
            ("ln_phi", "double"),
        ],
    ),
    (
        "state_values_f32",
        [
            ("p", "float"),
            ("z", "float"),
            ("u", "float"),
            ("h", "float"),
            ("s", "float"),
            ("a", "float"),
            ("g", "float"),
            ("cv", "float"),
            ("cp", "float"),
            ("w", "float"),
            ("dp_drho", "float"),
            ("dp_dt", "float"),
            ("ln_phi", "float"),
        ],
    ),
    (
        "saturation_values",
        [("p", "double"), ("rho_l", "double"), ("rho_v", "double"), ("iterations", "uint32_t")],
    ),
    (
        "saturation_values_f32",
        [("p", "float"), ("rho_l", "float"), ("rho_v", "float"), ("iterations", "uint32_t")],
    ),
    (
        "saturation_p_values",
        [("t", "double"), ("rho_l", "double"), ("rho_v", "double"), ("iterations", "uint32_t")],
    ),
    (
        "saturation_p_values_f32",
        [("t", "float"), ("rho_l", "float"), ("rho_v", "float"), ("iterations", "uint32_t")],
    ),
    (
        "flash_values",
        [("phase", "int32_t"), ("rho", "double"), ("state", "rm_helmholtz_state_values")],
    ),
    (
        "flash_values_f32",
        [("phase", "int32_t"), ("rho", "float"), ("state", "rm_helmholtz_state_values_f32")],
    ),
    (
        "double_exp_term",
        [
            ("n", "double"),
            ("d", "uint32_t"),
            ("t", "double"),
            ("ld", "uint32_t"),
            ("gd", "double"),
            ("lt", "uint32_t"),
            ("gt", "double"),
        ],
    ),
    (
        "double_exp_term_f32",
        [
            ("n", "float"),
            ("d", "uint32_t"),
            ("t", "float"),
            ("ld", "uint32_t"),
            ("gd", "float"),
            ("lt", "uint32_t"),
            ("gt", "float"),
        ],
    ),
    ("spinodal", [("rho_l", "double"), ("rho_v", "double")]),
    ("spinodal_f32", [("rho_l", "float"), ("rho_v", "float")]),
]

for _name, _fields in LAYOUTS:
    _members = []
    for _field, _kind in _fields:
        if "[" in _field:
            _field, _length = _field[:-1].split("[")
            _type = ctype(_kind) * int(_length)
        else:
            _type = ctype(_kind)
        _members.append((_field, _type))
    TYPES[_name] = type(_name, (ct.Structure,), {"_fields_": _members})

PROTOTYPES = [
    (
        "alpha0",
        "int32_t",
        [
            ("ideal", "const rm_helmholtz_ideal *"),
            ("delta", "double"),
            ("tau", "double"),
            ("out", "rm_helmholtz_derivs *"),
            ("detail", "rm_helmholtz_error_detail *"),
        ],
    ),
    (
        "alpha0_f32",
        "int32_t",
        [
            ("ideal", "const rm_helmholtz_ideal_f32 *"),
            ("delta", "float"),
            ("tau", "float"),
            ("out", "rm_helmholtz_derivs_f32 *"),
            ("detail", "rm_helmholtz_error_detail *"),
        ],
    ),
    (
        "alphar",
        "int32_t",
        [
            ("residual", "const rm_helmholtz_residual *"),
            ("delta", "double"),
            ("tau", "double"),
            ("out", "rm_helmholtz_derivs *"),
            ("detail", "rm_helmholtz_error_detail *"),
        ],
    ),
    (
        "alphar_f32",
        "int32_t",
        [
            ("residual", "const rm_helmholtz_residual_f32 *"),
            ("delta", "float"),
            ("tau", "float"),
            ("out", "rm_helmholtz_derivs_f32 *"),
            ("detail", "rm_helmholtz_error_detail *"),
        ],
    ),
    (
        "power_terms",
        "int32_t",
        [
            ("terms", "const rm_helmholtz_power_term *"),
            ("terms_len", "size_t"),
            ("delta", "double"),
            ("tau", "double"),
            ("out", "rm_helmholtz_derivs *"),
            ("detail", "rm_helmholtz_error_detail *"),
        ],
    ),
    (
        "power_terms_f32",
        "int32_t",
        [
            ("terms", "const rm_helmholtz_power_term_f32 *"),
            ("terms_len", "size_t"),
            ("delta", "float"),
            ("tau", "float"),
            ("out", "rm_helmholtz_derivs_f32 *"),
            ("detail", "rm_helmholtz_error_detail *"),
        ],
    ),
    (
        "gauss_terms",
        "int32_t",
        [
            ("terms", "const rm_helmholtz_gauss_term *"),
            ("terms_len", "size_t"),
            ("delta", "double"),
            ("tau", "double"),
            ("out", "rm_helmholtz_derivs *"),
            ("detail", "rm_helmholtz_error_detail *"),
        ],
    ),
    (
        "gauss_terms_f32",
        "int32_t",
        [
            ("terms", "const rm_helmholtz_gauss_term_f32 *"),
            ("terms_len", "size_t"),
            ("delta", "float"),
            ("tau", "float"),
            ("out", "rm_helmholtz_derivs_f32 *"),
            ("detail", "rm_helmholtz_error_detail *"),
        ],
    ),
    (
        "nonanalytic_terms",
        "int32_t",
        [
            ("terms", "const rm_helmholtz_nonanalytic_term *"),
            ("terms_len", "size_t"),
            ("delta", "double"),
            ("tau", "double"),
            ("out", "rm_helmholtz_derivs *"),
            ("detail", "rm_helmholtz_error_detail *"),
        ],
    ),
    (
        "nonanalytic_terms_f32",
        "int32_t",
        [
            ("terms", "const rm_helmholtz_nonanalytic_term_f32 *"),
            ("terms_len", "size_t"),
            ("delta", "float"),
            ("tau", "float"),
            ("out", "rm_helmholtz_derivs_f32 *"),
            ("detail", "rm_helmholtz_error_detail *"),
        ],
    ),
    ("error_kind", "int32_t", [("code", "int32_t")]),
    (
        "ancillary_pressure",
        "int32_t",
        [
            ("terms", "const rm_helmholtz_ancillary_term *"),
            ("terms_len", "size_t"),
            ("t_crit", "double"),
            ("p_crit", "double"),
            ("t", "double"),
            ("out", "double *"),
            ("detail", "rm_helmholtz_error_detail *"),
        ],
    ),
    (
        "ancillary_liquid_density",
        "int32_t",
        [
            ("terms", "const rm_helmholtz_ancillary_term *"),
            ("terms_len", "size_t"),
            ("t_crit", "double"),
            ("rho_crit", "double"),
            ("t", "double"),
            ("out", "double *"),
            ("detail", "rm_helmholtz_error_detail *"),
        ],
    ),
    (
        "ancillary_vapor_density",
        "int32_t",
        [
            ("terms", "const rm_helmholtz_ancillary_term *"),
            ("terms_len", "size_t"),
            ("t_crit", "double"),
            ("rho_crit", "double"),
            ("t", "double"),
            ("out", "double *"),
            ("detail", "rm_helmholtz_error_detail *"),
        ],
    ),
    (
        "state",
        "int32_t",
        [
            ("fluid", "const rm_helmholtz_fluid *"),
            ("t", "double"),
            ("rho", "double"),
            ("out", "rm_helmholtz_state_values *"),
            ("detail", "rm_helmholtz_error_detail *"),
        ],
    ),
    (
        "density_pt",
        "int32_t",
        [
            ("fluid", "const rm_helmholtz_fluid *"),
            ("p", "double"),
            ("t", "double"),
            ("phase", "int32_t"),
            ("out", "double *"),
            ("detail", "rm_helmholtz_error_detail *"),
        ],
    ),
    (
        "flash_pt",
        "int32_t",
        [
            ("fluid", "const rm_helmholtz_fluid *"),
            ("p", "double"),
            ("t", "double"),
            ("out", "rm_helmholtz_flash_values *"),
            ("detail", "rm_helmholtz_error_detail *"),
        ],
    ),
    (
        "saturation_t",
        "int32_t",
        [
            ("fluid", "const rm_helmholtz_fluid *"),
            ("t", "double"),
            ("rho_l0", "double"),
            ("vapor_start", "double"),
            ("out", "rm_helmholtz_saturation_values *"),
            ("detail", "rm_helmholtz_error_detail *"),
        ],
    ),
    (
        "saturation_p",
        "int32_t",
        [
            ("fluid", "const rm_helmholtz_fluid *"),
            ("p", "double"),
            ("t0", "double"),
            ("rho_l0", "double"),
            ("vapor_start", "double"),
            ("out", "rm_helmholtz_saturation_p_values *"),
            ("detail", "rm_helmholtz_error_detail *"),
        ],
    ),
    (
        "virial_b",
        "int32_t",
        [
            ("fluid", "const rm_helmholtz_fluid *"),
            ("t", "double"),
            ("out", "double *"),
            ("detail", "rm_helmholtz_error_detail *"),
        ],
    ),
    (
        "virial_c",
        "int32_t",
        [
            ("fluid", "const rm_helmholtz_fluid *"),
            ("t", "double"),
            ("out", "double *"),
            ("detail", "rm_helmholtz_error_detail *"),
        ],
    ),
    (
        "boyle_temperature",
        "int32_t",
        [
            ("fluid", "const rm_helmholtz_fluid *"),
            ("t_lo", "double"),
            ("t_hi", "double"),
            ("out", "double *"),
            ("detail", "rm_helmholtz_error_detail *"),
        ],
    ),
    (
        "ancillary_pressure_f32",
        "int32_t",
        [
            ("terms", "const rm_helmholtz_ancillary_term_f32 *"),
            ("terms_len", "size_t"),
            ("t_crit", "float"),
            ("p_crit", "float"),
            ("t", "float"),
            ("out", "float *"),
            ("detail", "rm_helmholtz_error_detail *"),
        ],
    ),
    (
        "ancillary_liquid_density_f32",
        "int32_t",
        [
            ("terms", "const rm_helmholtz_ancillary_term_f32 *"),
            ("terms_len", "size_t"),
            ("t_crit", "float"),
            ("rho_crit", "float"),
            ("t", "float"),
            ("out", "float *"),
            ("detail", "rm_helmholtz_error_detail *"),
        ],
    ),
    (
        "ancillary_vapor_density_f32",
        "int32_t",
        [
            ("terms", "const rm_helmholtz_ancillary_term_f32 *"),
            ("terms_len", "size_t"),
            ("t_crit", "float"),
            ("rho_crit", "float"),
            ("t", "float"),
            ("out", "float *"),
            ("detail", "rm_helmholtz_error_detail *"),
        ],
    ),
    (
        "state_f32",
        "int32_t",
        [
            ("fluid", "const rm_helmholtz_fluid_f32 *"),
            ("t", "float"),
            ("rho", "float"),
            ("out", "rm_helmholtz_state_values_f32 *"),
            ("detail", "rm_helmholtz_error_detail *"),
        ],
    ),
    (
        "density_pt_f32",
        "int32_t",
        [
            ("fluid", "const rm_helmholtz_fluid_f32 *"),
            ("p", "float"),
            ("t", "float"),
            ("phase", "int32_t"),
            ("out", "float *"),
            ("detail", "rm_helmholtz_error_detail *"),
        ],
    ),
    (
        "flash_pt_f32",
        "int32_t",
        [
            ("fluid", "const rm_helmholtz_fluid_f32 *"),
            ("p", "float"),
            ("t", "float"),
            ("out", "rm_helmholtz_flash_values_f32 *"),
            ("detail", "rm_helmholtz_error_detail *"),
        ],
    ),
    (
        "saturation_t_f32",
        "int32_t",
        [
            ("fluid", "const rm_helmholtz_fluid_f32 *"),
            ("t", "float"),
            ("rho_l0", "float"),
            ("vapor_start", "float"),
            ("out", "rm_helmholtz_saturation_values_f32 *"),
            ("detail", "rm_helmholtz_error_detail *"),
        ],
    ),
    (
        "saturation_p_f32",
        "int32_t",
        [
            ("fluid", "const rm_helmholtz_fluid_f32 *"),
            ("p", "float"),
            ("t0", "float"),
            ("rho_l0", "float"),
            ("vapor_start", "float"),
            ("out", "rm_helmholtz_saturation_p_values_f32 *"),
            ("detail", "rm_helmholtz_error_detail *"),
        ],
    ),
    (
        "virial_b_f32",
        "int32_t",
        [
            ("fluid", "const rm_helmholtz_fluid_f32 *"),
            ("t", "float"),
            ("out", "float *"),
            ("detail", "rm_helmholtz_error_detail *"),
        ],
    ),
    (
        "virial_c_f32",
        "int32_t",
        [
            ("fluid", "const rm_helmholtz_fluid_f32 *"),
            ("t", "float"),
            ("out", "float *"),
            ("detail", "rm_helmholtz_error_detail *"),
        ],
    ),
    (
        "boyle_temperature_f32",
        "int32_t",
        [
            ("fluid", "const rm_helmholtz_fluid_f32 *"),
            ("t_lo", "float"),
            ("t_hi", "float"),
            ("out", "float *"),
            ("detail", "rm_helmholtz_error_detail *"),
        ],
    ),
    (
        "surface_tension",
        "int32_t",
        [
            ("terms", "const rm_helmholtz_ancillary_term *"),
            ("terms_len", "size_t"),
            ("t_crit", "double"),
            ("t", "double"),
            ("out", "double *"),
            ("detail", "rm_helmholtz_error_detail *"),
        ],
    ),
    (
        "surface_tension_dt",
        "int32_t",
        [
            ("terms", "const rm_helmholtz_ancillary_term *"),
            ("terms_len", "size_t"),
            ("t_crit", "double"),
            ("t", "double"),
            ("out", "double *"),
            ("detail", "rm_helmholtz_error_detail *"),
        ],
    ),
    (
        "ancillary_pressure_dt",
        "int32_t",
        [
            ("terms", "const rm_helmholtz_ancillary_term *"),
            ("terms_len", "size_t"),
            ("t_crit", "double"),
            ("p_crit", "double"),
            ("t", "double"),
            ("out", "double *"),
            ("detail", "rm_helmholtz_error_detail *"),
        ],
    ),
    (
        "ancillary_liquid_density_dt",
        "int32_t",
        [
            ("terms", "const rm_helmholtz_ancillary_term *"),
            ("terms_len", "size_t"),
            ("t_crit", "double"),
            ("rho_crit", "double"),
            ("t", "double"),
            ("out", "double *"),
            ("detail", "rm_helmholtz_error_detail *"),
        ],
    ),
    (
        "ancillary_vapor_density_dt",
        "int32_t",
        [
            ("terms", "const rm_helmholtz_ancillary_term *"),
            ("terms_len", "size_t"),
            ("t_crit", "double"),
            ("rho_crit", "double"),
            ("t", "double"),
            ("out", "double *"),
            ("detail", "rm_helmholtz_error_detail *"),
        ],
    ),
    (
        "ancillary_temperature",
        "int32_t",
        [
            ("terms", "const rm_helmholtz_ancillary_term *"),
            ("terms_len", "size_t"),
            ("t_crit", "double"),
            ("p_crit", "double"),
            ("t_min", "double"),
            ("p", "double"),
            ("out", "double *"),
            ("detail", "rm_helmholtz_error_detail *"),
        ],
    ),
    (
        "sinh_cosh_terms",
        "int32_t",
        [
            ("sinh", "const rm_helmholtz_planck_einstein *"),
            ("sinh_len", "size_t"),
            ("cosh", "const rm_helmholtz_planck_einstein *"),
            ("cosh_len", "size_t"),
            ("tau", "double"),
            ("out", "rm_helmholtz_derivs *"),
            ("detail", "rm_helmholtz_error_detail *"),
        ],
    ),
    (
        "double_exp_terms",
        "int32_t",
        [
            ("terms", "const rm_helmholtz_double_exp_term *"),
            ("terms_len", "size_t"),
            ("delta", "double"),
            ("tau", "double"),
            ("out", "rm_helmholtz_derivs *"),
            ("detail", "rm_helmholtz_error_detail *"),
        ],
    ),
    (
        "spinodal_densities",
        "int32_t",
        [
            ("fluid", "const rm_helmholtz_fluid *"),
            ("t", "double"),
            ("out", "rm_helmholtz_spinodal *"),
            ("detail", "rm_helmholtz_error_detail *"),
        ],
    ),
    (
        "saturation_p_from_ancillary",
        "int32_t",
        [
            ("fluid", "const rm_helmholtz_fluid *"),
            ("pressure", "const rm_helmholtz_ancillary_term *"),
            ("pressure_len", "size_t"),
            ("liquid", "const rm_helmholtz_ancillary_term *"),
            ("liquid_len", "size_t"),
            ("vapor", "const rm_helmholtz_ancillary_term *"),
            ("vapor_len", "size_t"),
            ("t_min", "double"),
            ("p", "double"),
            ("out", "rm_helmholtz_saturation_p_values *"),
            ("detail", "rm_helmholtz_error_detail *"),
        ],
    ),
    (
        "surface_tension_f32",
        "int32_t",
        [
            ("terms", "const rm_helmholtz_ancillary_term_f32 *"),
            ("terms_len", "size_t"),
            ("t_crit", "float"),
            ("t", "float"),
            ("out", "float *"),
            ("detail", "rm_helmholtz_error_detail *"),
        ],
    ),
    (
        "surface_tension_dt_f32",
        "int32_t",
        [
            ("terms", "const rm_helmholtz_ancillary_term_f32 *"),
            ("terms_len", "size_t"),
            ("t_crit", "float"),
            ("t", "float"),
            ("out", "float *"),
            ("detail", "rm_helmholtz_error_detail *"),
        ],
    ),
    (
        "ancillary_pressure_dt_f32",
        "int32_t",
        [
            ("terms", "const rm_helmholtz_ancillary_term_f32 *"),
            ("terms_len", "size_t"),
            ("t_crit", "float"),
            ("p_crit", "float"),
            ("t", "float"),
            ("out", "float *"),
            ("detail", "rm_helmholtz_error_detail *"),
        ],
    ),
    (
        "ancillary_liquid_density_dt_f32",
        "int32_t",
        [
            ("terms", "const rm_helmholtz_ancillary_term_f32 *"),
            ("terms_len", "size_t"),
            ("t_crit", "float"),
            ("rho_crit", "float"),
            ("t", "float"),
            ("out", "float *"),
            ("detail", "rm_helmholtz_error_detail *"),
        ],
    ),
    (
        "ancillary_vapor_density_dt_f32",
        "int32_t",
        [
            ("terms", "const rm_helmholtz_ancillary_term_f32 *"),
            ("terms_len", "size_t"),
            ("t_crit", "float"),
            ("rho_crit", "float"),
            ("t", "float"),
            ("out", "float *"),
            ("detail", "rm_helmholtz_error_detail *"),
        ],
    ),
    (
        "ancillary_temperature_f32",
        "int32_t",
        [
            ("terms", "const rm_helmholtz_ancillary_term_f32 *"),
            ("terms_len", "size_t"),
            ("t_crit", "float"),
            ("p_crit", "float"),
            ("t_min", "float"),
            ("p", "float"),
            ("out", "float *"),
            ("detail", "rm_helmholtz_error_detail *"),
        ],
    ),
    (
        "sinh_cosh_terms_f32",
        "int32_t",
        [
            ("sinh", "const rm_helmholtz_planck_einstein_f32 *"),
            ("sinh_len", "size_t"),
            ("cosh", "const rm_helmholtz_planck_einstein_f32 *"),
            ("cosh_len", "size_t"),
            ("tau", "float"),
            ("out", "rm_helmholtz_derivs_f32 *"),
            ("detail", "rm_helmholtz_error_detail *"),
        ],
    ),
    (
        "double_exp_terms_f32",
        "int32_t",
        [
            ("terms", "const rm_helmholtz_double_exp_term_f32 *"),
            ("terms_len", "size_t"),
            ("delta", "float"),
            ("tau", "float"),
            ("out", "rm_helmholtz_derivs_f32 *"),
            ("detail", "rm_helmholtz_error_detail *"),
        ],
    ),
    (
        "spinodal_densities_f32",
        "int32_t",
        [
            ("fluid", "const rm_helmholtz_fluid_f32 *"),
            ("t", "float"),
            ("out", "rm_helmholtz_spinodal_f32 *"),
            ("detail", "rm_helmholtz_error_detail *"),
        ],
    ),
    (
        "saturation_p_from_ancillary_f32",
        "int32_t",
        [
            ("fluid", "const rm_helmholtz_fluid_f32 *"),
            ("pressure", "const rm_helmholtz_ancillary_term_f32 *"),
            ("pressure_len", "size_t"),
            ("liquid", "const rm_helmholtz_ancillary_term_f32 *"),
            ("liquid_len", "size_t"),
            ("vapor", "const rm_helmholtz_ancillary_term_f32 *"),
            ("vapor_len", "size_t"),
            ("t_min", "float"),
            ("p", "float"),
            ("out", "rm_helmholtz_saturation_p_values_f32 *"),
            ("detail", "rm_helmholtz_error_detail *"),
        ],
    ),
]

LIB = load()
for _name, _result, _args in PROTOTYPES:
    _fn = getattr(LIB, "rm_helmholtz_" + _name)
    _fn.argtypes = [ctype(kind) for _, kind in _args]
    _fn.restype = ctype(_result)
