"""Generate melting and sublimation pressure references of water (IAPWS R14-08(2011)).

The equations are Eq. (1) to (6) of the release, read directly from
docs/sources/iapws-r14-08-melting.pdf; mpmath at 50 digits evaluates them. The generator
shares no code with the crate and asserts the program-verification values of Table 3.
"""

import argparse
import importlib
import pathlib
import sys

mp = importlib.import_module("mpmath")
OUT = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data"
EPS64, EPS32 = 2.0**-52, 2.0**-23

# ice: (T*, p* in Pa, range lo, range hi, kind, terms (a, b)); kind "pi" is
# pi = 1 + sum a (1 - theta^b); kind "ln" is ln pi = sum a (1 - theta^b).
MELT = {
    "Ih": (
        "273.16",
        "611.657",
        "251.165",
        "273.16",
        "pi",
        (
            ("0.119539337e7", "3"),
            ("0.808183159e5", "25.75"),
            ("0.333826860e4", "103.75"),
        ),
    ),
    "III": ("251.165", "208.566e6", "251.165", "256.164", "pi", (("-0.299948", "60"),)),
    "V": ("256.164", "350.1e6", "256.164", "273.31", "pi", (("-1.18721", "8"),)),
    "VI": ("273.31", "632.4e6", "273.31", "355", "pi", (("-1.07476", "4.6"),)),
    "VII": (
        "355",
        "2216e6",
        "355",
        "715",
        "ln",
        (("1.73683", "-1"), ("-0.0544606", "5"), ("0.806106e-7", "22")),
    ),
}
SUBL = (
    ("-0.212144006e2", "0.333333333e-2"),
    ("0.273203819e2", "0.120666667e1"),
    ("-0.610598130e1", "0.170333333e1"),
)
# Table 3: ice, T/K, p/MPa
TABLE3 = (
    ("Ih", 260.0, 138.268),
    ("III", 254.0, 268.685),
    ("V", 265.0, 479.640),
    ("VI", 320.0, 1356.76),
    ("VII", 550.0, 6308.71),
)
TABLE3_SUBL = (230.0, 8.94735e-6)
POINTS = 6


def melting(ice: str, t: float) -> tuple:
    """Return the reference pressure in Pa and the condition-based amplification."""
    ts, ps, _lo, _hi, kind, terms = MELT[ice]
    theta = mp.mpf(t) / mp.mpf(ts)
    parts = [(mp.mpf(a), mp.mpf(b)) for a, b in terms]
    amp = sum(abs(a) * (1 + abs(b)) * max(mp.mpf(1), theta**b) for a, b in parts)
    if kind == "pi":
        pi = 1 + sum(a * (1 - theta**b) for a, b in parts)
        return pi * mp.mpf(ps), amp / pi
    return mp.exp(sum(a * (1 - theta**b) for a, b in parts)) * mp.mpf(ps), amp


def sublimation(t: float) -> tuple:
    """Return the reference sublimation pressure in Pa and the amplification."""
    theta = mp.mpf(t) / mp.mpf("273.16")
    parts = [(mp.mpf(a), mp.mpf(b)) for a, b in SUBL]
    s = sum(a * theta**b for a, b in parts) / theta
    return mp.exp(s) * mp.mpf("611.657"), 1 + sum(
        abs(a) * theta**b for a, b in parts
    ) / theta


def tolerance(amp: object, eps: float) -> float:
    """A relative bound: 32 eps times the amplification."""
    return float(32 * eps * (1 + amp))


def main() -> None:
    """Write the table."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    mp.mp.dps = 50
    for ice, t, mpa in TABLE3:
        assert abs(melting(ice, t)[0] / 1e6 / mpa - 1) <= 1e-5, ice
    assert abs(sublimation(TABLE3_SUBL[0])[0] / 1e6 / TABLE3_SUBL[1] - 1) <= 1e-5
    rows = []
    for ice, (_ts, _ps, lo, hi, _kind, _terms) in MELT.items():
        rows.append(["melting_range", ice, "0", "-", f"{float(lo):.17g}", "0", "0"])
        rows.append(["melting_range", ice, "1", "-", f"{float(hi):.17g}", "0", "0"])
        for k in range(POINTS):
            t = float(lo) + (float(hi) - float(lo)) * k / (POINTS - 1)
            value, amp = melting(ice, t)
            rows.append(
                [
                    "melting_pressure",
                    ice,
                    f"{t:.17g}",
                    "-",
                    mp.nstr(value, 25),
                    f"{tolerance(amp, EPS64):.3g}",
                    f"{tolerance(amp, EPS32):.3g}",
                ]
            )
        for t, error in (
            (float(lo) - 1.0, "InvalidInput:t"),
            (float(hi) + 1.0, "InvalidInput:t"),
            (float("nan"), "InvalidInput:t"),
            (float("inf"), "InvalidInput:t"),
        ):
            rows.append(["melting_pressure", ice, f"{t:.17g}", error, "-", "-", "-"])
    for k in range(POINTS + 4):
        t = 50.0 + (273.16 - 50.0) * k / (POINTS + 3)
        value, amp = sublimation(t)
        rows.append(
            [
                "sublimation_pressure",
                "-",
                f"{t:.17g}",
                "-",
                mp.nstr(value, 25),
                f"{tolerance(amp, EPS64):.3g}",
                f"{tolerance(amp, EPS32):.3g}",
            ]
        )
    for t in (49.0, 274.0, float("nan"), float("-inf")):
        rows.append(
            ["sublimation_pressure", "-", f"{t:.17g}", "InvalidInput:t", "-", "-", "-"]
        )
    header = (
        f"# generator: gen_water_melting.py 1.0; date {args.date}; "
        f"python {sys.version.split()[0]}; mpmath {mp.__version__}\n"
        "# O mpmath 50 digits, Eq. (1) to (6) of IAPWS R14-08(2011); Table 3 values asserted; "
        "tol = 32 eps (1 + amplification), relative\n"
        "# melting_range rows: t is the output index 0 lo, 1 hi; o is the temperature in K; "
        "pressures in Pa\n"
        "function\tice\tt\terror\to\ttol64\ttol32\n"
    )
    body = "".join("\t".join(r) + "\n" for r in rows)
    (OUT / "water_melting.tsv").write_text(header + body, encoding="utf-8")


if __name__ == "__main__":
    main()
