"""Parity of pyrmathhelmholtz._native_pyo3 with the ctypes package pyrmathhelmholtz.

Run by python/pyo3/tests/pyo3_parity.rs as: python3 parity.py <dir> <check>, where <dir> holds
pyrmathhelmholtz/_native_pyo3.abi3.so. The coefficients below are made up; they are no fluid data.
"""

import array
import ast
import dataclasses
import importlib
import inspect
import struct
import sys
from pathlib import Path

import pyrmathhelmholtz as c

c.__path__.append(sys.argv[1] + "/pyrmathhelmholtz")
n = importlib.import_module("pyrmathhelmholtz._native_pyo3")

STUB = Path(c.__file__).with_name("_native_pyo3.pyi")

# Public names of the ctypes package that the pyo3 module does not have yet (later rows).
PENDING = {
    base + suffix
    for base in [
        "state",
        "density_pt",
        "flash_pt",
        "saturation_t",
        "saturation_p",
        "virial_b",
        "virial_c",
        "boyle_temperature",
        "spinodal_densities",
        "saturation_p_from_ancillary",
        "critical_point",
        "saturation_t_from_ancillary",
        "saturation_t_from_spinodal",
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
        # Water and ice functions: the ctypes layer only (the pyo3 module has no copy yet).
        "water_viscosity",
        "water_viscosity_enhanced",
        "water_conductivity",
        "water_conductivity_enhanced",
        "melting_pressure",
        "melting_range",
        "sublimation_pressure",
    ]
    for suffix in ("", "_f32")
}

IDEAL = {
    "a1": 1.0,
    "a2": 2.0,
    "c": 2.5,
    "power": [{"n": 0.1, "t": -1.0}],
    "planck": [{"v": 1.0, "theta": 2.0}],
}
POWER = [
    {"n": 0.5, "d": 1, "t": 0.5, "l": 0, "gamma": 0.0},
    {"n": -0.3, "d": 2, "t": 1.5, "l": 1, "gamma": 1.0},
]
GAUSS = [{"n": 0.1, "d": 2, "t": 1.0, "eta": 1.0, "beta": 1.0, "gamma": 1.0, "epsilon": 1.0}]
NONANALYTIC = [
    {
        "n": -0.1,
        "a": 3.5,
        "b": 0.9,
        "beta": 0.3,
        "big_a": 0.7,
        "big_b": 0.3,
        "big_c": 10.0,
        "big_d": 275.0,
    }
]
PLANCK = [{"v": 1.0, "theta": 2.0}]
DOUBLE_EXP = [{"n": 0.2, "d": 1, "t": 1.0, "ld": 1, "gd": 1.0, "lt": 1, "gt": 1.0}]
ANCILLARY = [{"n": -6.0, "t": 1.0}, {"n": 1.5, "t": 1.5}]
SURFACE = [{"n": 0.06, "t": 1.26}]

# name: (valid arguments, arguments that make the C library return an error status,
#        the index of the slice argument)
CASES = {
    "alpha0": ((IDEAL, 0.5, 1.2), (IDEAL, -1.0, 1.2), None),
    "alphar": (
        ({"power": POWER, "gauss": GAUSS, "nonanalytic": NONANALYTIC}, 0.5, 1.2),
        ({"power": POWER}, -1.0, 1.2),
        None,
    ),
    "power_terms": ((POWER, 0.5, 1.2), (POWER, -1.0, 1.2), 0),
    "gauss_terms": ((GAUSS, 0.5, 1.2), (GAUSS, 0.5, -1.0), 0),
    "nonanalytic_terms": ((NONANALYTIC, 0.5, 1.2), (NONANALYTIC, -1.0, 1.2), 0),
    "sinh_cosh_terms": ((PLANCK, PLANCK, 1.1), (PLANCK, PLANCK, -1.0), 0),
    "double_exp_terms": ((DOUBLE_EXP, 0.5, 1.2), (DOUBLE_EXP, -1.0, 1.2), 0),
    "ancillary_pressure": ((ANCILLARY, 300.0, 4e6, 250.0), (ANCILLARY, 300.0, 4e6, -1.0), 0),
    "ancillary_liquid_density": (
        (ANCILLARY, 300.0, 9e3, 250.0),
        (ANCILLARY, 300.0, 9e3, -1.0),
        0,
    ),
    "ancillary_vapor_density": (
        (ANCILLARY, 300.0, 9e3, 250.0),
        (ANCILLARY, 300.0, 9e3, -1.0),
        0,
    ),
    "ancillary_pressure_dt": ((ANCILLARY, 300.0, 4e6, 250.0), (ANCILLARY, 300.0, 4e6, -1.0), 0),
    "ancillary_liquid_density_dt": (
        (ANCILLARY, 300.0, 9e3, 250.0),
        (ANCILLARY, 300.0, 9e3, -1.0),
        0,
    ),
    "ancillary_vapor_density_dt": (
        (ANCILLARY, 300.0, 9e3, 250.0),
        (ANCILLARY, 300.0, 9e3, -1.0),
        0,
    ),
    "surface_tension": ((SURFACE, 300.0, 250.0), (SURFACE, 300.0, -1.0), 0),
    "surface_tension_dt": ((SURFACE, 300.0, 250.0), (SURFACE, 300.0, -1.0), 0),
    "ancillary_temperature": (
        (ANCILLARY, 300.0, 4e6, 150.0, 1e6),
        (ANCILLARY, 300.0, 4e6, 150.0, -1.0),
        0,
    ),
}


