"""Standard-library ctypes bindings for the Helmholtz C library."""

from . import _errors, _functions
from ._native import LIB
from ._native import LibraryNotFoundError as LibraryNotFoundError

__all__ = [name for name, _, _ in _functions.FUNCTIONS]
globals().update({name: getattr(_functions, name) for name in __all__})
globals().update(
    {
        name: getattr(_errors, name)
        for name in (
            "HelmholtzError",
            "InvalidInputError",
            "NoValueError",
            "NoConvergenceError",
            "NullPointerError",
            "PanicError",
            "UnknownError",
        )
    }
)
Phase = _functions.Phase
__version__ = LIB.rm_helmholtz_version().decode()
