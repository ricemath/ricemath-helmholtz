"""Behavior checks for the ctypes package."""

import ricemath_helmholtz as helm


def test_version() -> None:
    """Given the binding, its C version is available."""
    assert helm.__version__
