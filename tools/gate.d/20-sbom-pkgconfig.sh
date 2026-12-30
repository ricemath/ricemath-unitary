step "parts list (SBOM) and pkg-config file of the C library"
cabi_tmp=$(mktemp -d)
python3 -I tools/make_sbom.py ricemath-unitary-capi "$cabi_tmp/capi.cdx.json"
test -s "$cabi_tmp/capi.cdx.json"
mkdir -p "$cabi_tmp/pkg/include" "$cabi_tmp/pkg/lib"
cp capi/include/ricemath_unitary.h "$cabi_tmp/pkg/include/"
cp target/release/libricemath_unitary_capi.so "$cabi_tmp/pkg/lib/"
python3 -I tools/c_pkg_config.py "$cabi_tmp/pkg" ricemath_unitary_capi
export PKG_CONFIG_PATH="$cabi_tmp/pkg/lib/pkgconfig"
# shellcheck disable=SC2046
cc -std=c99 -Wall -Wextra -Werror -pedantic capi/examples/example.c $(pkg-config --cflags --libs ricemath_unitary_capi) -o "$cabi_tmp/example"
LD_LIBRARY_PATH="$cabi_tmp/pkg/lib" "$cabi_tmp/example" > "$cabi_tmp/example.actual"
diff -u target/capi/example.expected "$cabi_tmp/example.actual"
