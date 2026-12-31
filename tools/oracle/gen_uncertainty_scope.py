"""Write docs/uncertainty-scope.md: every public function of src/, with its seams.

Run from the repository root:  python3 -I tools/oracle/gen_uncertainty_scope.py
It needs mpmath (50 digits). Function names are read from src/; the constants of the seams
are the ones in src/water_melting.rs, src/water_viscosity.rs and src/water_conductivity.rs.
"""

import re
import sys
from pathlib import Path

from mpmath import atan, diff, exp, expm1, log, mp, mpf, nstr, pi, sqrt

mp.dps = 50

OUT = Path("docs/uncertainty-scope.md")

# Not in scope: name -> reason (one group per reason).
FLUID = (
    "takes a fluid record (slices of terms) and solves an equation of state; "
    "seams depend on the caller's data"
)
ARRAYS = "takes arrays of terms or components; no single real-number input list"
BATCH = "batch function (arrays in, array out)"
HELPER = (
    "helper of a record type (constructor, sum, check, array conversion) or of the build; "
    "no physical value"
)
EXACT = "exact function: returns constants or a text, no input value"
NOT_IN = {
    "batch_kernel": EXACT,
    "force_scalar_kernel": BATCH + " switch for the SIMD kernel; returns nothing",
    "ancillary_liquid_density_batch": BATCH,
    "surface_tension_batch": BATCH,
    "zero": HELPER,
    "plus": HELPER,
    "to_array": HELPER,
    "check": HELPER,
    "gerg_terms": ARRAYS,
    "alpha0": ARRAYS,
    "sinh_cosh_terms": ARRAYS,
    "alphar": ARRAYS,
    "power_terms": ARRAYS,
    "gauss_terms": ARRAYS,
    "nonanalytic_terms": ARRAYS,
    "double_exp_terms": ARRAYS,
    "reducing_gerg": ARRAYS,
    "reducing_lj": ARRAYS,
    "mixture_alpha": ARRAYS,
    "departure": ARRAYS,
    "mixture_alpha_departure": ARRAYS,
    "critical_point": FLUID,
    "saturation_t_from_ancillary": FLUID,
    "saturation_t_from_spinodal": FLUID,
    "density_pt": FLUID,
    "spinodal_densities": FLUID,
    "flash_pt": FLUID,
    "flash_ph": FLUID,
    "flash_ps": FLUID,
    "flash_tq": FLUID,
    "flash_pq": FLUID,
    "flash_trho": FLUID,
    "vaporization": FLUID,
    "saturation_slopes": FLUID,
    "saturation_t": FLUID,
    "saturation_p": FLUID,
    "saturation_p_from_ancillary": FLUID,
    "state": FLUID,
    "state_derived": FLUID,
    "virial_b": FLUID,
    "virial_c": FLUID,
    "boyle_temperature": FLUID,
    "virial_b_dt": FLUID,
    "joule_thomson_zero_density": FLUID,
    "joule_thomson_inversion_zero_density": FLUID,
    "ancillary_temperature": ARRAYS
    + " and finds a root (callback-free, but the term array is an input)",
}
# Ancillary functions take a term array: the terms are caller constants, the real inputs
# are t and the critical values. They are in scope with respect to t.
_TERMS = "terms checked; t_crit > 0; "
_EDGE = "none: one formula; the edge t = t_crit is a domain limit"
IN_SCOPE_LIMITS = {
    "water_viscosity": ("t > 0 K finite; rho >= 0 kg/m3 finite", "none: one formula"),
    "water_conductivity": ("t > 0 K finite; rho >= 0 kg/m3 finite", "none: one formula"),
    "water_viscosity_enhanced": ("t > 0; rho >= 0; drho_dp >= 0; drho_dp_ref >= 0", "S1, S2"),
    "water_conductivity_enhanced": (
        (
            "t > 0; rho >= 0; cp > 0; cv > 0 and cv <= cp; viscosity > 0; "
            "drho_dp >= 0; drho_dp_ref >= 0"
        ),
        "S2, S3, S4",
    ),
    "melting_pressure": ("t finite and inside melting_range of the ice form", "M1 to M4"),
    "sublimation_pressure": ("50 K <= t <= 273.16 K", "none: one formula"),
    "ancillary_pressure": (
        _TERMS + "p_crit > 0; 0 < t < t_crit",
        _EDGE.replace("limit", "limit, not a seam", 1),
    ),
    "ancillary_liquid_density": (_TERMS + "rho_crit > 0; 0 < t < t_crit", _EDGE),
    "ancillary_vapor_density": (_TERMS + "rho_crit > 0; 0 < t < t_crit", _EDGE),
    "surface_tension": (_TERMS + "0 < t < t_crit", _EDGE),
    "surface_tension_dt": ("as surface_tension", "none: one formula"),
    "ancillary_pressure_dt": ("as ancillary_pressure", "none: one formula"),
    "ancillary_liquid_density_dt": ("as ancillary_liquid_density", "none: one formula"),
    "ancillary_vapor_density_dt": ("as ancillary_vapor_density", "none: one formula"),
}
# melting_range returns the constant limits: exact, so not in scope.
NOT_IN["melting_range"] = EXACT + " (returns the fixed limits of an ice form)"


