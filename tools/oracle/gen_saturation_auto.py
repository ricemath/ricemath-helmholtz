"""Generate ancillary saturation starts, independent roots and measured mirror bounds."""

from __future__ import annotations

import argparse
import pathlib
import runpy
import sys
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from mirror import Mirror

import numpy as np

HERE = pathlib.Path(__file__).resolve().parent
BASE = runpy.run_path(str(HERE / "gen_vaporization.py"))
mp, scipy, fmt = BASE["mp"], BASE["scipy"], BASE["fmt"]
F, X, M = BASE["F"], BASE["X"], BASE["load"]("mirror")
OUT = HERE.parent.parent / "tests" / "data"
COLUMNS = "function\tfluid\tt_ratio\tp\tt_min\tliquid_factor\tout\terror\to\tscale\tk\tx\n"


def invert(m: Mirror, fl: dict, p: np.floating, low: object) -> np.floating:
    """Mirror the bounded bisection using numpy scalars of the requested type."""
    lo, hi, pc = m.c(low), m.c(fl["t_crit"]), m.c(fl["p_crit"])
    tc = hi
    for _ in range(200):
        t = lo + (hi - lo) / m.two
        residual = np.log(m.ancillary(0, F.ancillary_set(1), tc, pc, t) / p)
        if residual == 0 or hi - lo <= m.four * m.eps * t:
            return t
        if residual < 0:
            lo = t
        else:
            hi = t
    message = "bisection exhausted"
    raise RuntimeError(message)


def reference(fl: dict, p: object, t: object, start: tuple) -> tuple:
    """Find route O roots and check pressure/Gibbs through route S mp.diff."""
    values, noise = F.saturation_p_o(fl, p, t, start)
    with mp.workdps(110):
        temp, rl, rv = values
        residual = F.saturation_s_residual(fl, temp, rl, rv)
        pressure = rv**2 * mp.diff(lambda rho: F.helmholtz_value(fl, temp, rho), rv)
        if max(abs(q) for q in (*residual, pressure / p - 1)) > mp.mpf("1e-30"):
            message = "route S saturation mismatch"
            raise RuntimeError(message)
    return values, noise


def rows_for(fl: dict, code: int, dtype: type) -> list:
    """Build exact-input rows and measure each output against its numpy mirror."""
    m = M.Mirror(dtype)
    tc, pc, rc = (fl[key] for key in ("t_crit", "p_crit", "rho_crit"))
    low = F.f32(tc * mp.mpf("0.3"))
    rows = []
    # Rescale the made-up liquid ancillary to a caller fit near the low-T root.
    anchor = F.saturation_o(fl, tc / 2)[0][1]
    raw = F.ancillary_o(1, F.ancillary_set(2), tc, rc, tc / 2)[0]
    factor = F.f32((anchor - rc) / (raw - rc))
    liquid = [(F.f32(n * factor), e) for n, e in F.ancillary_set(2)]

    for ratio in ("0.5", "0.6", "0.7", "0.8", "0.9", "0.95", "0.99"):
        t = F.f32(tc * mp.mpf(ratio))
        sat, _ = F.saturation_o(fl, t)
        p = mp.mpf(float(dtype(float(sat[0]))))
        t0 = mp.findroot(
            lambda temp, target=p: mp.log(
                F.ancillary_o(0, F.ancillary_set(1), tc, pc, temp)[0] / target
            ),
            (t, (t + tc) / 2),
        )
        with mp.workdps(110):
            if abs(F.ancillary_s(0, F.ancillary_set(1), tc, pc, t0) / p - 1) > mp.mpf("1e-30"):
                message = "route S ancillary mismatch"
                raise RuntimeError(message)
        values, noise = reference(fl, p, t, (sat[1], sat[2]))
        tm = invert(m, fl, m.c(p), low)
        starts = [
            m.ancillary(i, (liquid if i == 1 else F.ancillary_set(3)), m.c(tc), m.c(rc), tm)
            for i in (1, 2)
        ]
        mirrored = m.saturation_p(fl, m.c(p), tm, *starts)
        if mirrored is None:
            message = f"mirror failed: fluid {code} ratio {ratio} {dtype}"
            raise RuntimeError(message)
        xt = scipy.optimize.brentq(
            lambda temp, target=p: (
                X.ancillary(0, F.ancillary_set(1), float(tc), float(pc), temp) / float(target) - 1
            ),
            float(low),
            float(tc),
        )
        xv = X.saturation_p(fl, float(p), float(t), float(sat[1]), float(sat[2]))
        for function, vals, scales, mirror, xs in (
            ("ancillary_temperature", [t0], [abs(t0)], [tm], [xt]),
            (
                "saturation_p_from_ancillary",
                values,
                [abs(v) + n for v, n in zip(values, noise, strict=True)],
                mirrored,
                xv,
            ),
        ):
            for out, (value, scale, got, x) in enumerate(
                zip(vals, scales, mirror, xs, strict=True)
            ):
                error = abs(mp.mpf(float(got)) - value) / (mp.mpf(float(m.eps)) * scale)
                if abs(mp.mpf(float(x)) - value) > mp.mpf("1e-9") * scale:
                    message = "route X mismatch"
                    raise RuntimeError(message)
                rows.append(
                    [function, code, ratio, p, low, factor, out, "-", value, scale, error, x]
                )
    for function in ("ancillary_temperature", "saturation_p_from_ancillary"):
        for p, lower, error in (
            (pc, low, "InvalidInput:p"),
            (pc * 2, low, "InvalidInput:p"),
            (pc / 2, tc, "InvalidInput:t_min"),
            (F.ancillary_o(0, F.ancillary_set(1), tc, pc, low)[0] / 2, low, "NoValue"),
        ):
            rows.append([function, code, "-", p, lower, factor, 0, error, "-", "-", 0, "-"])
    return rows


def main() -> None:
    """Generate both precisions; tolerances are powers of two covering four mirror errors."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    fluids = []
    for code in F.FLUID:
        fl = F.fluid(code)
        fluids.append((code, F.fluid(code, {k: F.f32(v) for k, v in F.critical_point(fl).items()})))
    for dtype, suffix in ((np.float64, ""), (np.float32, "_f32")):
        rows = [row for code, fl in fluids for row in rows_for(fl, code, dtype)]
        bounds = {}
        for row in rows:
            key = (row[0], row[6])
            k = 16
            while k < 4 * row[10]:
                k *= 2
            bounds[key] = max(bounds.get(key, 16), k)
        header = (
            f"# generator: tools/oracle/gen_saturation_auto.py 1.0; date {args.date}; "
            f"python {sys.version.split()[0]}; mpmath {mp.__version__}; "
            f"numpy {np.__version__}; scipy {scipy.__version__}\n"
            "# bound: |y-o| <= k eps scale; scale=|o| plus propagated solver noise; "
            "k=2^j >= 4x mirror error, minimum 16\n"
            "# routes O: findroot 60 digits; S: mp.diff 110 digits; X: scipy; P: Rust identities\n"
        )
        lines = [header, COLUMNS]
        for row in rows:
            row[10] = bounds[(row[0], row[6])] if row[7] == "-" else "-"
            lines.append(
                "\t".join(str(v) if isinstance(v, (str, int)) else fmt(v) for v in row) + "\n"
            )
        (OUT / f"saturation_auto{suffix}.tsv").write_text("".join(lines), encoding="utf-8")


if __name__ == "__main__":
    with mp.workdps(60):
        main()
