# Worker notes HELM-VAPORIZATION-ENTHALPY-CLAPEYRON (demand-7d637ba1)
- Plan: fix check_specs failure (spec fixture path ../data/vaporization.tsv), write tests/vaporization.rs, src/saturation.rs vaporization(), regenerate data via gen_vaporization.py, run gate.
- Gate currently fails: spec/vaporization.yaml fixture file missing; tests/data files have no rows.
- Generator fixed (function column, error rows, route S central diff); data regenerated (3 rows per ratio x8 x2 + 2 error rows per fluid). Test rewritten; next: spec fixture line, run cargo test.
