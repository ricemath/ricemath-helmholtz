# Milestone HELM-MS-RELEASE-f9b73e17: Release: the next version

- HELM-NPM-PACKAGE-AND-TRUSTED-PUBLISH-JOB | npm package @ricemath/helmholtz: ship the .wasm, load() with no argument, npm publish job (trusted publishing) | 2d4823f685fc33b6f8ee08e539865d97dae050a4
- HELM-PYTHON-PYO3-PYRMATHHELMHOLTZ | Python pyrmathhelmholtz by pyo3: a compiled module with the same names as the ctypes package, inside the same wheel | none (closed without a recorded merge)
  - HELM-PYTHON-PYO3-PYRMATHHELMHOLTZ-1 | pyo3 package python/pyo3 with module pyrmathhelmholtz._native_pyo3 and its exception classes | 37247070899036b86e307c247a2ddb16d4d30473
    - HELM-PYTHON-WHEEL-PYRMATHHELMHOLTZ | Python wheel pyrmathhelmholtz: the Rust C library inside a platform wheel, import package pyrmathhelmholtz, gate step, wheel workflow | 9966b696027d249668c89f802b160e6ee7ac7b89
  - HELM-PYTHON-PYO3-PYRMATHHELMHOLTZ-2 | pyo3 module: every public function of the ctypes package with the same names, parameters and defaults | 6b01b5e597447f4f9bb4fd7da2639f2311d27d1e
  - HELM-PYTHON-PYO3-PYRMATHHELMHOLTZ-3 | pyo3 replay, maturin wheel switch, wheels workflow and docs/python.md | 3f553cd4ab632ec4918b2e9416070d7ad9bbe3d9
