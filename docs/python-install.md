# Install pyrmathhelmholtz

## Install from PyPI

Run this command:

```sh
pip install pyrmathhelmholtz
```

The package needs CPython 3.11 or later.
It has no runtime dependency.
The wheel has the tag `cp311-abi3`.
One wheel works with Python 3.11 and with later versions on the same platform.

## Use a virtual environment

On Linux and macOS:

```sh
python3 -m venv .venv
. .venv/bin/activate
pip install pyrmathhelmholtz
```

On Windows:

```bat
py -m venv .venv
.venv\Scripts\activate
pip install pyrmathhelmholtz
```

## Check the install

Run this code.
It uses the example of the package README.

```python
import pyrmathhelmholtz as helm

terms = [{"n": 0.5, "d": 1, "t": 1.0, "l": 0, "gamma": 0.0}]
out = helm.power_terms(terms, 0.8, 1.2)
print(f"a={out.a:.6f} a_d={out.a_d:.6f} a_t={out.a_t:.6f}")
```

It prints this line:

```text
a=0.480000 a_d=0.600000 a_t=0.400000
```

## Build from source

Use this procedure when no wheel matches your platform.
The steps are for Linux.

1. Install the Rust toolchain that `rust-toolchain.toml` names (the `stable` channel).
   The crates need Rust 1.85 or later.
2. Install `maturin` (version 1.9 or later and before 2).
3. Build the C library in the root folder of the repository:

   ```sh
   cargo build --release --locked -p ricemath-helmholtz-capi
   ```

4. Copy the C library into the package:

   ```sh
   mkdir -p python/pyrmathhelmholtz/_lib
   cp target/release/libricemath_helmholtz_capi.so python/pyrmathhelmholtz/_lib/
   ```

5. Build the wheel with the command of `tools/gate.sh`:

   ```sh
   cd python
   maturin build --release --offline --locked --compatibility linux \
     --interpreter python3 --out ../target/wheels
   ```

6. Install the wheel:

   ```sh
   pip install ../target/wheels/pyrmathhelmholtz-*.whl
   ```

The option `--offline` stops network use.
Fetch the Rust crates before you run the command.
On macOS, copy `libricemath_helmholtz_capi.dylib`.
On Windows, copy `ricemath_helmholtz_capi.dll`.

## Use your own C library

The package loads a C library through `ctypes`.
It looks in this order:

1. The file that the environment variable `RICEMATH_HELMHOLTZ_LIB` names.
2. The folder `_lib/` next to `_native.py` (an installed wheel).
3. The folder `target/release/` of the repository.

When `RICEMATH_HELMHOLTZ_LIB` is set, the package tries only that file.
Set it to the full path of a library that you built:

```sh
RICEMATH_HELMHOLTZ_LIB=target/release/libricemath_helmholtz_capi.so python3 -c "import pyrmathhelmholtz"
```

## Error when no library is found

When no library loads, `import pyrmathhelmholtz` raises `LibraryNotFoundError`.
It is a subclass of `OSError`.
The message names the value of `RICEMATH_HELMHOLTZ_LIB`, the wheel library and the repository library.
It has this form:

```text
Cannot load RICEMATH_HELMHOLTZ_LIB=None; installed wheel library: <path>; repository default: <path>
```

When a file loads with an error, the message ends with the system error in parentheses.

## Uninstall

Run this command:

```sh
pip uninstall pyrmathhelmholtz
```