def names() -> list[str]:
    """Return the sorted public function names of src/, outside test modules."""
    out = set()
    for path in sorted(Path("src").rglob("*.rs")):
        # Generated number forms inherit the plain function scope.
        if "generated" in path.parts:
            continue
        in_tests = False
        for line in path.read_text().splitlines():
            text = line.strip()
            if text.startswith("mod tests"):
                in_tests = True
            found = re.match(r"pub (?:const )?fn ([a-z0-9_]+)", text)
            if found and not in_tests:
                out.add(found.group(1))
    return sorted(out)


def const(file: str, name: str) -> mpf:
    """Read a float constant from a Rust source file."""
    text = Path(file).read_text()
    found = re.search(rf"const {name}: f64 = ([0-9_.e+-]+);", text)
    return mpf(found.group(1).replace("_", ""))


TT = const("src/water_melting.rs", "T_TRIPLE")
PT = const("src/water_melting.rs", "P_TRIPLE")


def p_ih(t: mpf) -> mpf:
    """Melting pressure of ice Ih."""
    th = t / TT
    total = 1
    for a, b in (
        (mpf("1.19539337e6"), 3),
        (mpf("8.08183159e4"), mpf("25.75")),
        (mpf("3.33826860e3"), mpf("103.75")),
    ):
        total += a * (1 - th**b)
    return total * PT


def p_iii(t: mpf) -> mpf:
    """Melting pressure of ice III."""
    return (1 - mpf("0.299948") * (1 - (t / mpf("251.165")) ** 60)) * mpf("208.566e6")


def p_v(t: mpf) -> mpf:
    """Melting pressure of ice V."""
    return (1 - mpf("1.18721") * (1 - (t / mpf("256.164")) ** 8)) * mpf("350.1e6")


def p_vi(t: mpf) -> mpf:
    """Melting pressure of ice VI."""
    return (1 - mpf("1.07476") * (1 - (t / mpf("273.31")) ** mpf("4.6"))) * mpf("632.4e6")


def p_vii(t: mpf) -> mpf:
    """Melting pressure of ice VII."""
    th = t / 355
    lp = (
        mpf("1.73683") * (1 - 1 / th)
        - mpf("5.44606e-2") * (1 - th**5)
        + mpf("8.06106e-8") * (1 - th**22)
    )
    return exp(lp) * mpf("2216e6")


def y_series(xi: mpf) -> mpf:
    """Return the series form of y(xi)."""
    a, b = xi / mpf("1.9"), xi / mpf("1.1")
    return a * b**5 / 5 * (1 - a + a * a - mpf(765) / 504 * b * b)


def y_closed(xi: mpf) -> mpf:
    """Return the closed form of y(xi)."""
    a, b = xi / mpf("1.9"), xi / mpf("1.1")
    psi = atan(b)
    s = b / sqrt(1 + b * b)
    c = 1 / sqrt(1 + b * b)
    w = sqrt(abs((a - 1) / (a + 1))) * b / (sqrt(1 + b * b) + 1)
    ell = log((1 + w) / (1 - w)) if a > 1 else 2 * atan(w)
    return (
        (3 * s - 4 * s**3) / 12
        - (2 * s * c) / (4 * a)
        + (1 - mpf("1.25") * a * a) * s / (a * a)
        - ((1 - mpf("1.5") * a * a) * psi - abs(a * a - 1) ** mpf("1.5") * ell) / (a**3)
    )


def fmt(x: mpf) -> str:
    """Format a number with 6 digits."""
    return nstr(x, 6)


def fy(xi: mpf) -> mpf:
    """Viscosity factor with the series form."""
    return exp(mpf("0.068") * y_series(xi))


def fc(xi: mpf) -> mpf:
    """Viscosity factor with the closed form."""
    return exp(mpf("0.068") * y_closed(xi))


