# Worker notes HELM-VAPORIZATION-ENTHALPY-CLAPEYRON (demand-7d637ba1)
- Plan: fix check_specs failure (spec fixture path ../data/vaporization.tsv), write tests/vaporization.rs, src/saturation.rs vaporization(), regenerate data via gen_vaporization.py, run gate.
- Gate currently fails: spec/vaporization.yaml fixture file missing; tests/data files have no rows.
