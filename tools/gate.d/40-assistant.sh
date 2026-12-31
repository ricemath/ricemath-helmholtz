step "assistant descriptions: examples, search and checker self-test"
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_HELMHOLTZ_LIB="$PWD/target/release/libricemath_helmholtz_capi.so" \
    python3 tools/check_assistant.py pyrmathhelmholtz --self-test
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_HELMHOLTZ_LIB="$PWD/target/release/libricemath_helmholtz_capi.so" \
    python3 tools/check_assistant.py pyrmathhelmholtz
RICEMATH_HELMHOLTZ_LIB="$PWD/target/release/libricemath_helmholtz_capi.so" \
RICEMATH_ASSISTANT_WHEEL_PYTHON="$wheel_python" \
    cargo test --offline --locked -j 2 --test docs_assistant
step "assistant descriptions: installed wheel resource equals the documentation"
(cd target/wheel-run && env -u RICEMATH_HELMHOLTZ_LIB -u PYTHONPATH PYTHONDONTWRITEBYTECODE=1 \
    "$wheel_python" -c \
    'from importlib.resources import files; from pathlib import Path; import sys; assert files("pyrmathhelmholtz").joinpath("assistant.json").read_bytes() == Path(sys.argv[1]).read_bytes(); print("assistant: installed wheel resource matches")' \
    "$OLDPWD/docs/assistant/functions.json")
