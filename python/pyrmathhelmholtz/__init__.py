"""Helmholtz-energy equations of state: the pyo3 module, else the ctypes layer over C."""

import importlib
from itertools import chain
from types import ModuleType

from . import _errors, _functions, _mixture, _uncertain
from ._native import LIB
from ._native import LibraryNotFoundError as LibraryNotFoundError
from ._number_forms_data import _install as _install_number_forms
from ._uncertain import NearLimitWarning as NearLimitWarning

_ERROR_NAMES = (
    "HelmholtzError",
    "InvalidInputError",
    "NoValueError",
    "NoConvergenceError",
    "NullPointerError",
    "PanicError",
    "UnknownError",
)


def _load_native() -> ModuleType | None:
    """Return the compiled pyo3 module of the wheel, or None when it is not importable."""
    try:
        native = importlib.import_module("._native_pyo3", __name__)
    except ImportError:
        return None
    # One class tree for both layers: the pyo3 module raises the classes of `_errors`.
    for error_name in ("ERRORS", *_ERROR_NAMES):
        setattr(native, error_name, getattr(_errors, error_name))
    return native


_NATIVE = _load_native()
_CORE_NAMES = [name for name, _, _ in _functions.FUNCTIONS]
__all__ = list(chain.from_iterable((_CORE_NAMES, _mixture.MIXTURE_FUNCTIONS)))
# Each function comes from the pyo3 module when it has the name, else from the ctypes layer.
_SOURCES = {
    name: _NATIVE if _NATIVE is not None and hasattr(_NATIVE, name) else _functions
    for name in _CORE_NAMES
}
globals().update({name: getattr(source, name) for name, source in _SOURCES.items()})
globals().update({name: getattr(_errors, name) for name in _ERROR_NAMES})
# The same-name uncertain call: a plain-number call goes straight to the function above.
globals().update({name: _uncertain.wrap(name, globals()[name]) for name in _uncertain.NAMES})
# Mixture and departure functions: the pyo3 module when it has the name, else the ctypes layer.
for _name in _mixture.MIXTURE_FUNCTIONS:
    _source = _NATIVE if _NATIVE is not None and hasattr(_NATIVE, _name) else _mixture
    globals()[_name] = getattr(_source, _name)
Phase = _functions.Phase
__version__ = LIB.rm_helmholtz_version().decode()

_install_number_forms(globals())
