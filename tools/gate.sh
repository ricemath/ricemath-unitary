#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$PATH:$HOME/.local/go/bin:$HOME/go/bin:$HOME/perl5/bin:$HOME/.local/rlang/bin"
PATH="$JS_TOOLS/node_modules/.bin:$PATH"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
cd "$(dirname "$0")/.."
# A review names the base commit of the change: the steps of the languages that the change does not
# touch are left out first. When a step of this shorter gate fails, the whole gate decides.
if [ "$#" -eq 0 ] && [ -n "${SKYBUILD_REVIEW_BASE:-}" ]; then
  mkdir -p target
  if python3 -I tools/gate_scope.py target/gate-scoped.sh; then
    SCOPED=$(cat target/gate-scoped.sh)
    if env -u SKYBUILD_REVIEW_BASE bash -c "$SCOPED" "$PWD/tools/gate.sh"; then exit 0; fi
    printf '\n== A step of the shorter gate failed: the whole gate runs now\n'
  fi
  unset SKYBUILD_REVIEW_BASE
fi
export CARGO_NET_OFFLINE=true
export RICEMATH_REPO_TESTS=1
J="-j 2"

step() { printf '\n== %s\n' "$*"; }
fail() { echo "gate: ERROR: $*" >&2; exit 1; }
require_tool() { command -v "$1" >/dev/null 2>&1 || fail "required tool $1 is not installed"; }
require_target() {
  local installed
  installed=$(rustup target list --installed 2>/dev/null) || fail "cannot list installed Rust targets"
  printf '%s\n' "$installed" | grep -qx "$1" || fail "required Rust target $1 is not installed (rustup target add $1)"
}

for tool in c++ cargo cc clang-tidy cobc cppcheck dotnet fpm g++ gcc gfortran go gofumpt goimports golangci-lint java javac javadoc mh_lint mh_metric mh_style mkoctfile node octave perl perlcritic perltidy podchecker prove python3 R Rscript ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc; do
  require_tool "$tool"
done
for target in thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu; do
  require_target "$target"
done
perl -MFFI::Platypus -e1 >/dev/null 2>&1 || fail "required Perl module FFI::Platypus is missing"
# A system R earlier on PATH has no testthat: prefer the R of $HOME/.local/rlang.
R_CMD=R
RSCRIPT=Rscript
if [ -x "$HOME/.local/rlang/bin/Rscript" ]; then
  R_CMD="$HOME/.local/rlang/bin/R"
  RSCRIPT="$HOME/.local/rlang/bin/Rscript"
fi
"$RSCRIPT" -e "library(testthat)" >/dev/null 2>&1 || fail "required R package testthat is missing"
perl -MTest2::V0 -e1 >/dev/null 2>&1 || fail "required Perl module Test2::V0 is missing"
python3 -c 'import pytest' >/dev/null 2>&1 || fail "required Python module pytest is missing"
cargo fmt --version >/dev/null 2>&1 || fail "required Rust component rustfmt is missing"
cargo clippy --version >/dev/null 2>&1 || fail "required Rust component clippy is missing"

python3 -I tools/parts.py --write
python3 -I tools/parts.py --check
python3 -I tools/bibliography.py --write
step "compiled third-party licence texts are current"
python3 -I tools/third_party_notices.py --check

