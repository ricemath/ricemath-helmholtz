"""Scratch: show the built reducing struct."""

import os
import sys
from pathlib import Path

root = Path(__file__).resolve().parents[1]
os.environ["RICEMATH_HELMHOLTZ_LIB"] = str(root / "target/release/libricemath_helmholtz_capi.so")
sys.path.insert(0, str(root / "python"))
from pyrmathhelmholtz import _mixture as m
from pyrmathhelmholtz._functions import build
from pyrmathhelmholtz._native import TYPES

r = build(TYPES["reducing"], {"t_r": 320.0, "rho_r": 5120.0})
print(r.t_r, r.rho_r, TYPES["reducing"]._fields_)
print(m.LIB.rm_helmholtz_mixture_alpha.argtypes)
