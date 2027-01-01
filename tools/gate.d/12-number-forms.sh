step "Number forms: f64, f32, uncertain, ratio and integer"
python3 -I tools/gen_number_forms.py --check --complete

step "C number forms: generated exports and examples"
python3 -I tools/gen_capi_number_forms.py --check
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include \
    capi/examples/number_types.c target/release/libricemath_helmholtz_capi.a \
    -ldl -lpthread -lm -o target/capi-number-types
number_types_output=$(target/capi-number-types)
[ "$number_types_output" = 'f32: 195.801 Pa
ratio: 195.802 Pa
i64: 195.802 Pa' ] || fail "C number type example output differs"

step "Python number forms: generated dispatch and indexed examples"
python3 -I tools/gen_python_number_forms.py --check

step "WASM number forms: generated bindings and declarations"
python3 -I tools/gen_wasm_number_forms.py --check

step "WASM number forms: registry examples, coverage and edge cases"
nice -n 10 cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-helmholtz-wasm
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_helmholtz_wasm.wasm target/wasm/helmholtz.wasm
node --test wasm/tests/number_forms.mjs