step "workflow actions are pinned by full commit hash"
PIN_DIR="${GATE_WORKFLOW_DIR:-.github/workflows}"
pin_bad=0
for wf in "$PIN_DIR"/*.yml; do
  [ -f "$wf" ] || continue
  while IFS= read -r line; do
    if ! printf '%s\n' "$line" | grep -Eq '^[[:space:]]*(-[[:space:]]+)?uses:[[:space:]]+[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+(/[A-Za-z0-9_./-]+)?@[0-9a-f]{40}[[:space:]]+#[[:space:]]*[^[:space:]]+'; then
      echo "$wf: action is not pinned by full commit hash: $line"; pin_bad=1
    fi
  done < <(grep -E '^[[:space:]]*(-[[:space:]]+)?uses:' "$wf" || true)
done
[ "$pin_bad" = 0 ] || exit 1
python3 -I tools/check_action_pins.py --self-test
python3 -I tools/check_action_pins.py "$PIN_DIR"
if [ -n "${GATE_PINS_ONLY:-}" ]; then echo "pins ok"; exit 0; fi

# Keep the pin-only check independent of cross-compilation prerequisites.
QEMU_AARCH64=qemu-aarch64
if ! command -v "$QEMU_AARCH64" >/dev/null 2>&1 && command -v qemu-aarch64-static >/dev/null 2>&1; then
  QEMU_AARCH64=qemu-aarch64-static
fi
for tool in "$QEMU_AARCH64" aarch64-linux-gnu-gcc; do
  require_tool "$tool"
done
for target in aarch64-unknown-linux-gnu; do
  require_target "$target"
done
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc
AARCH64_LIBC=$(aarch64-linux-gnu-gcc -print-file-name=libc.so.6)
[ -f "$AARCH64_LIBC" ] || fail "aarch64-linux-gnu-gcc cannot locate ARM64 libc.so.6"
AARCH64_SYSROOT=$(dirname "$(dirname "$AARCH64_LIBC")")
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER="$QEMU_AARCH64 -L $AARCH64_SYSROOT"

step "wheels workflow: py-v* trigger, publish needs wheels, id-token only on publish, version check, pins"
python3 -I tools/check_wheels_workflow.py
python3 -I tools/check_wheels_workflow.py --self-test

step "npm workflow: npm-v* tag, dry run on manual runs, publish only from environment npm, tag/version check, pins"
python3 -I tools/check_npm_workflow.py --self-test
python3 -I tools/check_npm_workflow.py .github/workflows/npm.yml

step "Python package version equals the crate version"
python3 -I tools/check_versions.py
python3 -I tools/check_versions.py --self-test

step "release files: CITATION.cff and .zenodo.json"
python3 -I - <<'PYRELEASE'
import json
import pathlib
import re


def require(condition, message):
    if not condition:
        raise SystemExit(f"release files: {message}")


# Read the scalar fields of this repository's CFF without a YAML dependency.
fields = {}
for line in pathlib.Path("CITATION.cff").read_text(encoding="utf-8").splitlines():
    match = re.fullmatch(r"( *)(?:- +)?([a-z][a-z-]*): *(.*?) *", line)
    if match:
        indent, key, value = match.groups()
        if key in ("orcid", "doi", "date-released"):
            require(value == '""', f"CITATION.cff {key} must be absent or an empty string")
        if not indent:
            require(key not in fields, f"CITATION.cff duplicate {key}")
            fields[key] = value
require(fields.get("cff-version") == "1.2.0", "CITATION.cff cff-version must be 1.2.0")
require(fields.get("license") == '"MIT OR Apache-2.0"', "CITATION.cff license must be MIT OR Apache-2.0")
title = fields.get("title", "")
if title.startswith('"'):
    title = json.loads(title)
require(isinstance(title, str) and bool(title), "CITATION.cff title is required")
metadata = json.loads(pathlib.Path(".zenodo.json").read_text(encoding="utf-8"))
require(isinstance(metadata, dict), ".zenodo.json must be an object")
require(metadata.get("title") == title, ".zenodo.json title must match CITATION.cff")
require(metadata.get("license") == "MIT OR Apache-2.0", ".zenodo.json license must be MIT OR Apache-2.0")
for key in ("doi", "publication_date"):
    require(metadata.get(key) == "", f".zenodo.json {key} must be an empty string")
creators = metadata.get("creators")
require(isinstance(creators, list) and bool(creators), ".zenodo.json creators are required")
for creator in creators:
    require(isinstance(creator, dict) and creator.get("orcid") == "",
            ".zenodo.json creator orcid must be an empty string")
PYRELEASE

step "crates.io package: file list and size"
python3 -I - <<'PYPACKAGE'
import os
import pathlib
import subprocess
import tarfile
import tempfile

# Paths outside the fixed allow list that a test or build of the packed crate reads (none so far).
EXTRA = ()
ALLOWED = {"Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json", "README.md",
           "LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "PROVENANCE.md", "CHANGELOG.md", "CITATION.cff"}
REQUIRED = ("Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs")
LIMIT = 5_000_000


def require(condition, message):
    if not condition:
        raise SystemExit(f"crates.io package: {message}")


run = subprocess.run(["cargo", "package", "--list", "--allow-dirty", "--offline"],
                     capture_output=True, text=True, check=False)
require(run.returncode == 0, f"cargo package --list failed (exit {run.returncode}): {run.stderr.strip()}")
paths = [line.strip() for line in run.stdout.splitlines() if line.strip()]
for path in paths:
    allowed = (path in ALLOWED or path in EXTRA or path.startswith(("src/", "tests/", "examples/"))
               or any(path.startswith(extra.rstrip("/") + "/") for extra in EXTRA))
    require(allowed, f"path not allowed in the package: {path}")
for path in REQUIRED:
    require(path in paths, f"required path missing from the package: {path}")
handle, archive = tempfile.mkstemp(suffix=".tar.gz")
os.close(handle)
try:
    with tarfile.open(archive, "w:gz") as tar:
        for path in paths:
            if pathlib.Path(path).is_file():
                tar.add(path)
    size = os.path.getsize(archive)
finally:
    os.remove(archive)
require(size <= LIMIT, f"archive is {size} bytes, more than {LIMIT}")
print(f"crates.io package ok: {len(paths)} files, archive {size} bytes")
PYPACKAGE

step "crates.io package: unpacked package passes cargo test with no python3, node or git"
python3 -I - <<'PYPKGTEST'
import glob
import os
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile

repo = os.getcwd()
target = os.path.join(repo, "target", "package-test")
crate_glob = os.path.join(repo, "target", "package", "ricemath-unitary-*.crate")
for old in glob.glob(crate_glob):
    os.remove(old)
# The tests bake in CARGO_MANIFEST_DIR and the unpacked files all have the same mtime, so a build
# of an earlier (removed) unpacked folder looks fresh. Start from an empty target folder.
shutil.rmtree(target, ignore_errors=True)
run = subprocess.run(["cargo", "package", "--no-verify", "--allow-dirty", "--offline",
                      "--config", f"patch.crates-io.ricemath-core.path='{repo}/vendor/generated/num-core'"],
                     capture_output=True, text=True, check=False)
if run.returncode != 0:
    sys.exit(f"gate: ERROR: cargo package failed: {run.stderr.strip()}")
crates = glob.glob(crate_glob)
if len(crates) != 1:
    sys.exit(f"gate: ERROR: expected exactly one .crate file, found {len(crates)}")
work = tempfile.mkdtemp(prefix="ricemath-package-test-")
try:
    with tarfile.open(crates[0], "r:gz") as tar:
        tar.extractall(work, filter="data")
    unpacked = glob.glob(os.path.join(work, "ricemath-unitary-*"))
    if len(unpacked) != 1:
        sys.exit("gate: ERROR: the .crate file holds no single package folder")
    bindir = os.path.join(work, "bin")
    os.mkdir(bindir)
    for name in ("cargo", "rustc", "cc", "gcc", "ld", "as", "ar"):
        found = shutil.which(name)
        if found:
            os.symlink(found, os.path.join(bindir, name))
    for name in ("python3", "node", "git"):
        path = os.path.join(bindir, name)
        with open(path, "w", encoding="utf-8") as handle:
            handle.write(f"#!/bin/sh\necho '{name} is not available in the package test' >&2\nexit 127\n")
        os.chmod(path, 0o755)
    env = dict(os.environ)
    env["PATH"] = bindir
    env["CARGO_TARGET_DIR"] = target
    env["CARGO_NET_OFFLINE"] = "true"
    env.pop("RICEMATH_REPO_TESTS", None)
    core_dir = os.environ.get("RICEMATH_CORE_DIR", os.path.join(repo, "vendor", "generated", "num-core"))
    test = subprocess.run(["cargo", "test", "--offline", "--config",
                           f"patch.crates-io.ricemath-core.path='{core_dir}'"],
                          cwd=unpacked[0], env=env, capture_output=True, text=True, check=False)
    if test.returncode != 0:
        sys.stdout.write(test.stdout)
        sys.stderr.write(test.stderr)
        sys.exit("gate: ERROR: cargo test failed in the unpacked package")
    total = sum(int(n) for n in re.findall(r"^test result: ok\. (\d+) passed", test.stdout, re.M))
    print(f"package test: {total} tests passed")
    if total == 0:
        sys.exit("gate: ERROR: the package test ran 0 tests")
finally:
    shutil.rmtree(work, ignore_errors=True)
PYPKGTEST

step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "each public function is in a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py
python3 -I tests/bibliography/run_tests.py
python3 -I tools/bibliography.py --check

step "user text: no task name, no plan row in pages, citations and doc comments"
python3 -I tools/check_user_text.py --self-test
python3 -I tools/check_user_text.py

step "user pages: function sections, plain words, Languages line, footer, banned text"
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_pages.py

step "public functions have Usage, Examples, See also and applicable Errors sections"
python3 -I tools/lint/check_fn_docs.py

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "SKIPPED: no C files"
else
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
fi
step "JavaScript lint v1"
for f in $(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true); do node --check "$f"; done
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null)" ] ; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python lint v1"
ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort)
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "cargo test"
cargo test --offline --locked $J --workspace

step "benchmark document table and SIMD instructions"
cargo test --offline --locked $J --bench batch

step "validation report is current"
cargo run --offline --locked $J --example validation_report | diff - docs/validation-report.json

step "cargo test --features simd (AVX2 kernels, bit-identical to the scalar kernels)"
cargo test --offline --locked $J --features simd --test batch
cargo clippy --offline --locked $J --all-targets --features simd -- -D warnings

step "ARM64 NEON: clippy and batch tests under QEMU"
cargo clippy --offline --locked $J --target aarch64-unknown-linux-gnu --all-targets --features simd -- -D warnings
cargo clippy --offline --locked $J --target aarch64-unknown-linux-gnu --all-targets --no-default-features --features simd -- -D warnings
cargo test --offline --locked $J --target aarch64-unknown-linux-gnu --features simd --test batch -- --test-threads=1
cargo test --offline --locked $J --target aarch64-unknown-linux-gnu --no-default-features --features simd --test batch -- --test-threads=1

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf

step "C library: header is generated"
python3 -I tools/gen_capi.py --check
step "Python: keep.rs lists every exported C function"
python3 -I tools/gen_keep.py --self-test
python3 -I tools/gen_keep.py --check
step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-unitary-capi
mkdir -p target/capi
step "Bindings: ten fresh analytic points per completed original function and precision"
mkdir -p target/binding-checks
export RICEMATH_UNITARY_FRESH_RESULTS="$PWD/target/binding-checks/fresh.tsv"
cargo test --offline --locked $J -p ricemath-unitary-capi --test replay binding_fresh_points -- --nocapture > "$RICEMATH_UNITARY_FRESH_RESULTS"
step "C library: C99 smoke test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_unitary_capi.a -ldl -lpthread -lm -o target/capi/smoke
target/capi/smoke
step "C library: no_std static library for thumbv7em-none-eabihf"
cargo rustc --offline --locked $J --release -p ricemath-unitary-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings
test -s target/thumbv7em-none-eabihf/release/libricemath_unitary_capi.a
step "C library: example of docs/c-api.md, static and shared library, output as in the document"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c target/release/libricemath_unitary_capi.a -ldl -lpthread -lm -o target/capi/example
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c -L target/release -lricemath_unitary_capi -lm -o target/capi/example-shared
awk '
  $0 == "<!-- expected output of capi/examples/example.c -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; marker = 0; next }
  block && $0 == "```" { exit }
  block { print }
' docs/c-api.md > target/capi/example.expected
test -s target/capi/example.expected
target/capi/example > target/capi/example.actual
diff -u target/capi/example.expected target/capi/example.actual
LD_LIBRARY_PATH=target/release target/capi/example-shared > target/capi/example-shared.actual
diff -u target/capi/example.expected target/capi/example-shared.actual
step "Java: javac -Xlint:all -Werror, plain-program tests, example of java/README.md, javadoc -Xdoclint:all"
# The restricted-method lint is off: the binding calls the foreign function API on purpose, and the run enables native access.
rm -rf target/java
mkdir -p target/java/classes target/java/test target/java/example target/java/doc
JAVA_SRC=$(find java/src/main/java -name '*.java' | sort)
javac --release 22 -Xlint:all,-restricted -Werror -d target/java/classes $JAVA_SRC
javac --release 22 -Xlint:all,-restricted -Werror -cp target/java/classes -d target/java/test $(find java/src/test/java -name '*.java' | sort)
javac --release 22 -Xlint:all,-restricted -Werror -cp target/java/classes -d target/java/example java/examples/Example.java
JAVA_RUN="java --enable-native-access=ALL-UNNAMED -Dricemath.unitary.lib=$PWD/target/release/libricemath_unitary_capi.so"
for t in CoverageTest ReplayTest ErrorTest ThreadTest; do
  $JAVA_RUN -cp target/java/classes:target/java/test com.ricemath.unitary.$t
done
$JAVA_RUN -cp target/java/classes:target/java/example Example > target/java/example.actual
awk '
  $0 == "<!-- expected output of java/examples/Example.java -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; marker = 0; next }
  block && $0 == "```" { exit }
  block { print }
' java/README.md > target/java/example.expected
test -s target/java/example.expected
diff -u target/java/example.expected target/java/example.actual
javadoc -Xdoclint:all -quiet --release 22 -d target/java/doc $JAVA_SRC > target/java/javadoc.log 2>&1
test ! -s target/java/javadoc.log || { cat target/java/javadoc.log; fail "javadoc printed a warning"; }
step "Java jar: jar tool, replay from the jar with no library property, pom.xml checks"
JAR_VERSION=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)
python3 -c 'import sys, xml.dom.minidom as m; m.parse(sys.argv[1])' java/pom.xml
grep -q "<version>$JAR_VERSION</version>" java/pom.xml || fail "java/pom.xml version differs from Cargo.toml"
for field in "<groupId>com.ricemath</groupId>" "<artifactId>ricemath-unitary</artifactId>" "<name>" "<description>" "<url>https://ricemath.com</url>" "<name>MIT License</name>" "<name>Apache License, Version 2.0</name>" "<developer>" "<scm>" maven-source-plugin maven-javadoc-plugin; do
  grep -q -- "$field" java/pom.xml || fail "java/pom.xml lacks $field"
done
case "$(uname -s)-$(uname -m)" in
  Linux-x86_64) JAR_NATIVE=linux-x86_64 ;;
  Linux-aarch64) JAR_NATIVE=linux-aarch64 ;;
  *) fail "the Java jar step runs on Linux" ;;
esac
rm -rf target/java-jar
mkdir -p "target/java-jar/root/native/$JAR_NATIVE" target/java-jar/test
cp target/release/libricemath_unitary_capi.so "target/java-jar/root/native/$JAR_NATIVE/"
jar --create --file target/java-jar/ricemath-unitary.jar -C target/java/classes . -C target/java-jar/root native
javac --release 22 -Xlint:all,-restricted -Werror -cp target/java-jar/ricemath-unitary.jar -d target/java-jar/test $(find java/src/test/java -name '*.java' | sort)
for t in CoverageTest ReplayTest ErrorTest ThreadTest; do
  env -u RICEMATH_UNITARY_LIB -u LD_LIBRARY_PATH java --enable-native-access=ALL-UNNAMED -cp target/java-jar/ricemath-unitary.jar:target/java-jar/test com.ricemath.unitary.$t
done
step "C#: dotnet build (no package source, warnings are errors), dotnet format, fixture replay, 4 threads, example of csharp/README.md"
export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 DOTNET_SKIP_FIRST_TIME_EXPERIENCE=1
rm -rf target/csharp
mkdir -p target/csharp/no-source
CS_NOSRC="$PWD/target/csharp/no-source"
dotnet restore csharp/tests/RiceMath.Unitary.Tests.csproj -p:RestoreSources="$CS_NOSRC"
dotnet build csharp/tests/RiceMath.Unitary.Tests.csproj --no-restore -warnaserror -o target/csharp/test
dotnet format csharp/src/RiceMath.Unitary.csproj --verify-no-changes --no-restore
dotnet format csharp/tests/RiceMath.Unitary.Tests.csproj --verify-no-changes --no-restore
RICEMATH_UNITARY_LIB="$PWD/target/release/libricemath_unitary_capi.so" dotnet target/csharp/test/RiceMath.Unitary.Tests.dll
step "C#: dotnet pack for this platform into target/csharp/pkg, package metadata, replay against that folder only, no library variable"
CS_VERSION=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)
CS_STAGE="$PWD/target/csharp/stage"
CS_PKG="$PWD/target/csharp/pkg"
mkdir -p "$CS_STAGE/runtimes/linux-x64/native" "$CS_PKG"
cp target/release/libricemath_unitary_capi.so "$CS_STAGE/runtimes/linux-x64/native/"
dotnet pack csharp/src/RiceMath.Unitary.csproj -c Release -p:NativeStaging="$CS_STAGE" -o "$CS_PKG"
test -f "$CS_PKG/RiceMath.Unitary.$CS_VERSION.nupkg"
python3 csharp/tools/check_package.py "$CS_PKG/RiceMath.Unitary.$CS_VERSION.nupkg" Cargo.toml linux-x64
mkdir -p target/csharp/pkgtest
cp csharp/tests/*.cs csharp/tests/RiceMath.Unitary.Tests.csproj target/csharp/pkgtest/
dotnet restore target/csharp/pkgtest/RiceMath.Unitary.Tests.csproj -p:PackageVersionUnderTest="$CS_VERSION" -p:RestoreSources="$CS_PKG" -p:RestorePackagesPath="$PWD/target/csharp/pkgcache"
dotnet build target/csharp/pkgtest/RiceMath.Unitary.Tests.csproj --no-restore -warnaserror -p:PackageVersionUnderTest="$CS_VERSION" -o target/csharp/pkgtest/out
env -u RICEMATH_UNITARY_LIB -u LD_LIBRARY_PATH dotnet target/csharp/pkgtest/out/RiceMath.Unitary.Tests.dll
echo "C#: csharp/pack.sh (all platforms of the matrix, package replay)"
bash csharp/pack.sh
step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build (f64 and f32)"
cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-unitary-wasm
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_unitary_wasm.wasm target/wasm/ricemath_unitary_wasm.wasm
node wasm/tests/check-types.mjs target/wasm/ricemath_unitary_wasm.wasm
cargo run --offline --locked $J --quiet -p ricemath-unitary-wasm --example fixture_results > target/wasm/fixture_results.tsv
node wasm/tests/replay.mjs target/wasm/ricemath_unitary_wasm.wasm < target/wasm/fixture_results.tsv
RICEMATH_UNITARY_WASM="$PWD/target/wasm/ricemath_unitary_wasm.wasm" node --test wasm/tests/readme.mjs
step "WebAssembly: example of docs/wasm.md, output as in the document"
node wasm/js/example.mjs target/wasm/ricemath_unitary_wasm.wasm > target/wasm/example.actual
mkdir -p target/npm
cp target/wasm/ricemath_unitary_wasm.wasm wasm/js/
cp LICENSE-MIT LICENSE-APACHE NOTICE wasm/js/
(cd wasm/js && npm pack --offline --cache "$PWD/../../target/npm-cache" --pack-destination "$PWD/../../target/npm" >/dev/null)
python3 -I - target/npm <<'PYNPM'
import pathlib, sys, tarfile

packages = list(pathlib.Path(sys.argv[1]).glob("*.tgz"))
if len(packages) != 1:
    raise SystemExit(f"npm package: expected one archive, found {len(packages)}")
with tarfile.open(packages[0], "r:gz") as archive:
    for name in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
        member = archive.extractfile(f"package/{name}")
        if member is None or member.read() != pathlib.Path(name).read_bytes():
            raise SystemExit(f"npm package: {name} is missing or differs from the root file")
PYNPM
awk '
  $0 == "<!-- expected output of wasm/js/example.mjs -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; marker = 0; next }
  block && $0 == "```" { exit }
  block { print }
' docs/wasm.md > target/wasm/example.expected
test -s target/wasm/example.expected
diff -u target/wasm/example.expected target/wasm/example.actual
step "Python: package name prefix is pyrmath"
a='py''rm'
b='PY''RM'
if git grep -n -I -P "${a}(?!ath)|${b}(?!ATH)" -- . ':!.git-msg' ':!docs/planning/'; then
  fail "old Python name prefix: rename to pyrmath"
fi
step "Python: ruff check and ruff format --check (python/)"
ruff check --config tools/lint/ruff.toml python
ruff format --config tools/lint/ruff.toml --check python
step "Python: pyo3 package python/pyo3 (outside the root workspace): fmt, clippy, build"
(cd python/pyo3 && cargo fmt --check)
(cd python/pyo3 && cargo clippy --offline --locked $J --target-dir ../../target/pyo3 --all-targets -- -D warnings)
(cd python/pyo3 && cargo build --offline --locked $J --release --target-dir ../../target/pyo3)
test -s target/pyo3/release/lib_native_pyo3.so
step "Python: public type completeness"
command -v pyright >/dev/null 2>&1 || fail "required tool pyright is not installed"
PYTHONPATH=python pyright --verifytypes pyrmathunitary --ignoreexternal
cargo metadata --offline --locked --no-deps --format-version 1 > target/pyo3/metadata.json
step "Python: package tests under pytest (ctypes over the C library)"
mkdir -p target/python
cargo run --offline --locked $J --quiet -p ricemath-unitary-wasm --example fixture_results > target/python/fixture_results.tsv
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_UNITARY_PYO3="$PWD/target/pyo3/release/lib_native_pyo3.so" RICEMATH_UNITARY_METADATA="$PWD/target/pyo3/metadata.json" RICEMATH_UNITARY_LIB="$PWD/target/release/libricemath_unitary_capi.so" RICEMATH_UNITARY_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider --ignore=python/tests/test_bdd_pyo3_wheel.py python/tests
step "Python: maturin wheel build, install, pyo3 module check and replay"
command -v maturin >/dev/null 2>&1 || fail "required tool maturin is missing (pyo3 wheel build)"
rm -rf target/wheels target/wheel-venv target/wheel-run
mkdir -p target/wheels target/wheel-run
cp LICENSE-MIT LICENSE-APACHE NOTICE python/
(cd python && maturin build --quiet --release --offline --locked -i python3 --target-dir ../target/pyo3-wheel -o ../target/wheels)
wheels=(target/wheels/*.whl)
[ "${#wheels[@]}" = 1 ] || fail "expected exactly one wheel in target/wheels: ${wheels[*]}"
wheel_file="$PWD/${wheels[0]}"
python3 -I - "$wheel_file" <<'PYWHEEL'
import pathlib, sys, zipfile

with zipfile.ZipFile(sys.argv[1]) as wheel:
    names = wheel.namelist()
    for name in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
        matches = [path for path in names if path.endswith(".dist-info/licenses/" + name)]
        if len(matches) != 1 or wheel.read(matches[0]) != pathlib.Path(name).read_bytes():
            raise SystemExit(f"wheel: {name} is missing or differs from the root file")
PYWHEEL
case "$(basename "$wheel_file")" in
  pyrmathunitary-0.1.2-cp311-abi3-*.whl) ;;
  *) fail "wheel is not an abi3 pyo3 wheel: $wheel_file" ;;
esac
python3 -m venv --system-site-packages target/wheel-venv
target/wheel-venv/bin/python -m pip install --quiet --disable-pip-version-check --no-deps --no-index "$wheel_file"
(
  repo="$PWD"; cd target/wheel-run
  unset RICEMATH_UNITARY_LIB PYTHONPATH
  venv_python="$repo/target/wheel-venv/bin/python"
  "$venv_python" -c 'import pathlib, sys, pyrmathunitary; p = pathlib.Path(sys.modules["pyrmathunitary._native_pyo3"].__file__).resolve(); sys.exit(0 if pyrmathunitary.BACKEND == "pyo3" and "wheel-venv" in p.parts else 1)' || fail "the installed wheel does not use pyrmathunitary._native_pyo3"
  PYTHONDONTWRITEBYTECODE=1 RICEMATH_UNITARY_BACKEND=pyo3 RICEMATH_UNITARY_RESULTS="$repo/target/python/fixture_results.tsv" "$venv_python" -m pytest -q -p no:cacheprovider "$repo/python/tests/test_replay.py"
  PYTHONDONTWRITEBYTECODE=1 RICEMATH_UNITARY_WHEEL="$wheel_file" RICEMATH_UNITARY_PYO3="$repo/target/pyo3/release/lib_native_pyo3.so" RICEMATH_UNITARY_LIB="$repo/target/release/libricemath_unitary_capi.so" "$venv_python" -m pytest -q -p no:cacheprovider "$repo/python/tests/test_bdd_pyo3_wheel.py"
)
step "Python: source package holds the Rust sources and no built library; install with no C library"
rm -rf target/sdist-out
mkdir -p target/sdist-out
bash tools/python/build_sdist.sh "$PWD/target/sdist-out"
python3 -I - target/sdist-out <<'PYSDIST'
import glob, pathlib, sys, tarfile

archives = glob.glob(sys.argv[1] + "/*.tar.gz")
assert len(archives) == 1, archives
names = tarfile.open(archives[0]).getnames()
tails = {n.split("/", 1)[1] for n in names if "/" in n}
required = ["Cargo.lock", "python/pyo3/Cargo.lock", "src/lib.rs",
            "capi/src/lib.rs", "python/pyo3/src/lib.rs", "python/pyo3/src/keep.rs",
            "vendor/generated/num-core/Cargo.toml", "vendor/generated/num-core/src/lib.rs"]
missing = [r for r in required if r not in tails]
licences = ["LICENSE-MIT", "LICENSE-APACHE", "NOTICE"]
# Each crate keeps its own notices; a licence in another directory cannot replace one.
licence_paths = licences + [f"vendor/generated/num-core/{name}" for name in licences]
archive_paths = [n.split("/", 1)[1] for n in names if "/" in n]
wrong_licence_counts = {
    path: archive_paths.count(path)
    for path in licence_paths
    if archive_paths.count(path) != 1
}
unexpected_licences = [
    path for path in archive_paths
    if path.rsplit("/", 1)[-1] in licences and path not in licence_paths
]
missing_restored = [name for name in licences if not pathlib.Path("python", name).is_file()]
banned = [n for n in names if n.endswith((".so", ".dylib", ".dll", ".a", ".lib", ".pyd"))]
if missing or wrong_licence_counts or unexpected_licences or missing_restored or banned:
    sys.exit(f"gate: ERROR: source package: missing {missing}, licence counts {wrong_licence_counts}, "
             f"unexpected licences {unexpected_licences}, not restored {missing_restored}, built files {banned}")
PYSDIST
bash tools/python/sdist_install_check.sh target/sdist-out target/python/fixture_results.tsv
step "Python: pyo3 package checks with the feature free-threaded (normal Python)"
(cd python/pyo3 && cargo check --offline --no-default-features --features free-threaded --target-dir ../../target/pyo3-ft)
export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath
export RICEMATH_REPO_TESTS=1
step "Go: build, vet, standard library only (go/)"
test ! -e go/go.sum
! grep -q '^require' go/go.mod || exit 1
(cd go && go build ./... && go vet -tags ricemath_capi ./...)
for f in go/testdata/fixtures/*; do
  cmp -s "$f" "tests/fixtures/$(basename "$f")" || fail "$f differs from tests/fixtures/$(basename "$f")"
done
step "Go: gofumpt -l and goimports -l print nothing"
for tool in gofumpt goimports; do
  out=$("$tool" -l go)
  if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
done
step "Go: staticcheck and golangci-lint"
(cd go && staticcheck -tags ricemath_capi ./...)
(cd go && golangci-lint run --build-tags ricemath_capi ./...)
step "Go: tests with the race detector, benchmarks once"
(cd go && CGO_ENABLED=1 go test -tags ricemath_capi -race -count=1 ./... && CGO_ENABLED=1 go test -tags ricemath_capi -run '^$' -bench . -benchtime 1x ./...)
step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  (cd go && CGO_ENABLED=0 GOOS="${pair%/*}" GOARCH="${pair#*/}" go build ./...)
done
(cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)
step "Go: the module alone (a copy of go/ outside the repository)"
tmp=$(mktemp -d)
git archive --format=tar --output="$tmp/go.tar" HEAD go
tar -xf "$tmp/go.tar" -C "$tmp"
(cd "$tmp/go" && unset RICEMATH_REPO_TESTS && export CGO_ENABLED=0 &&
  test "$(go list -m)" = ricemath.com/unitary &&
  go build ./... && go vet ./... && go test -count=1 ./... && go mod tidy -diff)
