"""Table-built numerical wrappers; inputs are mappings and sequences of mappings."""

import ctypes as ct
from dataclasses import make_dataclass
from enum import IntEnum
from inspect import Parameter, Signature

from ._errors import check
from ._native import LIB, PROTOTYPES, TYPES, ctype


class Phase(IntEnum):
    """Density root selection."""

    LIQUID = 0
    VAPOR = 1
    STABLE = 2


for _suffix, _float in (("", "double"), ("_f32", "float")):
    for _layout, _fields in [
        ("state_derived", "kappa_t alpha_p mu_jt kappa_s gamma kappa_isentropic"),
        ("vaporization", "sat:saturation_values dh ds dp_dt"),
        (
            "saturation_slopes",
            "vap:vaporization drho_l_dt drho_v_dt dh_l_dt dh_v_dt c_sat_l c_sat_v",
        ),
        ("px_flash", "t rho quality"),
        ("quality_flash", "t p rho_l rho_v rho u h s"),
        ("density_flash", "phase:int32_t quality state:state_values flash:quality_flash"),
    ]:
        _members = []
        for _entry in _fields.split():
            _field, _, _kind = _entry.partition(":")
            _kind = (_kind + _suffix if _kind and _kind != "int32_t" else _kind) or _float
            _members.append((_field, ctype(_kind)))
        TYPES[_layout + _suffix] = type(_layout + _suffix, (ct.Structure,), {"_fields_": _members})
    for _name, _out, _fields in [
        ("state_derived", "state_derived", "t rho"),
        ("vaporization", "vaporization", "t rho_l0 rho_v0"),
        ("saturation_slopes", "saturation_slopes", "t liquid0 vapor0"),
        ("flash_ph", "px_flash", "p h t_lo t_hi"),
        ("flash_ps", "px_flash", "p s t_lo t_hi"),
        ("flash_tq", "quality_flash", "t quality rho_l0 vapor_start"),
        ("flash_pq", "quality_flash", "p quality t0 rho_l0 vapor_start"),
        ("flash_trho", "density_flash", "t rho rho_l0 vapor_start"),
        ("virial_b_dt", None, "t"),
        ("joule_thomson_zero_density", None, "t"),
        ("joule_thomson_inversion_zero_density", None, "t_lo t_hi"),
    ]:
        _args = [("fluid", "fluid" + _suffix + "*")] + [
            (field, _float) for field in _fields.split()
        ]
        _args += [("out", (_out + _suffix if _out else _float) + "*"), ("detail", "error_detail*")]
        PROTOTYPES.append((_name + _suffix, "int32_t", _args))
        _native = getattr(LIB, "rm_helmholtz_" + _name + _suffix)
        _native.argtypes, _native.restype = [ctype(kind) for _, kind in _args], ct.c_int32


RESULTS = {
    name: make_dataclass(
        name,
        [
            (field, float if kind in (ct.c_double, ct.c_float) else int)
            for field, kind in TYPES[name]._fields_
        ],
        frozen=True,
    )
    for name in (
        *[
            name
            for name in TYPES
            if name.removesuffix("_f32")
            in [
                "state_derived",
                "vaporization",
                "saturation_slopes",
                "px_flash",
                "quality_flash",
                "density_flash",
                "state_values",
                "saturation_values",
                "flash_values",
            ]
        ],
        "derivs",
        "derivs_f32",
        "saturation_p_values",
        "saturation_p_values_f32",
        "spinodal",
        "spinodal_f32",
    )
}


def build(kind: type, value: object) -> object:
    """Recursively build C data, retaining nested arrays through ctypes ownership."""
    if issubclass(kind, ct.Structure):
        values = dict(value)
        fields = []
        for name, member in kind._fields_:
            if name.endswith("_len"):
                fields.append(len(values.get(name[:-4], ())))
            elif name + "_len" in dict(kind._fields_):
                items = values.get(name, ())
                fields.append(
                    (member._type_ * len(items))(*(build(member._type_, item) for item in items))
                )
            else:
                fields.append(build(member, values[name]))
        return kind(*fields)
    return value


NAMES = [
    "state",
    "saturation_t",
    "flash_pt",
    "virial_b",
    "virial_c",
    "boyle_temperature",
    "state_derived",
    "vaporization",
    "saturation_slopes",
    "flash_ph",
    "flash_ps",
    "flash_tq",
    "flash_pq",
    "flash_trho",
    "virial_b_dt",
    "joule_thomson_zero_density",
    "joule_thomson_inversion_zero_density",
] + [
    "ancillary_pressure",
    "ancillary_liquid_density",
    "ancillary_vapor_density",
    "surface_tension",
    "surface_tension_dt",
    "ancillary_pressure_dt",
    "ancillary_liquid_density_dt",
    "ancillary_vapor_density_dt",
    "alpha0",
    "sinh_cosh_terms",
    "power_terms",
    "gauss_terms",
    "nonanalytic_terms",
    "alphar",
    "double_exp_terms",
    "density_pt",
    "spinodal_densities",
    "saturation_p",
    "ancillary_temperature",
    "saturation_p_from_ancillary",
]
FUNCTIONS = [
    (
        name,
        [
            ("res" if field == "residual" else field, kind)
            for field, kind in args[:-2]
            if not field.endswith("_len")
        ],
        args,
    )
    for name, _, args in PROTOTYPES
    if name.removesuffix("_f32") in NAMES
]


def result_of(out: object) -> object:
    """Copy nested C outputs to immutable Python values."""
    if isinstance(out, ct.Structure):
        return RESULTS[type(out).__name__](
            *(result_of(getattr(out, field)) for field, _ in out._fields_)
        )
    return out


def factory(name: str, parameters: list, args: list) -> object:
    """Make one checked wrapper with its public C-order signature."""
    signature = Signature(
        [Parameter(field, Parameter.POSITIONAL_OR_KEYWORD) for field, _ in parameters]
    )
    native = getattr(LIB, "rm_helmholtz_" + name)
    output = ctype(args[-2][1])._type_

    def call(*values: object, **keywords: object) -> object:
        bound = signature.bind(*values, **keywords).arguments
        inputs = []
        for field, kind in args[:-2]:
            value = bound["res" if field == "residual" else field.removesuffix("_len")]
            if field.endswith("_len"):
                inputs.append(len(value))
            elif kind.endswith("*"):
                member = ctype(kind)._type_
                if any(n == field + "_len" for n, _ in args):
                    inputs.append((member * len(value))(*(build(member, item) for item in value)))
                else:
                    inputs.append(ct.pointer(build(member, value)))
            else:
                inputs.append(value)
        out, detail = output(), TYPES["error_detail"]()
        check(native(*inputs, ct.byref(out), ct.byref(detail)), detail)
        return result_of(out) if issubclass(output, ct.Structure) else out.value

    call.__name__, call.__doc__, call.__signature__ = (
        name,
        f"Evaluate {name} in molar SI units; inputs are mappings or term sequences.",
        signature,
    )
    return call


for _name, _parameters, _args in FUNCTIONS:
    globals()[_name] = factory(_name, _parameters, _args)
