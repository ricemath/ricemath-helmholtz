"""C layouts and prototypes in header export order; no retained error state."""

import ctypes as ct
import importlib.util
import os
import sys
from pathlib import Path


class LibraryNotFoundError(OSError):
    """The explicit library path or repository build is missing."""


def load() -> ct.CDLL:
    """Load the explicit path, else the wheel's bundled library, else the repository build.

    The last step is the file of the pyo3 module, which holds the C functions too (the source
    package has no separate C library); it is found without an import.
    A set RICEMATH_HELMHOLTZ_LIB is the only candidate, so a wrong path fails loudly.
    """
    here = Path(__file__).resolve().parent
    filename = {
        "darwin": "libricemath_helmholtz_capi.dylib",
        "win32": "ricemath_helmholtz_capi.dll",
    }.get(sys.platform, "libricemath_helmholtz_capi.so")
    bundled = here / "_lib" / filename
    default = here.parents[1] / "target" / "release" / filename
    explicit = os.environ.get("RICEMATH_HELMHOLTZ_LIB")
    spec = importlib.util.find_spec(f"{__package__}._native_pyo3")
    module_file = Path(spec.origin) if spec is not None and spec.origin else None
    candidates = [Path(explicit)] if explicit else [bundled, default]
    if module_file is not None and not explicit:
        candidates.append(module_file)
    errors = []
    for path in candidates:
        if not explicit and not path.is_file():
            continue
        try:
            return ct.CDLL(str(path))
        except OSError as error:
            errors.append(f"{path}: {error}")
    message = (
        f"Cannot load RICEMATH_HELMHOLTZ_LIB={explicit!r}; installed wheel library: {bundled}; "
        f"repository default: {default}; pyo3 module file: {module_file}"
    )
    if errors:
        message += " (" + "; ".join(errors) + ")"
    raise LibraryNotFoundError(message)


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
            if name in ("const char *", "char*")
            else ct.POINTER(ctype(name[:-1].removeprefix("const ").strip()))
        )
    return TYPES[name.removeprefix("rm_helmholtz_")]