rm -rf "$tmp"
PERL_FILES=$(find perl \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name 'Makefile.PL' \) -type f 2>/dev/null | sort || true)
step "Perl: perl -c and podchecker (perl/)"
if [ -z "$PERL_FILES" ]; then echo "SKIPPED: no Perl files"
else
  for f in $PERL_FILES; do perl -Iperl/lib -c "$f"; done
  for f in $(echo "$PERL_FILES" | grep '[.]pm$' || true); do
    pod_out=$(podchecker -warnings -warnings "$f" 2>&1) || { printf '%s\n' "$pod_out"; exit 1; }
    case "$pod_out" in *"*** WARNING"*|*"*** ERROR"*) printf '%s\n' "$pod_out"; exit 1 ;; *) ;; esac
  done
fi
step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
if [ -n "$PERL_FILES" ]; then
  perlcritic --profile perl/.perlcriticrc $PERL_FILES
  bad_critic=$(grep -nE '##[[:space:]]*no[[:space:]]+critic' $PERL_FILES | grep -vE '## no critic \([A-Za-z]+(::[A-Za-z]+)+\) -- .+' || true)
  if [ -n "$bad_critic" ]; then printf '%s\n' "$bad_critic"; echo "a ## no critic line needs a named policy and a reason after ' -- '"; exit 1; fi
