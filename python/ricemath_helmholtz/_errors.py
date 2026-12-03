"""Typed C failures with caller-owned detail fields."""

from ._native import LIB


class HelmholtzError(Exception):
    """A C failure, including only the numeric fields marked present."""

    expected: int
    found: int
    index: int
    expected_value: float
    found_value: float

    def __init__(self, status: int, detail: object) -> None:
        """Copy the detail of this call before its storage is released."""
        self.status = status
        self.kind = status & 255
        self.kind_name = LIB.rm_helmholtz_error_kind_name(status).decode()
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


def check(code: int, detail: object) -> None:
    """Raise the exception corresponding to this call's status."""
    if code:
        raise ERRORS[code & 255 if 0 < (code & 255) < len(ERRORS) else 6](code, detail)