LAYOUTS = [
    line.split()
    for line in (
        "error_detail code:int32_t set:uint32_t expected:uint64_t found:uint64_t "
        "index:uint64_t expected_value:double found_value:double field[32]:char "
        "reason[128]:char\n"
        "ideal_power n:double t:double\n"
        "ideal_power_f32 n:float t:float\n"
        "planck_einstein v:double theta:double\n"
        "planck_einstein_f32 v:float theta:float\n"
        "power_term n:double d:uint32_t t:double l:uint32_t gamma:double\n"
        "power_term_f32 n:float d:uint32_t t:float l:uint32_t gamma:float\n"
        "gauss_term n:double d:uint32_t t:double eta:double beta:double gamma:double "
        "epsilon:double\n"
        "gauss_term_f32 n:float d:uint32_t t:float eta:float beta:float gamma:float epsilon:float\n"
        "nonanalytic_term n:double a:double b:double beta:double big_a:double big_b:double "
        "big_c:double big_d:double\n"
        "nonanalytic_term_f32 n:float a:float b:float beta:float big_a:float big_b:float "
        "big_c:float big_d:float\n"
        "ideal a1:double a2:double c:double power:ideal_power* power_len:size_t "
        "planck:planck_einstein* planck_len:size_t\n"
        "ideal_f32 a1:float a2:float c:float power:ideal_power_f32* power_len:size_t "
        "planck:planck_einstein_f32* planck_len:size_t\n"
        "residual power:power_term* power_len:size_t gauss:gauss_term* gauss_len:size_t "
        "nonanalytic:nonanalytic_term* nonanalytic_len:size_t\n"
        "residual_f32 power:power_term_f32* power_len:size_t gauss:gauss_term_f32* "
        "gauss_len:size_t nonanalytic:nonanalytic_term_f32* nonanalytic_len:size_t\n"
        "derivs a:double a_d:double a_t:double a_dd:double a_dt:double a_tt:double\n"
        "derivs_f32 a:float a_d:float a_t:float a_dd:float a_dt:float a_tt:float\n"
        "ancillary_term n:double t:double\n"
        "ancillary_term_f32 n:float t:float\n"
        "fluid t_red:double rho_red:double r:double molar_mass:double t_crit:double "
        "p_crit:double rho_crit:double rho_max:double ideal:ideal residual:residual\n"
        "fluid_f32 t_red:float rho_red:float r:float molar_mass:float t_crit:float "
        "p_crit:float rho_crit:float rho_max:float ideal:ideal_f32 residual:residual_f32\n"
        "state_values p:double z:double u:double h:double s:double a:double g:double cv:double "
        "cp:double w:double dp_drho:double dp_dt:double ln_phi:double\n"
        "state_values_f32 p:float z:float u:float h:float s:float a:float g:float cv:float "
        "cp:float w:float dp_drho:float dp_dt:float ln_phi:float\n"
        "saturation_values p:double rho_l:double rho_v:double iterations:uint32_t\n"
        "saturation_values_f32 p:float rho_l:float rho_v:float iterations:uint32_t\n"
        "saturation_p_values t:double rho_l:double rho_v:double iterations:uint32_t\n"
        "saturation_p_values_f32 t:float rho_l:float rho_v:float iterations:uint32_t\n"
        "flash_values phase:int32_t rho:double state:state_values\n"
        "flash_values_f32 phase:int32_t rho:float state:state_values_f32\n"
        "double_exp_term n:double d:uint32_t t:double ld:uint32_t gd:double lt:uint32_t gt:double\n"
        "double_exp_term_f32 n:float d:uint32_t t:float ld:uint32_t gd:float lt:uint32_t gt:float\n"
        "spinodal rho_v:double rho_l:double\n"
        "spinodal_f32 rho_v:float rho_l:float\n"
    ).splitlines()
]

for _name, *_fields in LAYOUTS:
    _members = []
    for _entry in _fields:
        _field, _kind = _entry.split(":")
        if "[" in _field:
            _field, _length = _field[:-1].split("[")
            _type = ctype(_kind) * int(_length)
        else:
            _type = ctype(_kind)
        _members.append((_field, _type))
    TYPES[_name] = type(_name, (ct.Structure,), {"_fields_": _members})