fi
step "Perl: perltidy -st shows no change"
if [ -n "$PERL_FILES" ]; then
  for f in $PERL_FILES; do perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -; done
fi
step "Perl: tests under prove"
cargo build --offline --locked $J --release -p ricemath-unitary-capi
mkdir -p target/perl
cargo run --offline --locked $J --quiet -p ricemath-unitary-wasm --example fixture_results > target/perl/fixture_results.tsv
RICEMATH_UNITARY_LIB="$PWD/target/release/libricemath_unitary_capi.so" RICEMATH_UNITARY_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -I perl/lib -r perl/t
step "Perl: standalone CPAN tarball test"
PERL_SRC=$(mktemp -d)
PERL_OUT=$(mktemp -d)
cp -R perl/. "$PERL_SRC/"
(cd "$PERL_SRC" && perl Makefile.PL && make distcheck && make dist) || fail "perl dist build failed"
tar -xzf "$PERL_SRC/Math-RiceMath-Unitary-v0.1.2.tar.gz" -C "$PERL_OUT"
(cd "$PERL_OUT/Math-RiceMath-Unitary-v0.1.2" && perl Makefile.PL && RICEMATH_UNITARY_LIB="$OLDPWD/target/release/libricemath_unitary_capi.so" make test) || fail "standalone tarball test failed"
step "Fortran: fpm builds and tests fortran/ against the C library"
FORTRAN_ROOT="$PWD"
(cd fortran && RICEMATH_UNITARY_RESULTS="$FORTRAN_ROOT/target/perl/fixture_results.tsv" LIBRARY_PATH="$FORTRAN_ROOT/target/release" LD_LIBRARY_PATH="$FORTRAN_ROOT/target/release" fpm test) || fail "Fortran tests failed"
step "COBOL: GnuCOBOL builds and tests cobol/ against the C library"
RICEMATH_UNITARY_RESULTS="$PWD/target/perl/fixture_results.tsv" bash cobol/run_tests.sh || fail "COBOL tests failed"
step "R: header copy equals the C header, install, testthat replay"
cmp capi/include/ricemath_unitary.h r/src/ricemath_unitary.h || fail "r/src/ricemath_unitary.h differs from capi/include/ricemath_unitary.h"
R_SRC=$(mktemp -d)
R_LIB=$(mktemp -d)
cp -R r/. "$R_SRC/"
"$R_CMD" CMD INSTALL --library="$R_LIB" "$R_SRC" || fail "R package install failed"
export RICEMATH_UNITARY_LIB="$PWD/target/release/libricemath_unitary_capi.so"
export RICEMATH_UNITARY_RESULTS="$PWD/target/perl/fixture_results.tsv"
R_LIBS="$R_LIB" "$RSCRIPT" -e 'library(testthat); library(ricemathunitary); res <- as.data.frame(test_dir("r/tests/testthat", reporter = "summary", stop_on_failure = TRUE, package = "ricemathunitary", load_package = "installed")); if (sum(res$failed) > 0 || any(res$error)) quit(status = 1)' || fail "R tests failed"
unset RICEMATH_UNITARY_LIB RICEMATH_UNITARY_RESULTS
step "MATLAB: generated files match the C header"
python3 -I tools/matlab/gen_mex.py --check
step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
python3 -I - <<'PYMAT'
import pathlib
import re
for path in pathlib.Path("matlab").rglob("*.m"):
    for line in path.read_text().splitlines():
        if "mh:ignore_style" in line and not re.search(r"mh:ignore_style -- \S", line):
            raise SystemExit(f"{path}: style exception needs a reason")
        if "pragma Justify" in line and not re.search(r'Justify\(mh_metric, "[^"]+", "[^" ]', line):
            raise SystemExit(f"{path}: metric exception needs a reason")
