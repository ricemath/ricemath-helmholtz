"""Typed C failures with caller-owned detail fields."""

from typing import TYPE_CHECKING, Protocol, cast

from ._native import LIB


class _ErrorDetail(Protocol):
    """Fields read from a caller-owned C error detail structure."""

    field: bytes
    reason: bytes
    set: int
    expected: int
    found: int
    index: int
    expected_value: float
    found_value: float


class HelmholtzError(Exception):
    """A C failure, including only the numeric fields marked present."""

    if TYPE_CHECKING:
        # Declared only for the type checker: a runtime class annotation would make
        # __annotations__ differ from the pyo3 class, which has none.
        status: int
        kind_name: str
        name: str
        reason: str
        expected: int
        found: int
        index: int
        expected_value: float
        found_value: float

    def __init__(self, status: int, detail: _ErrorDetail) -> None:
        """Copy the detail of this call before its storage is released."""
        self.status = status
        self.kind: int = status & 255
        self.kind_name = LIB.rm_helmholtz_error_kind_name(status).decode()
        self.name = detail.field.decode()
        self.reason = detail.reason.decode()
        self.position: int | None = (status >> 8) - 1 if status >= 256 else None
        if detail.set & (1 << 0):
            self.expected = detail.expected
        if detail.set & (1 << 1):
            self.found = detail.found
        if detail.set & (1 << 2):
            self.index = detail.index
        if detail.set & (1 << 3):
            self.expected_value = detail.expected_value
        if detail.set & (1 << 4):
            self.found_value = detail.found_value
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


def check(code: int, detail: object) -> None:
    """Raise the exception corresponding to this call's status."""
    if code:
        # The dynamic ctypes layout is verified from the C header in `_native`.
        error_detail = cast("_ErrorDetail", detail)
        raise ERRORS[code & 255 if 0 < (code & 255) < len(ERRORS) else 6](code, error_detail)
