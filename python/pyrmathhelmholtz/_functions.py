"""Table-built numerical wrappers; inputs are mappings and sequences of mappings."""

import ctypes as ct
from collections.abc import Mapping, Sequence
from dataclasses import make_dataclass
from enum import IntEnum
from inspect import Parameter, Signature
from typing import cast

from ._errors import check
from ._native import LIB, TYPES, ctype
from ._native import PROTOTYPES as BASE_PROTOTYPES

PROTOTYPES = cast("list[tuple[str, str, Sequence[Sequence[str]]]]", BASE_PROTOTYPES)


class Phase(IntEnum):
    """Density root selection."""

    LIQUID = 0
    VAPOR = 1
    STABLE = 2


for _suffix, _float in (("", "double"), ("_f32", "float")):
    for _layout, _fields in (
        ("state_derived_values", "kappa_t alpha_p mu_jt kappa_s gamma kappa_isentropic"),
        ("vaporization_values", "sat:saturation_values dh ds dp_dt"),
        (
            "saturation_slopes_values",
            "vap:vaporization_values drho_l_dt drho_v_dt dh_l_dt dh_v_dt c_sat_l c_sat_v",
        ),
        ("px_flash", "t rho quality"),
        ("quality_flash", "t p rho_l rho_v rho u h s"),
        ("density_flash", "phase:int32_t quality state:state_values flash:quality_flash"),
        ("critical_point_values", "t rho p iterations:uint32_t"),
        ("water_conductivity_critical", "cp cv viscosity drho_dp drho_dp_ref"),
        ("melting_range_values", "lo hi"),
    ):
        _members = []
        for _entry in _fields.split():
            _field, _, _kind = _entry.partition(":")
            if _kind and _kind not in ("int32_t", "uint32_t"):
                _kind += _suffix
            _members.append((_field, ctype(_kind or _float)))
        TYPES[_layout + _suffix] = type(_layout + _suffix, (ct.Structure,), {"_fields_": _members})
    for _name, _out, _fields in (
        ("state_derived", "state_derived_values", "t rho"),
        ("vaporization", "vaporization_values", "t rho_l0 rho_v0"),
        ("saturation_slopes", "saturation_slopes_values", "t liquid0 vapor0"),
        ("flash_ph", "px_flash", "p h t_lo t_hi"),
        ("flash_ps", "px_flash", "p s t_lo t_hi"),
        ("flash_tq", "quality_flash", "t quality rho_l0 vapor_start"),
        ("flash_pq", "quality_flash", "p quality t0 rho_l0 vapor_start"),
        ("flash_trho", "density_flash", "t rho rho_l0 vapor_start"),
        ("virial_b_dt", None, "t"),
        ("joule_thomson_zero_density", None, "t"),
        ("joule_thomson_inversion_zero_density", None, "t_lo t_hi"),
    ):
        _args = [
            ["fluid", "fluid" + _suffix + "*"],
            *([field, _float] for field in _fields.split()),
        ]
        _args += [["out", (_out + _suffix if _out else _float) + "*"], ["detail", "error_detail*"]]
        PROTOTYPES.append((_name + _suffix, "int32_t", _args))
    for _name, _args in (
        ("water_viscosity", "t rho"),
        ("water_viscosity_enhanced", "t rho drho_dp drho_dp_ref"),
        ("water_conductivity", "t rho"),
        ("sublimation_pressure", "t"),
    ):
        _water = [[field, _float] for field in _args.split()]
        PROTOTYPES.append(
            (
                _name + _suffix,
                "int32_t",
                [*_water, ["out", _float + "*"], ["detail", "error_detail*"]],
            )
        )
    PROTOTYPES.extend(
        (
            (
                "water_conductivity_enhanced" + _suffix,
                "int32_t",
                [
                    ["t", _float],
                    ["rho", _float],
                    ["critical", "water_conductivity_critical" + _suffix + "*"],
                    ["out", _float + "*"],
                    ["detail", "error_detail*"],
                ],
            ),
            (
                "melting_pressure" + _suffix,
                "int32_t",
                [
                    ["ice", "int32_t"],
                    ["t", _float],
                    ["out", _float + "*"],
                    ["detail", "error_detail*"],
                ],
            ),
            (
                "melting_range" + _suffix,
                "int32_t",
                [
                    ["ice", "int32_t"],
                    ["out", "melting_range_values" + _suffix + "*"],
                    ["detail", "error_detail*"],
                ],
            ),
        )
    )
    _fluid = ["fluid", "fluid" + _suffix + "*"]
    _term = "ancillary_term" + _suffix
    _tail = [["detail", "error_detail*"]]
    _saturation = [["out", "saturation_values" + _suffix + "*"], *_tail]
    PROTOTYPES.extend(
        (
            (
                "critical_point" + _suffix,
                "int32_t",
                [
                    _fluid,
                    ["t0", _float],
                    ["rho0", _float],
                    ["out", "critical_point_values" + _suffix + "*"],
                    *_tail,
                ],
            ),
            (
                "saturation_t_from_spinodal" + _suffix,
                "int32_t",
                [_fluid, ["t", _float], *_saturation],
            ),
            (
                "saturation_t_from_ancillary" + _suffix,
                "int32_t",
                [
                    _fluid,
                    ["liquid", _term + "*"],
                    ["liquid_len", "size_t"],
                    ["vapor", _term + "*"],
                    ["vapor_len", "size_t"],
                    ["t", _float],
                    *_saturation,
                ],
            ),
        )
    )


def build(kind: type, value: object) -> object:
    """Recursively build C data, retaining nested arrays through ctypes ownership."""
    if issubclass(kind, ct.Structure):
        if not isinstance(value, Mapping):
            message = "C structures require a mapping"
            raise TypeError(message)
        values = dict(value)
        fields = []
        for name, member, *_ in kind._fields_:
            if name.endswith("_len"):
                fields.append(len(values.get(name[:-4], ())))
            elif any(field[0] == name + "_len" for field in kind._fields_):
                items = values.get(name, ())
                element = vars(member)["_type_"]
                fields.append((element * len(items))(*(build(element, item) for item in items)))
            else:
                fields.append(build(member, values[name]))
        return kind(*fields)
    return value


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
    if args and args[-1][0] == "detail"
]


RESULTS = {
    kind.__name__: make_dataclass(
        kind.__name__,
        [(field, object) for field, *_ in kind._fields_],
        frozen=True,
    )
    for kind in {ctype(args[-2][1])._type_ for _, _, args in FUNCTIONS}
    if issubclass(kind, ct.Structure)
}


def result_of(out: object) -> object:
    """Copy nested C outputs to immutable Python values."""
    if isinstance(out, ct.Structure):
        return RESULTS[type(out).__name__](
            *(result_of(getattr(out, field)) for field, *_ in out._fields_)
        )
    return out


def factory(name: str, parameters: list, args: Sequence[Sequence[str]]) -> object:
    """Make one checked wrapper with its public C-order signature."""
    signature = Signature(
        [Parameter(field, Parameter.POSITIONAL_OR_KEYWORD) for field, _ in parameters]
    )
    native = ct.CFUNCTYPE(ct.c_int32, *(ctype(kind) for _, kind in args))(
        ("rm_helmholtz_" + name, LIB)
    )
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
                    inputs.append(ct.POINTER(member)(build(member, value)))
            else:
                inputs.append(build(ctype(kind), value))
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
