# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| mpmath | 1.4.1 | BSD-3-Clause | documentation | the oracle (routes O and S), imported by `tools/oracle/formulas.py` |
| numpy | 2.5.5 | BSD-3-Clause | documentation | the float64 and float32 mirror of the methods (tolerance factors) and route X |
| scipy | 1.18.1 | BSD-3-Clause | documentation | route X (`optimize.brentq`, `optimize.fsolve`), called only |
| CoolProp (C++ library and its fluid JSON files) | - | code MIT; the licence and provenance of the fluid data NOT checked | not read | named by the plan row as the structure and data source; not installed, not read, not called. Its fluid files may not be copied until a row reads their licence and the papers they cite and records both here (owner decision) |
| thermo (Caleb Bell) | - | MIT | not read | not installed in the oracle environment; not read, not called |
| iapws (Python) | - | GPL-3 | never | named in the plan as GPL; never read |
| Span, R. and Wagner, W. (2003), equations of state for technical applications; Wagner, W. and Pruss, A. (2002), IAPWS-95; Span, R., Multiparameter Equations of State (2000); Akasaka, R. (2008) | as published | copyright | not read | the term forms, the derivative formulas and the saturation method as the seed author recalls them (`read: none`) |
<!-- parts -->

Values: mpmath 1.4.1, numpy 2.5.5 and scipy 1.18.1 (Python 3.14.4) are installed in the oracle environment of
the owner (`ricemath-oracles`, approved 2026-11-30). The generator calls these packages for values. Their source
code was not read.

Fluid data: release 0.1 holds no coefficient set of a real fluid. The sets in `tests/fixtures/cases.tsv` are made
up for the tests (generated from `tools/oracle/formulas.py`); their critical points are computed, not taken from
a source.

The Rust code is written new from the formulas in the module docs and the specs. No upstream code is ported.

Statement: the authors did not read, translate or run the source or tests of CoolProp, thermo, iapws, REFPROP,
TREND or of any GPL or LGPL library while writing this repository, did not read the books and papers above, and
copied no fluid data. Nothing was downloaded.

Microsoft Excel C API reference (public documentation on Microsoft Learn): used for interoperability facts only (function numbers, type codes, structure layouts, calling conventions); no documentation text, SDK header (xlcall.h) or sample code is copied; the Excel XLL SDK files are not used. Owner-approved 2026-12-04.
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/docs/ci-template.md | 2026-12-22 | fd27fba2d1f377fa133f9e04ce338f3efc3375f7e29fa2ee2d6e354e838ae625 | docs/sources/ci-template/ci-template.md |
| https://iapws.org/documents/release/MeltSub.download | 2026-12-22 | 706b17a9c646979aa77c589db145a6a707e7b19527aefbdb70dc230898cfc839 | docs/sources/iapws-r14-08-melting.pdf |
| https://iapws.org/documents/release/viscosity.download | 2026-12-22 | 6e89cafb61618f38aeca88a5740181948db7300d2b4beafbb4228bb164657bef | docs/sources/iapws-r12-08-viscosity.pdf |
| https://iapws.org/documents/release/ThCond.download | 2026-12-22 | 08e0e6114fa2a4d66dd642b3c127acea541c5b09d73abc4a8c5260c2bbeb2f78 | docs/sources/iapws-r15-11-conductivity.pdf |

## Ordinary-water transport releases (permission checked directly, 2026-12-22)

Attribution: International Association for the Properties of Water and Steam (IAPWS).
Both cover pages permit publication in whole or in part in all countries with attribution.
Only mathematical formulas and numerical coefficients are used; no library code is used.

| Title | Address | Read date | SHA256 | Terms | Used |
|---|---|---|---|---|---|
| Release on the IAPWS Formulation 2008 for the Viscosity of Ordinary Water Substance (R12-08) | https://iapws.org/documents/release/viscosity.download | 2026-12-22 | 6e89cafb61618f38aeca88a5740181948db7300d2b4beafbb4228bb164657bef | publication permitted with IAPWS attribution, cover page | equations (1)-(8), (10)-(12), (14)-(21a), tables 1-5; read: direct |
| Release on the IAPWS Formulation 2011 for the Thermal Conductivity of Ordinary Water Substance (R15-11) | https://iapws.org/documents/release/ThCond.download | 2026-12-22 | 08e0e6114fa2a4d66dd642b3c127acea541c5b09d73abc4a8c5260c2bbeb2f78 | publication permitted with IAPWS attribution, cover page | equations (1)-(24), tables 1-5; read: direct |

The PDFs were supplied as task inputs and are excluded from the Cargo package by its explicit include list.
The earlier statement about no downloaded sources describes the release 0.1 seed; these two releases are
now readable sources for ordinary-water transport only, not a water equation-of-state coefficient set.
