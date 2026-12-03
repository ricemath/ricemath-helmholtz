"""Print the same lines as capi/examples/example.c, through the ctypes package."""

import sys

import ricemath_helmholtz as helm

# Made-up fluid 1 from tests/fixtures/cases.tsv; no real-fluid data.
FLUID = {
    "t_red": 400.0,
    "rho_red": 5000.0,
    "r": 8.314462661743164,
    "molar_mass": 0.05000000074505806,
    "t_crit": 404.45330810546875,
    "p_crit": 5036424.5,
    "rho_crit": 5178.60400390625,
    "rho_max": 30000.0,
    "ideal": {
        "a1": -3.0,
        "a2": 4.5,
        "c": 2.5,
        "power": [{"n": 0, "t": 0}],
        "planck": [
            {"v": 1.2000000476837158, "theta": 1.7999999523162842},
            {"v": 0.6000000238418579, "theta": 4.699999809265137},
        ],
    },
    "residual": {
        "power": [
            {"n": n, "d": d, "t": t, "l": ell, "gamma": gamma}
            for n, d, t, ell, gamma in (
                (0.3499999940395355, 1, 0.25, 0, 0.0),
                (-1.7300000190734863, 1, 1.5, 0, 0.0),
                (0.47999998927116394, 2, 1.0, 0, 0.0),
                (-0.09929999709129333, 3, 0.0, 0, 0.0),
                (0.0010000000474974513, 8, 0.0, 0, 0.0),
                (-0.03999999910593033, 2, 2.0, 1, 1.0),
                (0.014999999664723873, 3, 3.0, 2, 1.0),
                (-0.0020000000949949026, 1, 4.0, 3, 1.2999999523162842),
            )
        ],
        "gauss": [],
        "nonanalytic": [],
    },
}


def main() -> None:
    """Run the six calls of the C example and the failing call."""
    out = sys.stdout.write
    state = helm.state(FLUID, 202.22665405273438, 0.5178604125976562)
    out(
        f"state p={state.p:.15g} h={state.h:.15g} s={state.s:.15g} "
        f"cp={state.cp:.15g} w={state.w:.15g}\n"
    )
    vapor = helm.density_pt(FLUID, 156325.375, 283.1173095703125, helm.Phase.VAPOR)
    out(f"density vapor={vapor:.15g}\n")
    liquid = helm.density_pt(FLUID, 156325.375, 283.1173095703125, helm.Phase.LIQUID)
    out(f"density liquid={liquid:.15g}\n")
    sat = helm.saturation_t(FLUID, 202.22665405273438, 10859.751953125, 12.384559631347656)
    out(
        f"saturation p={sat.p:.15g} rho_l={sat.rho_l:.15g} rho_v={sat.rho_v:.15g} "
        f"iterations={sat.iterations}\n"
    )
    flash = helm.flash_pt(FLUID, 260542.28125, 283.1173095703125)
    out(f"flash phase={flash.phase} rho={flash.rho:.15g}\n")
    out(f"virial_b={helm.virial_b(FLUID, 200):.15g}\n")
    try:
        helm.state(FLUID, 202.22665405273438, -1)
    except helm.HelmholtzError as error:
        out(
            f"error code={error.status} kind={error.kind} name={error.kind_name} "
            f"position={error.position} field={error.name} reason={error.reason}\n"
        )


main()