PYMAT
for tool in mh_style mh_lint mh_metric; do
  mode=--brief; if "$tool" --help | grep -q -- --ci; then mode=--ci; fi
  "$tool" --single "$mode" matlab/
done
step "MATLAB: MEX gateway C lint"
M_INC="-Icapi/include -Imatlab/src -Imatlab/generated"; M_SYS=$(mkoctfile -p OCTINCLUDEDIR)
M_WARN="-Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer"
gcc -std=c99 $M_WARN $M_INC -isystem "$M_SYS" -c matlab/src/mex_core.c -o /dev/null
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 $M_INC -isystem "$M_SYS"
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $M_INC -i"$M_SYS" matlab/src/mex_core.c
step "MATLAB: mkoctfile --mex build and Octave tests"
cargo build --offline --locked $J --release -p ricemath-unitary-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_unitary_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_unitary_mex.mex
cargo run --offline --locked $J --quiet -p ricemath-unitary-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_UNITARY_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
step "Excel: functions.json matches the JSDoc"
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs functions-json --check
else echo "SKIPPED: excel/tools/addin.mjs is not present"; fi
step "Excel: tsc --strict --noEmit"
tsc -p excel/tsconfig.json --noEmit
[ -d "$JS_TOOLS/node_modules/@types/node" ] || fail "required Office.js tool @types/node is not installed"
tsc --strict --noEmit --target ES2022 --module NodeNext --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts
step "Excel: eslint (typescript-eslint strict) and prettier --check"
while IFS= read -r -d '' f; do
  awk '
    /eslint-disable/ && !/^[[:space:]]*\/\/ eslint-disable-next-line [@a-zA-Z0-9_][@a-zA-Z0-9_\/, -]* -- [^[:space:]]/ {
      print FILENAME ":" FNR ": eslint-disable needs named rules and a reason after --"; bad = 1
    }
    END { exit bad }
  ' "$f"
