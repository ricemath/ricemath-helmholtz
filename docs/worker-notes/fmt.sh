#!/bin/bash
export GPR_PROJECT_PATH=/usr/share/gpr
export RICEMATH_ADA_OBJ=/tmp/ada-obj-h7
gnatformat -P "$1/ada/tests/ricemath_helmholtz_tests.gpr"
