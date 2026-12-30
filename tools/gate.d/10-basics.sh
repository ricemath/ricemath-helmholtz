step "basics: files, versions, workflows, links, words and package"
python3 -I tools/check_basics.py --self-test
python3 -I tools/check_basics.py

step "parts list (SBOM) and pkg-config file of the C library"
basics_tmp=$(mktemp -d)
python3 -I tools/make_sbom.py ricemath-helmholtz-capi "$basics_tmp/capi.cdx.json"
test -s "$basics_tmp/capi.cdx.json"
mkdir -p "$basics_tmp/pkg/include" "$basics_tmp/pkg/lib"
cp capi/include/*.h "$basics_tmp/pkg/include/"
cp target/release/libricemath_helmholtz_capi.so "$basics_tmp/pkg/lib/"
python3 -I tools/c_pkg_config.py "$basics_tmp/pkg" ricemath_helmholtz_capi
# shellcheck disable=SC2046
PKG_CONFIG_PATH="$basics_tmp/pkg/lib/pkgconfig" cc -std=c99 -Wall -Wextra -Werror -pedantic \
    capi/examples/example.c $(PKG_CONFIG_PATH="$basics_tmp/pkg/lib/pkgconfig" pkg-config --cflags --libs ricemath_helmholtz_capi) \
    -o "$basics_tmp/example"
LD_LIBRARY_PATH="$basics_tmp/pkg/lib" "$basics_tmp/example" >/dev/null
