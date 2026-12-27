"""Typed failures of pyrmathhelmholtz._native_pyo3, as the classes of pyrmathhelmholtz._errors."""

from typing import TYPE_CHECKING

KIND_NAMES = (
    "ok",
    "invalid_input",
    "no_value",
    "no_convergence",
    "null_pointer",
    "panic",
    "unknown_error",
)


def kind_name(status: int) -> str:
    """Return the name of the error kind, as rm_helmholtz_error_kind_name of the C library."""
    kind = status & 255
    return KIND_NAMES[kind] if kind < len(KIND_NAMES) else "unknown"


class HelmholtzError(Exception):
    """A C failure, including only the numeric fields marked present."""

    if TYPE_CHECKING:
        # Declared only for the type checker: a runtime class annotation would make
        # __annotations__ differ from the ctypes class of pyrmathhelmholtz._errors.
        expected: int
        found: int
        index: int

    def __init__(self, status: int, detail: object) -> None:
        """Copy the detail of this call before its storage is released."""
        self.status = status
        self.kind = status & 255
        self.kind_name = kind_name(status)
        self.name = detail.field.decode()
        self.reason = detail.reason.decode()
        self.position = (status >> 8) - 1 if status >= 256 else None
        for bit, name in enumerate(("expected", "found", "index", "expected_value", "found_value")):
            if detail.set & (1 << bit):
                setattr(self, name, getattr(detail, name))
        super().__init__(f"{self.kind_name}: {self.name}: {self.reason}")


class InvalidInputError(HelmholtzError, ValueError):
    """An input violates the C or core domain."""


class NoValueError(HelmholtzError, ArithmeticError):
    """No finite admissible result exists."""


class NoConvergenceError(HelmholtzError, ArithmeticError):
    """The numerical solver did not converge."""


class NullPointerError(HelmholtzError, ValueError):
    """A required pointer is null."""


class PanicError(HelmholtzError, ArithmeticError):
    """The C boundary caught a Rust panic."""


class UnknownError(HelmholtzError):
    """The C boundary returned an unknown error kind."""


ERRORS = (
    HelmholtzError,
    InvalidInputError,
    NoValueError,
    NoConvergenceError,
    NullPointerError,
    PanicError,
    UnknownError,
)
