"""Scratch: show why mixture_alpha rejects t_r."""

import os
import sys
from pathlib import Path

root = Path(__file__).resolve().parents[1]
os.environ["RICEMATH_HELMHOLTZ_LIB"] = str(root / "target/release/libricemath_helmholtz_capi.so")
sys.path.insert(0, str(root / "python"))
sys.path.insert(0, str(root / "python/tests"))
import pyrmathhelmholtz as helm
import test_mixture as t

try:
    helm.mixture_alpha(t.X, t.components(), t.R, 0.5, 1.25)
except Exception as e:
    print(repr(e), vars(e))
for delta, tau in ((0.5, 1.25), (1.0, 1.0)):
    try:
        helm.mixture_alpha(t.X, t.components(), {"t_r": 320.0, "rho_r": 5120.0}, delta, tau)
        print("ok", delta, tau)
    except Exception as e:
        print(delta, tau, e)
