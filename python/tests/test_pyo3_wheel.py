"""The pyo3 module in the package and the wheel: selection, fallback, build files and docs."""

import importlib
import inspect
import re
import sys
import tomllib
from pathlib import Path
from types import ModuleType
from unittest.mock import patch

import pyrmathhelmholtz as helm
import pytest
from pyrmathhelmholtz import _errors, _functions, _mixture
from test_replay import native_module

PYTHON = Path(__file__).resolve().parents[1]
ROOT = PYTHON.parent
PLATFORMS = {
    "linux-x86_64",
    "linux-aarch64",
    "linux-i686",
    "musllinux-x86_64",
    "musllinux-aarch64",
    "macos-x86_64",
    "macos-arm64",
    "windows-x64",
    "windows-arm64",
}


def public_names(module: ModuleType) -> set[str]:
    """Return the public names of the package, without dunder names."""
    return {name for name in vars(module) if not name.startswith("_")}


def test_installed_wheel_uses_the_pyo3_module() -> None:
    """Given the installed wheel, when the package is imported, then pyo3 functions are in use."""
    native = native_module()
    assert native.__name__ == "pyrmathhelmholtz._native_pyo3"
    assert native.__file__ is not None
    assert Path(native.__file__).suffix in (".so", ".pyd")
    used = [
        name
        for name in helm.__all__
        if inspect.unwrap(getattr(helm, name)) is getattr(native, name, None)
    ]
    assert "alpha0" in used
    assert "alphar_f32" in used
    assert "reducing_gerg" in used
    assert "mixture_alpha_f32" in used
    # The pyo3 module raises the classes of the package, so one `except` catches both layers.
    with pytest.raises(helm.InvalidInputError) as caught:
        native.raise_core_error("invalid_input")
    assert caught.value.kind_name == "invalid_input"


def test_fallback_to_the_ctypes_layer() -> None:
    """Given no importable pyo3 module, when the package is imported, then ctypes is in use."""
    before = public_names(helm)
    try:
        with patch.dict(sys.modules, {"pyrmathhelmholtz._native_pyo3": None}):
            fallback = importlib.reload(helm)
            assert all(
                inspect.unwrap(getattr(fallback, name))
                is getattr(_mixture if name in _mixture.MIXTURE_FUNCTIONS else _functions, name)
                for name in helm.__all__
            )
            assert public_names(fallback) == before
            assert fallback.InvalidInputError is _errors.InvalidInputError
            with pytest.raises(fallback.InvalidInputError):
                fallback.alpha0({"a1": 0.0, "a2": 0.0, "c": 1.0}, float("nan"), 1.0)
    finally:
        importlib.reload(helm)
    assert public_names(helm) == before


def test_names_signatures_and_errors_agree() -> None:
    """Given both layers, when the public names are compared, then signatures and errors agree."""
    native = native_module()
    shared = [name for name in helm.__all__ if hasattr(native, name)]
    assert shared
    for name in shared:
        ours = inspect.signature(getattr(native, name)).parameters
        source = _mixture if name in _mixture.MIXTURE_FUNCTIONS else _functions
        theirs = inspect.signature(getattr(source, name)).parameters
        assert [(p.name, p.default) for p in ours.values()] == [
            (p.name, p.default) for p in theirs.values()
        ], name
    assert native.ERRORS == _errors.ERRORS


def test_pyproject_builds_with_maturin() -> None:
    """Given pyproject.toml, when it is read, then maturin builds the abi3 pyo3 module."""
    project = tomllib.loads((PYTHON / "pyproject.toml").read_text())
    assert project["build-system"]["build-backend"] == "maturin"
    maturin = project["tool"]["maturin"]
    assert maturin["bindings"] == "pyo3"
    assert maturin["module-name"] == "pyrmathhelmholtz._native_pyo3"
    # No features here: maturin adds them to --features, and the free-threaded build has no abi3.
    assert "features" not in maturin
    assert {"path": "pyrmathhelmholtz/_lib/*", "format": "wheel"} in maturin["include"]
    cargo = tomllib.loads((PYTHON / "pyo3" / "Cargo.toml").read_text())
    assert cargo["features"]["default"] == ["abi3"]
    assert cargo["features"]["abi3"] == ["pyo3/abi3-py311"]
    assert "free-threaded" in cargo["features"]
    assert "setuptools" not in str(project["build-system"])


def test_wheels_workflow_builds_without_publish() -> None:
    """Given wheels.yml, when it is read, then the matrix builds every platform with maturin.

    Publish happens only in job publish.
    """
    text = (ROOT / ".github" / "workflows" / "wheels.yml").read_text()
    assert "maturin" in text
    assert "cibuildwheel" not in text
    assert "secrets" not in text
    build_part, publish_part = text.split("\n  publish:\n", 1)
    publish = r"pypi-publish|maturin publish|command: publish|upload-pypi|twine"
    assert not re.search(publish, build_part, re.IGNORECASE)
    assert re.search("pypa/gh-action-pypi-publish@", publish_part)
    matrix = set(re.findall(r"\{ name: ([\w-]+),", text))
    assert matrix == PLATFORMS
    uses = re.findall(r"uses: ([\w./-]+)@(\S+)", text)
    assert uses
    assert all(re.fullmatch("[0-9a-f]{40}", pin) for _, pin in uses)


def test_docs_describe_the_compiled_module() -> None:
    """Given docs/python.md, when it is read, then it names the pyo3 module and the overhead."""
    text = (ROOT / "docs" / "python.md").read_text()
    assert "pyrmathhelmholtz._native_pyo3" in text
    assert "maturin" in text
    assert re.search(r"call overhead", text, re.IGNORECASE)
    assert re.search(r"ctypes.*pyo3|pyo3.*ctypes", text)
    assert "setup.py" not in text
