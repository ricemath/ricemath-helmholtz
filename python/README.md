# pyrmathhelmholtz

Python bindings to the `ricemath-helmholtz` Rust crate: Helmholtz-energy equations of state through the
crate's C library, loaded with `ctypes`. Every result has the bits of the Rust result.

```sh
pip install pyrmathhelmholtz
```

```python
import pyrmathhelmholtz
```

The wheel holds the C library in `pyrmathhelmholtz/_lib/`. Set `RICEMATH_HELMHOLTZ_LIB` to the full path of
the shared library to load another build. Documentation: `docs/python.md` of the repository.
Release 0.1 ships no fluid data.
