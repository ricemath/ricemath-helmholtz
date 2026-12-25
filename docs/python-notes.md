# pyrmathhelmholtz: notes for Python users

## Number types

The standard functions take Python floats and integers.
They calculate in double precision (f64).
The functions with the suffix `_f32` calculate in single precision (f32).
Their results are Python floats.

```python
import pyrmathhelmholtz as helm

terms = [{"n": 0.5, "d": 1, "t": 1.0, "l": 0, "gamma": 0.0}]
print(helm.power_terms(terms, 0.8, 1.2).a)
print(helm.power_terms(terms, 1, 1).a)
print(helm.power_terms_f32(terms, 0.8, 1.2).a)
```

## Fluids and terms

A fluid is a mapping.
A list of terms is a sequence of mappings.
A sequence is a list, a tuple or any object with a length that you can iterate.
A coefficient array holds at most 64 terms.
An item that is not a mapping raises `TypeError`.
A missing field of a term raises `KeyError`.

```python
import pyrmathhelmholtz as helm

print(helm.alphar({}, 0.8, 1.2).a)
try:
    helm.power_terms([1], 0.8, 1.2)
except TypeError as error:
    print(error)
```

## Results

A result that has fields is a frozen dataclass with the field names of the C library.
A nested result is a nested dataclass.
A scalar result is a Python `float`.
You cannot change a result.

```python
import dataclasses
import pyrmathhelmholtz as helm

terms = [{"n": 0.5, "d": 1, "t": 1.0, "l": 0, "gamma": 0.0}]
out = helm.power_terms(terms, 0.8, 1.2)
print([field.name for field in dataclasses.fields(out)])
try:
    out.a = 1.0
except dataclasses.FrozenInstanceError:
    print("frozen")
```

## NaN and infinity

An input must be finite where the function says so.
A NaN or an infinite value raises `InvalidInputError`.
The error names the argument.

```python
import math
import pyrmathhelmholtz as helm

terms = [{"n": 0.5, "d": 1, "t": 1.0, "l": 0, "gamma": 0.0}]
for value in (math.nan, math.inf):
    try:
        helm.power_terms(terms, value, 1.2)
    except helm.InvalidInputError as error:
        print(error)
```

## Errors

A failed call raises an exception.
It does not return a status.
All classes come from `HelmholtzError`.

| Class | Also a | C status kind |
|---|---|---|
| `InvalidInputError` | `ValueError` | 1, `invalid_input` |
| `NoValueError` | `ArithmeticError` | 2, `no_value` |
| `NoConvergenceError` | `ArithmeticError` | 3, `no_convergence` |
| `NullPointerError` | `ValueError` | 4, `null_pointer` |
| `PanicError` | `ArithmeticError` | 5, `panic` |
| `UnknownError` | none | 6 and other kinds |

`LibraryNotFoundError` is an `OSError`.
It is raised at import when the C library cannot be loaded.
An invalid input in the Rust core becomes `InvalidInputError`.
A `NoValue` error of the core becomes `NoValueError`.
A `NoConvergence` error of the core becomes `NoConvergenceError`.

Each `HelmholtzError` has the fields `status`, `kind`, `kind_name`, `name`, `reason` and `position`.
The low byte of `status` is the kind.
The upper part is the position of the argument, plus one.
`position` is `None` when the status has no position.
The fields `expected`, `found`, `index`, `expected_value` and `found_value` exist only when the C library sets them.

```python
import pyrmathhelmholtz as helm

terms = [{"n": 0.5, "d": 1, "t": 1.0, "l": 0, "gamma": 0.0}]
try:
    helm.power_terms(terms, 0.8, 0.0)
except helm.HelmholtzError as error:
    print(error.status, error.kind_name, error.name, error.position)
```

## Keyword arguments and defaults

Each function takes its arguments by position or by keyword.
The names and the order are the names and the order of the C function, without the output pointers.
The functions have no default values.

```python
import pyrmathhelmholtz as helm

terms = [{"n": 0.5, "d": 1, "t": 1.0, "l": 0, "gamma": 0.0}]
print(helm.power_terms(terms=terms, delta=0.8, tau=1.2).a)
```

## Phase

`Phase` is an `IntEnum` with the values `LIQUID`, `VAPOR` and `STABLE`.
The function `density_pt` takes a `Phase` to select the density root.

```python
import pyrmathhelmholtz as helm

print(list(helm.Phase))
```

## Threads and the GIL

The C library has no state.
`ctypes` releases the GIL during a native call.
The compiled module releases the GIL while the core calculates.
Calls from several threads can overlap and need no lock.
The test `python/tests/test_threads.py` compares calls from eight threads with serial calls.

## Compiled module or ctypes layer

Two layers can serve a function.
The compiled module is `pyrmathhelmholtz._native_pyo3`.
The ctypes layer loads the C library.
`import pyrmathhelmholtz` uses the compiled module for each function that it has.
It uses the ctypes layer for the other functions.
It uses the ctypes layer for all functions when the compiled module is absent.
Both layers have the same names, signatures and error classes.

```python
import pyrmathhelmholtz as helm

print(helm.power_terms.__module__)
print(helm.state.__module__)
```

The attribute `__module__` of a function names the layer that serves it.
`pyrmathhelmholtz.__version__` is the version of the loaded C library.

## Differences from the Rust API

The Python functions have the names of the C functions, without the prefix `rm_helmholtz_`.
All values are in molar SI units.
A Rust function returns a `Result`.
A Python function raises an exception instead.
A fluid and its terms are Python mappings, not Rust structs.

## How the source package and the free-threaded wheels are built

The source package holds the Rust sources and no built C library; the C functions are linked into the module file and the ctypes layer loads that file as its last choice.
The free-threaded wheel is built with `--no-default-features --features free-threaded`, which declares the module with `gil_used = false` (no abi3 wheel can run on Python 3.14t).
The workflow uploads both as `extra-` artifacts, so the job `publish` does not take them.
