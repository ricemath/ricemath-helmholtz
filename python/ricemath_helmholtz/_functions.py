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
        return (
            RESULTS[output.__name__](*(getattr(out, field) for field, _ in output._fields_))
            if issubclass(output, ct.Structure)
            else out.value
        )

    call.__name__, call.__doc__, call.__signature__ = (
        name,
        f"Evaluate {name} in molar SI units; inputs are mappings or term sequences.",
        signature,
    )
    return call


for _name, _parameters, _args in FUNCTIONS:
    globals()[_name] = factory(_name, _parameters, _args)
