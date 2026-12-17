"""Scratch run of the mixture tests with the gate environment."""

import os
import sys
from pathlib import Path

root = Path(__file__).resolve().parents[1]
os.environ["RICEMATH_HELMHOLTZ_LIB"] = str(root / "target/release/libricemath_helmholtz_capi.so")
os.environ["RICEMATH_HELMHOLTZ_RESULTS"] = str(root / "target/python/fixture_results.tsv")
sys.dont_write_bytecode = True
sys.path.insert(0, str(root / "python"))
import pytest

sys.exit(pytest.main(["-q", "-p", "no:cacheprovider", "--tb=short", str(root / "python/tests"), *sys.argv[1:]]))
