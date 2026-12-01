"""Generate route O, S and X fixtures for dilute-gas virial derivatives."""

from __future__ import annotations

import argparse
import importlib.util
import math
import platform
import sys
from datetime import date as date_type
from pathlib import Path
from typing import TYPE_CHECKING

import mpmath as mp
import numpy as np
import scipy

if TYPE_CHECKING:
    from types import ModuleType


class GeneratorError(RuntimeError):
    """Raised when oracle fixture validation fails."""


HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent


def load_module(name: str) -> ModuleType:
    """Load an oracle module from this directory."""
    spec = importlib.util.spec_from_file_location(name, HERE / f"{name}.py")
    if spec is None or spec.loader is None:
        raise GeneratorError(name)
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


load_module("mirror")
F = load_module("formulas")
X = load_module("routex")


def data(fl: dict, t: mp.mpf) -> tuple[mp.mpf, mp.mpf, mp.mpf, mp.mpf]:
    """Return O B, dB/dT, cp0, and propagated term scale."""
    tau = fl["t_red"] / t
    r, _ = F.alphar_o(fl, mp.mpf(0), tau)
    i, _ = F.alpha0_o(fl["ideal"], mp.mpf(1), tau)
    b = r[1] / fl["rho_red"]
    db = -(tau / t) * r[4] / fl["rho_red"]
    cp = fl["r"] * (1 - tau**2 * i[5])
    scale = abs(t * db) + abs(b) + abs(cp)
    return b, db, cp, scale


def route_s(fl: dict, t: mp.mpf) -> tuple[mp.mpf, mp.mpf]:
    """Independent derivative route using mpmath.diff of B(T)."""
    with mp.workdps(F.DPS_S):
        def bfun(x: mp.mpf) -> mp.mpf:
            tau = fl["t_red"] / x
            return mp.diff(lambda d: F.alphar_value(fl, d, tau), mp.mpf(0), 1) / fl["rho_red"]

        b = bfun(t)
        return mp.diff(bfun, t), b


def bisect(fl: dict, lo: mp.mpf, hi: mp.mpf) -> mp.mpf | None:
    """Bisect the zero-density JT numerator or return None when unbracketed."""

    def f(x: mp.mpf) -> mp.mpf:
        return x * data(fl, x)[1] - data(fl, x)[0]

    flo, fhi = f(lo), f(hi)
    if flo == 0:
        return lo
    if fhi == 0:
        return hi
    if (flo > 0) == (fhi > 0):
        return None
    for _ in range(400):
        mid = (lo + hi) / 2
        if mid in (lo, hi):
            return mid
        fm = f(mid)
        if fm == 0:
            return mid
        if (fm > 0) == (flo > 0):
            lo, flo = mid, fm
        else:
            hi = mid
    return (lo + hi) / 2


def write_fixture(path: Path, typ: type, label: str, day: str) -> None:
    """Write one precision's route fixture."""
    eps = np.finfo(typ).eps
    rows = []
    for code in (1, 2):
        fl = F.fluid(code)
        for idx in range(14):
            t = mp.mpf(100 + idx * 300)
            if idx == 13:
                t = mp.mpf(4000)
            b, db, cp, sc = data(fl, t)
            db_s, b_s = route_s(fl, t)
            if max(abs(db - db_s), abs(b - b_s)) > mp.mpf("1e-30") * max(sc, 1):
                raise GeneratorError(f"route S mismatch at fluid {code}, T={t}: {db} vs {db_s}; B {b} vs {b_s}")
            mu = (t * db - b) / cp
            o_values = (
                ("virial_b_dt", db, abs(db) + abs((t * db) / t)),
                (
                    "joule_thomson_zero_density",
                    mu,
                    abs(mu) + (abs(t * db) + abs(b)) / abs(cp),
                ),
            )
            for function, o, scale in o_values:
                # Route X: numpy central difference of textbook B(T) at a small step.
                h = float(t) * 1e-5
                bplus = X.virial(fl, float(t) + h)[0]
                bminus = X.virial(fl, float(t) - h)[0]
                x = (bplus - bminus) / (2 * h)
                if function == "joule_thomson_zero_density":
                    x = (float(t) * x - float(b)) / float(cp)
                k = 128
                rows.append((function, [float(code), float(t)], float(o), float(scale), k, x))
    inversion = bisect(F.fluid(1), mp.mpf(100), mp.mpf(4000))
    for code, bracket in ((1, inversion), (2, bisect(F.fluid(2), mp.mpf(100), mp.mpf(4000)))):
        if bracket is None:
            continue
        rows.append(
            (
                "joule_thomson_inversion_zero_density",
                [float(code), 100.0, 4000.0],
                float(bracket),
                float(abs(bracket)),
                256,
                float("nan"),
            )
        )
    header = [
        (
            "# generator: tools/oracle/gen_virial_dt.py 1.0; date "
            f"{day}; python {platform.python_version()}; mpmath {mp.__version__}; "
            f"numpy {np.__version__}; scipy {scipy.__version__}"
        ),
        (
            f"# type: {label}; eps={eps:.17g}; routes O formulas 60 digits, "
            "S mpmath.diff 110 digits, X numpy central difference; bound |y-o| <= k eps scale"
        ),
        "# columns: function a1 a2 a3 a4 a5 a6 a7 error o scale k x mono group",
        "function\ta1\ta2\ta3\ta4\ta5\ta6\ta7\terror\to\tscale\tk\tx\tmono\tgroup",
    ]
    for function, args, o, scale, k, x in rows:
        xstr = "-" if not math.isfinite(x) else repr(x)
        fields = [repr(v) for v in args] + ["-"] * (7 - len(args))
        columns = [function, *fields, "-", f"{o:.17g}", f"{scale:.17g}", str(k), xstr, "-", "-"]
        header.append("\t".join(columns))
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text("\n".join(header) + "\n", encoding="utf-8")


def main() -> int:
    """Generate f64 and f32 fixtures."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    day = date_type.fromisoformat(parser.parse_args().date).isoformat()
    mp.mp.dps = F.DPS_O
    write_fixture(ROOT / "tests/data/virial_dt.tsv", np.float64, "f64", day)
    write_fixture(ROOT / "tests/data/virial_dt_f32.tsv", np.float32, "f32", day)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
