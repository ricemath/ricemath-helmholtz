import os, sys
w = os.getcwd()
sys.path.insert(0, w + "/python")
os.environ["RICEMATH_HELMHOLTZ_LIB"] = w + "/target/release/libricemath_helmholtz_capi.so"
sys.path.insert(0, w + "/python/tests")
import pyrmathhelmholtz as helm
from pyrmathhelmholtz._native import TYPES
from pyrmathhelmholtz._functions import build
import test_mixture as t
r = build(TYPES["reducing"], t.R)
print(r.t_r, r.rho_r, TYPES["reducing"]._fields_)
print(t.components()[0])
try:
    print(helm.mixture_alpha(t.X, t.components(), t.R, 0.5, 1.25))
except Exception as e:
    print(e)
import ctypes as ct
from pyrmathhelmholtz._native import LIB
print(LIB._name, LIB.rm_helmholtz_mixture_alpha.argtypes)
try:
    print(helm.mixture_alpha_departure(t.X, t.components(), t.R, 0.5, 1.25, t.departure_pairs(0.5)))
except Exception as e:
    print("dep", e)
print(t.X)