PROTOTYPES = [
    (name, result, [entry.split(":") for entry in args])
    for name, result, *args in (
        line.split()
        for line in (
            "alpha0 int32_t ideal:ideal* delta:double tau:double out:derivs* detail:error_detail*\n"
            "alpha0_f32 int32_t ideal:ideal_f32* delta:float tau:float out:derivs_f32* "
            "detail:error_detail*\n"
            "alphar int32_t residual:residual* delta:double tau:double out:derivs* "
            "detail:error_detail*\n"
            "alphar_f32 int32_t residual:residual_f32* delta:float tau:float out:derivs_f32* "
            "detail:error_detail*\n"
            "power_terms int32_t terms:power_term* terms_len:size_t delta:double tau:double "
            "out:derivs* detail:error_detail*\n"
            "power_terms_f32 int32_t terms:power_term_f32* terms_len:size_t delta:float tau:float "
            "out:derivs_f32* detail:error_detail*\n"
            "gauss_terms int32_t terms:gauss_term* terms_len:size_t delta:double tau:double "
            "out:derivs* detail:error_detail*\n"
            "gauss_terms_f32 int32_t terms:gauss_term_f32* terms_len:size_t delta:float tau:float "
            "out:derivs_f32* detail:error_detail*\n"
            "nonanalytic_terms int32_t terms:nonanalytic_term* terms_len:size_t delta:double "
            "tau:double out:derivs* detail:error_detail*\n"
            "nonanalytic_terms_f32 int32_t terms:nonanalytic_term_f32* terms_len:size_t "
            "delta:float tau:float out:derivs_f32* detail:error_detail*\n"
            "error_kind int32_t code:int32_t\n"
            "error_kind_name char* code:int32_t\n"
            "version char*\n"
            "ancillary_pressure int32_t terms:ancillary_term* terms_len:size_t t_crit:double "
            "p_crit:double t:double out:double* detail:error_detail*\n"
            "ancillary_liquid_density int32_t terms:ancillary_term* terms_len:size_t t_crit:double "
            "rho_crit:double t:double out:double* detail:error_detail*\n"
            "ancillary_vapor_density int32_t terms:ancillary_term* terms_len:size_t t_crit:double "
            "rho_crit:double t:double out:double* detail:error_detail*\n"
            "state int32_t fluid:fluid* t:double rho:double out:state_values* "
            "detail:error_detail*\n"
            "density_pt int32_t fluid:fluid* p:double t:double phase:int32_t out:double* "
            "detail:error_detail*\n"
            "flash_pt int32_t fluid:fluid* p:double t:double out:flash_values* "
            "detail:error_detail*\n"
            "saturation_t int32_t fluid:fluid* t:double rho_l0:double vapor_start:double "
            "out:saturation_values* detail:error_detail*\n"
            "saturation_p int32_t fluid:fluid* p:double t0:double rho_l0:double vapor_start:double "
            "out:saturation_p_values* detail:error_detail*\n"
            "virial_b int32_t fluid:fluid* t:double out:double* detail:error_detail*\n"
            "virial_c int32_t fluid:fluid* t:double out:double* detail:error_detail*\n"
            "boyle_temperature int32_t fluid:fluid* t_lo:double t_hi:double out:double* "
            "detail:error_detail*\n"
            "ancillary_pressure_f32 int32_t terms:ancillary_term_f32* terms_len:size_t "
            "t_crit:float p_crit:float t:float out:float* detail:error_detail*\n"
            "ancillary_liquid_density_f32 int32_t terms:ancillary_term_f32* terms_len:size_t "
            "t_crit:float rho_crit:float t:float out:float* detail:error_detail*\n"
            "ancillary_vapor_density_f32 int32_t terms:ancillary_term_f32* terms_len:size_t "
            "t_crit:float rho_crit:float t:float out:float* detail:error_detail*\n"
            "state_f32 int32_t fluid:fluid_f32* t:float rho:float out:state_values_f32* "
            "detail:error_detail*\n"
            "density_pt_f32 int32_t fluid:fluid_f32* p:float t:float phase:int32_t out:float* "
            "detail:error_detail*\n"
            "flash_pt_f32 int32_t fluid:fluid_f32* p:float t:float out:flash_values_f32* "
            "detail:error_detail*\n"
            "saturation_t_f32 int32_t fluid:fluid_f32* t:float rho_l0:float vapor_start:float "
            "out:saturation_values_f32* detail:error_detail*\n"
            "saturation_p_f32 int32_t fluid:fluid_f32* p:float t0:float rho_l0:float "
            "vapor_start:float out:saturation_p_values_f32* detail:error_detail*\n"
            "virial_b_f32 int32_t fluid:fluid_f32* t:float out:float* detail:error_detail*\n"
            "virial_c_f32 int32_t fluid:fluid_f32* t:float out:float* detail:error_detail*\n"
            "boyle_temperature_f32 int32_t fluid:fluid_f32* t_lo:float t_hi:float out:float* "
            "detail:error_detail*\n"
            "surface_tension int32_t terms:ancillary_term* terms_len:size_t t_crit:double t:double "
            "out:double* detail:error_detail*\n"
            "surface_tension_dt int32_t terms:ancillary_term* terms_len:size_t t_crit:double "
            "t:double out:double* detail:error_detail*\n"
            "ancillary_pressure_dt int32_t terms:ancillary_term* terms_len:size_t t_crit:double "
            "p_crit:double t:double out:double* detail:error_detail*\n"
            "ancillary_liquid_density_dt int32_t terms:ancillary_term* terms_len:size_t "
            "t_crit:double rho_crit:double t:double out:double* detail:error_detail*\n"
            "ancillary_vapor_density_dt int32_t terms:ancillary_term* terms_len:size_t "
            "t_crit:double rho_crit:double t:double out:double* detail:error_detail*\n"
            "ancillary_temperature int32_t terms:ancillary_term* terms_len:size_t t_crit:double "
            "p_crit:double t_min:double p:double out:double* detail:error_detail*\n"
            "sinh_cosh_terms int32_t sinh:planck_einstein* sinh_len:size_t cosh:planck_einstein* "
            "cosh_len:size_t tau:double out:derivs* detail:error_detail*\n"
            "double_exp_terms int32_t terms:double_exp_term* terms_len:size_t delta:double "
            "tau:double out:derivs* detail:error_detail*\n"
            "spinodal_densities int32_t fluid:fluid* t:double out:spinodal* detail:error_detail*\n"
            "saturation_p_from_ancillary int32_t fluid:fluid* pressure:ancillary_term* "
            "pressure_len:size_t liquid:ancillary_term* liquid_len:size_t vapor:ancillary_term* "
            "vapor_len:size_t t_min:double p:double out:saturation_p_values* detail:error_detail*\n"
            "surface_tension_f32 int32_t terms:ancillary_term_f32* terms_len:size_t t_crit:float "
            "t:float out:float* detail:error_detail*\n"
            "surface_tension_dt_f32 int32_t terms:ancillary_term_f32* terms_len:size_t "
            "t_crit:float t:float out:float* detail:error_detail*\n"
            "ancillary_pressure_dt_f32 int32_t terms:ancillary_term_f32* terms_len:size_t "
            "t_crit:float p_crit:float t:float out:float* detail:error_detail*\n"
            "ancillary_liquid_density_dt_f32 int32_t terms:ancillary_term_f32* terms_len:size_t "
            "t_crit:float rho_crit:float t:float out:float* detail:error_detail*\n"
            "ancillary_vapor_density_dt_f32 int32_t terms:ancillary_term_f32* terms_len:size_t "
            "t_crit:float rho_crit:float t:float out:float* detail:error_detail*\n"
            "ancillary_temperature_f32 int32_t terms:ancillary_term_f32* terms_len:size_t "
            "t_crit:float p_crit:float t_min:float p:float out:float* detail:error_detail*\n"
            "sinh_cosh_terms_f32 int32_t sinh:planck_einstein_f32* sinh_len:size_t "
            "cosh:planck_einstein_f32* cosh_len:size_t tau:float out:derivs_f32* "
            "detail:error_detail*\n"
            "double_exp_terms_f32 int32_t terms:double_exp_term_f32* terms_len:size_t delta:float "
            "tau:float out:derivs_f32* detail:error_detail*\n"
            "spinodal_densities_f32 int32_t fluid:fluid_f32* t:float out:spinodal_f32* "
            "detail:error_detail*\n"
            "saturation_p_from_ancillary_f32 int32_t fluid:fluid_f32* pressure:ancillary_term_f32* "
            "pressure_len:size_t liquid:ancillary_term_f32* liquid_len:size_t "
            "vapor:ancillary_term_f32* vapor_len:size_t t_min:float p:float "
            "out:saturation_p_values_f32* detail:error_detail*\n"
        ).splitlines()
    )
]

LIB = load()
for _name, _result, _args in PROTOTYPES:
    _fn = getattr(LIB, "rm_helmholtz_" + _name)
    _fn.argtypes = [ctype(kind) for _, kind in _args]
    _fn.restype = ctype(_result)
