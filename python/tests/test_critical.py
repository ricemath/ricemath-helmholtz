"""Given a made-up model (no real fluid), the critical-point and saturation-from-T calls work."""

import pyrmathhelmholtz as helm
import pytest
from pyrmathhelmholtz._errors import InvalidInputError

# Same made-up model as capi/tests/critical.rs; these are not fluid data.
POWER = [
    (0.35, 1, 0.25, 0, 0.0),
    (-1.73, 1, 1.5, 0, 0.0),
    (0.48, 2, 1.0, 0, 0.0),
    (-0.0993, 3, 0.0, 0, 0.0),
    (0.001, 8, 0.0, 0, 0.0),
    (-0.04, 2, 2.0, 1, 1.0),
    (0.015, 3, 3.0, 2, 1.0),
    (-0.002, 1, 4.0, 3, 1.3),
]
FLUID = {
    "t_red": 400.0,
    "rho_red": 5000.0,
    "r": 8.314_462_618,
    "molar_mass": 0.05,
    "t_crit": 404.453_3,
    "p_crit": 5_036_424.5,
    "rho_crit": 5178.604,
    "rho_max": 30000.0,
    "ideal": {
        "a1": 0.0,
        "a2": 0.0,
        "c": 0.0,
        "power": [],
        "planck": [{"v": 1.2, "theta": 1.8}, {"v": 0.6, "theta": 4.7}],
    },
    "residual": {
        "power": [
            {"n": n, "d": d, "t": t, "l": ell, "gamma": gamma} for n, d, t, ell, gamma in POWER
        ],
        "gauss": [],
        "nonanalytic": [],
    },
}
LIQUID = [{"n": 1.2, "t": 0.35}]
VAPOR = [{"n": -6.0, "t": 0.4}]
T_SAT = 242.671_981_811_523_44


def test_critical_point_is_a_stationary_inflection() -> None:
    """Given a start, when critical_point runs, then dp/drho is near zero at its result."""
    got = helm.critical_point(FLUID, 400.0, 5000.0)
    assert got.iterations > 0
    # The state call refuses the exact point (dp/drho = 0), so test next to it: the isotherm
    # is flat there, and the pressure moves by far less than the density does.
    for scale in (0.99, 1.01):
        near = helm.state(FLUID, got.t, got.rho * scale)
        assert near.p == pytest.approx(got.p, rel=1e-3)
        assert near.dp_drho > 0


def test_saturation_t_from_spinodal_is_in_equilibrium() -> None:
    """Given no start, when the spinodal solve runs, then the phases have equal p and g."""
    got = helm.saturation_t_from_spinodal(FLUID, T_SAT)
    liquid, vapor = (helm.state(FLUID, T_SAT, rho) for rho in (got.rho_l, got.rho_v))
    assert got.rho_l > got.rho_v > 0
    assert liquid.p == pytest.approx(got.p, rel=1e-8)
    assert vapor.p == pytest.approx(got.p, rel=1e-8)
    assert liquid.g == pytest.approx(vapor.g, rel=1e-8, abs=1e-6)


def test_saturation_t_from_ancillary_agrees_with_spinodal() -> None:
    """Given fits, when the ancillary solve runs, then it finds the same state."""
    want = helm.saturation_t_from_spinodal(FLUID, T_SAT)
    got = helm.saturation_t_from_ancillary(FLUID, LIQUID, VAPOR, T_SAT)
    assert got.p == pytest.approx(want.p, rel=1e-8)
    assert got.rho_l == pytest.approx(want.rho_l, rel=1e-8)
    assert got.rho_v == pytest.approx(want.rho_v, rel=1e-8)


def test_single_precision_forms_follow_double() -> None:
    """Given the same inputs, when the f32 forms run, then they agree with f64 to f32 accuracy."""
    want = helm.critical_point(FLUID, 400.0, 5000.0)
    got = helm.critical_point_f32(FLUID, 400.0, 5000.0)
    assert got.t == pytest.approx(want.t, rel=1e-3)
    assert got.rho == pytest.approx(want.rho, rel=1e-3)
    ref = helm.saturation_t_from_spinodal(FLUID, T_SAT)
    sat = helm.saturation_t_from_spinodal_f32(FLUID, T_SAT)
    assert sat.p == pytest.approx(ref.p, rel=1e-2)
    anc = helm.saturation_t_from_ancillary_f32(FLUID, LIQUID, VAPOR, T_SAT)
    assert anc.rho_l == pytest.approx(ref.rho_l, rel=1e-2)


def test_bad_input_raises() -> None:
    """Given a negative temperature, when called, then InvalidInputError is raised."""
    with pytest.raises(InvalidInputError):
        helm.saturation_t_from_spinodal(FLUID, -1.0)