done < <(find excel -type f \( -name '*.ts' -o -name '*.mjs' \) -print0)
[ -d "$JS_TOOLS/node_modules/typescript-eslint" ] || fail "required Office.js tool typescript-eslint is not installed"
require_tool eslint
require_tool prettier
eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
prettier --config excel/package.json --check excel
step "Excel: manifest check"
if [ -f excel/manifest.xml ]; then
  node excel/tools/addin.mjs check-manifest
else echo "SKIPPED: excel/manifest.xml is not present"; fi
step "Excel: custom functions under Node over the wasm module"
RICEMATH_UNITARY_WASM="$PWD/target/wasm/ricemath_unitary_wasm.wasm" RICEMATH_UNITARY_RESULTS="$PWD/target/wasm/fixture_results.tsv" node --experimental-strip-types --test excel/tests/*.test.ts
step "Excel: add-in build"
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs build target/excel/dist
else echo "SKIPPED: excel/tools/addin.mjs is not present"; fi
XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Icapi/include -Iexcel-xll/src"
step "XLL: capi static library (windows-gnu)"
cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-unitary-capi
step "XLL: cross build with -Werror"
mkdir -p target/xll
NATIVE=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-unitary-capi --crate-type staticlib -- --print native-static-libs 2>&1 | sed -n 's/.*native-static-libs: //p' | tail -1)
NATIVE=${NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
XLL_LIB="target/$XLL_TARGET/release/libricemath_unitary_capi.a"
"$XLL_CC" $XLL_FLAGS -static-libgcc -shared excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o target/xll/ricemath_unitary.xll
"$XLL_CC" $XLL_FLAGS excel-xll/tests/harness.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe
step "XLL: clang-tidy and cppcheck"
XLL_SYSTEM=$("$XLL_CC" -print-sysroot)/include
if [ ! -f "$XLL_SYSTEM/windows.h" ]; then XLL_SYSTEM="/usr/$($XLL_CC -dumpmachine)/include"; fi
clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c -- --target=x86_64-w64-mingw32 -std=c11 -Icapi/include -Iexcel-xll/src -isystem "$XLL_SYSTEM"
cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c
step "XLL: UDF harness under wine"
cargo run --offline --locked $J --quiet -p ricemath-unitary-wasm --example fixture_results > target/xll/fixture_results.tsv
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_unitary.xll target/xll/fixture_results.tsv tests/fixtures
step "ARM64 prerequisite regression tests"
node --test tests/neon_gate.mjs
step "ARM64 NEON: optimized rounding stress test under QEMU"
cargo test --offline --locked $J --release --target aarch64-unknown-linux-gnu --features simd --test batch stress_lanes_both_floats -- --test-threads=1
step "Kotlin package tests"
if [ -f kotlin/gate.sh ]; then bash kotlin/gate.sh; else echo "Kotlin: no kotlin/gate.sh, the package is in preparation"; fi
step "PHP package tests"
if [ -f php/gate.sh ]; then bash php/gate.sh; else echo "PHP: no php/gate.sh, the package is in preparation"; fi
step "Swift package tests"
if [ -f swift/gate.sh ]; then bash swift/gate.sh; else echo "Swift: no swift/gate.sh, the package is in preparation"; fi
step "Visual Basic package tests"
if [ -f vb/gate.sh ]; then bash vb/gate.sh; else echo "Visual Basic: no vb/gate.sh, the package is in preparation"; fi
# A step of a task is a file of its own: tools/gate.d/NN-WRITER.sh, in the order of the numbers. It runs in a shell of its own.
for part in tools/gate.d/[0-9][0-9]-*.sh; do
    [ -f "$part" ] || continue
    (. "./$part")
done
printf '\nGATE GREEN\n'
