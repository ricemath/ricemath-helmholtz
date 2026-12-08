# pyrmathhelmholtz wheels

## Wheels that the workflow builds

The workflow `.github/workflows/wheels.yml` builds one wheel on each platform below.
It uses `PyO3/maturin-action`.
Each wheel is an abi3 wheel for Python 3.11 and later.
The Python tag is `cp311` and the ABI tag is `abi3`.

| Operating system | CPU | Runner | Wheel platform tag |
|---|---|---|---|
| Linux | x86_64 | `ubuntu-24.04` | `manylinux_2_28_x86_64` |
| Linux | aarch64 | `ubuntu-24.04-arm` | `manylinux_2_28_aarch64` |
| macOS | x86_64 | `macos-15-intel` | `macosx_11_0_x86_64` |
| macOS | arm64 | `macos-15` | `macosx_11_0_arm64` |
| Windows | AMD64 | `windows-2022` | `win_amd64` |

The workflow sets `manylinux` to `2_28` on Linux, so the Linux wheels need glibc 2.28 or later.
It sets `MACOSX_DEPLOYMENT_TARGET` to `11.0`, so the macOS wheels need macOS 11.0 or later.
The workflow builds no musllinux wheel.
A wheel with `py3-none` tags is not built.

## What is inside a wheel

- The compiled pyo3 module `pyrmathhelmholtz/_native_pyo3.abi3.so` on Linux and macOS (a `.pyd` file on Windows).
- The C library of `capi/` in `pyrmathhelmholtz/_lib/`.
- The ctypes layer: `_native.py`, `_functions.py` and `_errors.py`.
- `__init__.py` and the stub files `__init__.pyi` and `_native_pyo3.pyi`.
- The marker file `py.typed`.
- The files `LICENSE-MIT` and `LICENSE-APACHE` and a software bill of materials for the pyo3 module.

`import pyrmathhelmholtz` takes each function that the compiled module has from that module.
It takes the other functions from the ctypes layer.
It takes all functions from the ctypes layer when the compiled module cannot be imported.
To see which layer is in use, read [python-notes.md](python-notes.md).

## Dependencies

The package has no runtime dependency.
The `dependencies` list in `python/pyproject.toml` is empty.
The build needs `maturin` 1.9 or later and before 2.

## Source distribution

No workflow step builds a source distribution.
To build from source, see [python-install.md](python-install.md).

## How the workflow runs

The workflow starts on a tag that begins with `v` and on a manual start.
Each job builds the C library and the wheel.
Then it installs the wheel and removes the copy of the C library in the checkout.
It runs `python/tests/test_replay.py` and `python/tests/test_pyo3_wheel.py` against the installed wheel.
The workflow keeps the wheels as workflow artifacts.
It has no upload step and uses no secret.
