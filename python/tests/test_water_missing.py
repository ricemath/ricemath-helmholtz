"""Given the C library, the water viscosity, conductivity and melting calls match the reference files."""

from pathlib import Path

import pyrmathhelmholtz as helm
import pytest
from pyrmathhelmholtz._errors import InvalidInputError

DATA = Path(__file__).resolve().parents[2] / "tests" / "data"
ICE = {"Ih": 0, "III": 1, "V": 2, "VI": 3, "VII": 4}


def rows(name: str) -> list[dict[str, str]]:
    lines = [x for x in (DATA / name).read_text().splitlines() if x and not x.startswith("#")]
    head = lines[0].split("\t")
    return [dict(zip(head, line.split("\t"), strict=False)) for line in lines[1:]]


def close(got: float, want: float, rel: float) -> None:
    assert abs(got - want) <= rel * max(abs(want), 1e-300)


def test_viscosity_rows() -> None:
    for r in rows("water_viscosity.tsv"):
        t, rho = float(r["t"]), float(r["rho"])
        if r["function"] == "water_viscosity":
            got = helm.water_viscosity(t, rho)
        else:
            got = helm.water_viscosity_enhanced(t, rho, float(r["drho_dp"]), float(r["drho_dp_ref"]))
        close(got, float(r["o"]), float(r["rel64"]))


def test_conductivity_rows() -> None:
    for r in rows("water_conductivity.tsv"):
        t, rho = float(r["t"]), float(r["rho"])
        crit = {k: float(r[k]) for k in ("cp", "cv", "viscosity", "drho_dp", "drho_dp_ref")}
        if r["function"] == "water_conductivity":
            got = helm.water_conductivity(t, rho)
        else:
            got = helm.water_conductivity_enhanced(t, rho, crit)
        close(got, float(r["o"]), float(r["rel64"]))


def test_melting_rows() -> None:
    for r in rows("water_melting.tsv"):
        if r["error"] != "-":
            continue
        if r["function"] == "melting_range":
            rng = helm.melting_range(ICE[r["ice"]])
            close((rng.lo, rng.hi)[int(r["t"])], float(r["o"]), 1e-12)
        elif r["function"] == "melting_pressure":
            close(helm.melting_pressure(ICE[r["ice"]], float(r["t"])), float(r["o"]), 1e-9)
        else:
            close(helm.sublimation_pressure(float(r["t"])), float(r["o"]), 1e-9)


def test_invalid_inputs() -> None:
    with pytest.raises(InvalidInputError):
        helm.melting_pressure(0, 250.165)
    with pytest.raises(InvalidInputError):
        helm.water_viscosity(-1.0, 998.0)