def bits(value: object) -> object:
    """Return the bits of a float, or of each field of a result dataclass."""
    if dataclasses.is_dataclass(value):
        return tuple(bits(v) for v in dataclasses.astuple(value))
    if isinstance(value, float):
        return struct.pack("<d", value)
    return value


def outcome(function: object, args: tuple) -> tuple:
    """Return the result bits, or the class names (MRO) and status of the exception."""
    try:
        return ("ok", bits(function(*args)))
    except (c.HelmholtzError, n.HelmholtzError, TypeError, ValueError, KeyError) as error:
        names = tuple(k.__name__ for k in type(error).__mro__)
        return ("error", names, getattr(error, "kind", None))


def same(name: str, args: tuple) -> tuple:
    """Assert both layers give the same outcome; return it."""
    want = outcome(getattr(c, name), args)
    got = outcome(getattr(n, name), args)
    assert got == want, f"{name}{args!r}: pyo3 {got} != ctypes {want}"
    return got


def parameters(function: object) -> list:
    """Parameter names, kinds and defaults."""
    sig = inspect.signature(function)
    return [(p.name, p.kind, p.default) for p in sig.parameters.values()]


def check_names() -> None:
    """Every public ctypes name (less PENDING) is in the pyo3 module with the same signature."""
    names = set(c.__all__)
    assert names >= PENDING, PENDING - names
    for name in sorted(names - PENDING):
        assert name in n.__all__, f"{name} is not in the pyo3 module"
        assert parameters(getattr(n, name)) == parameters(getattr(c, name)), name
    assert not PENDING & set(n.__all__), PENDING & set(n.__all__)
    for name in ("HelmholtzError", "InvalidInputError", "NoValueError", "NoConvergenceError"):
        assert name in n.__all__, name


def check_errors() -> None:
    """Each function raises the ctypes class for an input that the C library rejects."""
    for base, (_, bad, _) in CASES.items():
        for name in (base, base + "_f32"):
            got = same(name, bad)
            assert got[0] == "error", f"{name}{bad!r} did not fail"


def check_forms() -> None:
    """Check that the f64 and f32 forms return equal bits to the ctypes layer."""
    for base, (good, _, _) in CASES.items():
        for name in (base, base + "_f32"):
            got = same(name, good)
            assert got[0] == "ok", f"{name}{good!r}: {got}"


def with_slice(args: tuple, index: int, value: object) -> tuple:
    """Return the arguments with the slice argument replaced."""
    return (*args[:index], value, *args[index + 1 :])


def check_buffers() -> None:
    """Buffers, empty slices and more than 64 terms behave as in the ctypes layer."""
    raw = memoryview(bytes(16))
    for base, (good, _, index) in CASES.items():
        if index is None:
            continue
        for name in (base, base + "_f32"):
            for value in (
                array.array("d", [1.0, 2.0]),
                array.array("d"),
                memoryview(b""),
                raw,
                raw[::2],
                raw.cast("d"),
                [],
                (),
                tuple(good[index]),
                list(good[index]) * 33,
            ):
                same(name, with_slice(good, index, value))


def check_stubs() -> None:
    """Each public function of the module has a stub with the same parameter names."""
    tree = ast.parse(STUB.read_text())
    stubs = {
        node.name: [a.arg for a in node.args.args]
        for node in tree.body
        if isinstance(node, ast.FunctionDef)
    }
    for name in n.__all__:
        function = getattr(n, name)
        if inspect.isclass(function) or not callable(function):
            continue
        assert name in stubs, f"no stub for {name}"
        assert stubs[name] == [p[0] for p in parameters(function)], name


{
    "names": check_names,
    "errors": check_errors,
    "forms": check_forms,
    "buffers": check_buffers,
    "stubs": check_stubs,
}[sys.argv[2]]()
print("ok")
