# Assistant function catalog

`functions.json` describes the 52 plain functions exported by `pyrmathhelmholtz`.
The package contains an identical `assistant.json`, readable with
`importlib.resources.files("pyrmathhelmholtz").joinpath("assistant.json")`.
The `forms` lists contain available Python variants, rather than separate search entries.
Same-name uncertain calls are described in `docs/python.md`; they have no separate Python name.

Read `docs/pages/functions.md`, `spec/`, and `docs/bibliography/` for the input domains,
solver limits, method details and citation status. A bibliography key identifies a work,
not a claim that its text was read. Existing citation gaps, including the recalled energy
forms and mixture rules, remain gaps. `definition` refers to the locally specified form or
algorithm; `derivation` refers to a derivation recorded in the method documentation.
The IAPWS work records use publication facts already present in the water specifications
and provenance record; this catalog adds no new source-reading claim.

Units are molar SI except for the water transport functions, which use mass density.
`1` means dimensionless. `mixed` denotes a record whose individual fields have the units
listed in its meaning. Output names with dots identify fields within nested records.
The examples contain made-up model coefficients from existing generated reference inputs
and binding examples, not real-fluid coefficient sets. Their results are calculated by the
package. An inactive branch of a C-backed flash record can contain zero-filled fields;
use the phase label to select the active record. Single-phase pressure/enthalpy and
pressure/entropy flashes use NaN for unavailable quality; the catalog examples choose
two-phase inputs with finite quality so every stored example is JSON data.

`questions.tsv` contains 47 user questions covering all eight groups. When a question fails,
improve the entry's summary or synonyms; keep the original question. Spreadsheet aliases
use the `HELMHOLTZ` namespace and the registered Office.js function names.

After editing descriptions or arguments, run:

```sh
PYTHONPATH=python python3 tools/check_assistant.py pyrmathhelmholtz --write
PYTHONPATH=python python3 tools/check_assistant.py pyrmathhelmholtz --self-test
PYTHONPATH=python python3 tools/check_assistant.py pyrmathhelmholtz
cargo test --offline --locked -j 2 --test docs_assistant
```

Build the C library first if needed. `RICEMATH_HELMHOLTZ_LIB` may name its path, as in the
Python gate step. `--write` evaluates every example and copies the catalog into the package.
Review the values against the function page after changing arguments. The gate also checks
the resource from an installed wheel outside the checkout's Python import path.