def seams() -> tuple[list[tuple], mpf]:
    """Return the seam rows and the relative step limit."""
    rows = []
    typ = mpf("0.01")  # typical relative std_dev of the caller: 1 %
    limit = typ * mpf("0.01")  # 1 % of the std_dev, as a relative step
    pairs = [
        ("M1", "Ih / III", mpf("251.165"), p_ih, p_iii),
        ("M2", "III / V", mpf("256.164"), p_iii, p_v),
        ("M3", "V / VI", mpf("273.31"), p_v, p_vi),
        ("M4", "VI / VII", mpf(355), p_vi, p_vii),
    ]
    for sid, name, t0, left, right in pairs:
        # The seam is the shared end of two curves; each curve is evaluated at the seam.
        lv, rv = left(t0), right(t0)
        step = abs(rv - lv) / lv
        sl, sr = diff(left, t0), diff(right, t0)
        desc = f"ice curve change {name} at t = {t0} K (each curve at its own limit)"
        rows.append(
            (sid, "melting_pressure", desc, step, f"{fmt(sl)} Pa/K ; {fmt(sr)} Pa/K", step <= limit)
        )
    xi0 = mpf("0.3817016416")
    step = abs(fc(xi0) - fy(xi0)) / fy(xi0)
    desc = (
        "formula change of y(xi) at xi = 0.3817016416 nm (series below, closed form above); "
        "value factor exp(0.068 y)"
    )
    slopes = f"{fmt(diff(fy, xi0))} per nm ; {fmt(diff(fc, xi0))} per nm"
    rows.append(("S1", "water_viscosity_enhanced", desc, step, slopes, step <= limit))
    desc = (
        "clamp chi <= 0 gives xi = 0 (no enhancement); xi grows as chi^0.508 above 0, "
        "so the factor exp(0.068 y) has y ~ xi^5 and the slope at chi = 0 is 0 on both sides"
    )
    rows.append(
        (
            "S2",
            "water_viscosity_enhanced, water_conductivity_enhanced",
            desc,
            mpf(0),
            "0 ; 0 (the factor and the slope are continuous)",
            True,
        )
    )
    # S3: conductivity switch at y < 1.2e-7 (enhancement set to zero).
    y0 = mpf("1.2e-7")
    r = mpf(800) / 322
    cp, cv, mu, t = mpf(4200), mpf(4000), mpf("1e-3"), mpf(450)
    ratio = cv / cp

    def enh(y: mpf) -> mpf:
        inner = expm1(-1 / (1 / y + y * y / (3 * r * r)))
        z = 2 / (pi * y) * ((1 - ratio) * atan(y) + ratio * y + inner)
        scale = mpf("0.001") * mpf("177.8514") * r * (cp / mpf("461.51805"))
        return scale * (t / mpf("647.096")) / (mu / mpf("1e-6")) * z

    lam = mpf("0.6")  # assumed base conductivity in W/(m K) near 450 K, 800 kg/m3
    step = enh(y0) / lam
    desc = (
        "enhancement set to 0 for y < 1.2e-7 (example t = 450 K, rho = 800 kg/m3, "
        "cp = 4200, cv = 4000, mu = 1e-3 Pa s; base 0.6 W/(m K) assumed)"
    )
    slopes = f"0 ; {fmt(diff(enh, y0))} W/(m K) per unit y"
    rows.append(("S3", "water_conductivity_enhanced", desc, step, slopes, step <= limit))
    desc = (
        "rho = 0 returns the base value (xi = 0); same limit as S2 for rho -> 0 "
        "because r -> 0 scales the enhancement to 0"
    )
    rows.append(("S4", "water_conductivity_enhanced", desc, mpf(0), "0 ; 0", True))
    return rows, limit


def main() -> None:
    """Write the page."""
    found = names()
    for n in found:
        if n not in NOT_IN and n not in IN_SCOPE_LIMITS:
            sys.exit(
                f"function {n} has no row in the generator; add it to NOT_IN or IN_SCOPE_LIMITS"
            )
    rows, limit = seams()
    out = [
        "# Uncertainty scope of the public functions",
        "",
        (
            "This page lists every public function of `src/`. A function is *in "
            "scope* when it takes real numbers"
        ),
        (
            "(`f64` or `f32`) and returns a number or a small record of numbers. "
            "The others have a reason."
        ),
        (
            "It is made by `tools/oracle/gen_uncertainty_scope.py` (mpmath, 50 "
            "digits). Do not edit it by hand."
        ),
        "",
        "## Functions",
        "",
        "| function | scope | reason or input limits | seams |",
        "|---|---|---|---|",
    ]
    for n in found:
        if n in IN_SCOPE_LIMITS:
            lim, seam = IN_SCOPE_LIMITS[n]
            out.append(f"| `{n}` | in scope | {lim} | {seam} |")
        else:
            out.append(f"| `{n}` | not in scope | {NOT_IN[n]} | - |")
    out += [
        "",
        (
            "A seam is a place where the formula, a table row, a clamp or a regime "
            "changes. Rule: the result is a"
        ),
        (
            "*corner* when the step of the value is at most 1 % of the std_dev "
            "that the caller can expect, else a *jump*."
        ),
        (
            "Typical std_dev used here: 1 % of the value, so the step limit is "
            "1e-4 of the value (relative)."
        ),
        "",
        "## Seams",
        "",
        "| id | function | seam | relative step | slope left ; slope right | result |",
        "|---|---|---|---|---|---|",
    ]
    for sid, fn, desc, step, slopes, corner in rows:
        result = "corner" if corner else "jump"
        out.append(f"| {sid} | `{fn}` | {desc} | {fmt(step)} | {slopes} | {result} |")
    out += [
        "",
        (
            f"Step limit: {fmt(limit)} (relative). Seam rows M1 to M4 compare the "
            f"two curves at the shared limit."
        ),
        (
            "Functions with a fluid record are not read here; their seams (phase, "
            "regime, solver clamps) are a"
        ),
        "later row, because they depend on the fluid data of the caller.",
    ]
    OUT.write_text("\n".join(out) + "\n")


if __name__ == "__main__":
    main()
