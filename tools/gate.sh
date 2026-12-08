#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$PATH:$HOME/.local/go/bin:$HOME/go/bin:$HOME/perl5/bin"
PATH="$JS_TOOLS/node_modules/.bin:$PATH"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
cd "$(dirname "$0")/.."
export CARGO_NET_OFFLINE=true
J="-j 2"

step() { printf '\n== %s\n' "$*"; }
fail() { echo "gate: ERROR: $*" >&2; exit 1; }
require_tool() { command -v "$1" >/dev/null 2>&1 || fail "required tool $1 is not installed"; }
require_target() {
  local installed
  installed=$(rustup target list --installed 2>/dev/null) || fail "cannot list installed Rust targets"
  printf '%s\n' "$installed" | grep -qx "$1" || fail "required Rust target $1 is not installed (rustup target add $1)"
}

for tool in c++ cargo cc clang-tidy cppcheck g++ gcc go gofumpt goimports golangci-lint mh_lint mh_metric mh_style mkoctfile node octave perl perlcritic perltidy podchecker prove python3 ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc; do
  require_tool "$tool"
done
for target in thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu; do
  require_target "$target"
done
perl -MFFI::Platypus -e1 >/dev/null 2>&1 || fail "required Perl module FFI::Platypus is missing"
perl -MTest2::V0 -e1 >/dev/null 2>&1 || fail "required Perl module Test2::V0 is missing"
python3 -c 'import pytest' >/dev/null 2>&1 || fail "required Python module pytest is missing"
cargo fmt --version >/dev/null 2>&1 || fail "required Rust component rustfmt is missing"
cargo clippy --version >/dev/null 2>&1 || fail "required Rust component clippy is missing"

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

step "wheels.yml: PyPI publish job (tag trigger, needs, environment, id-token, version check)"
python3 -I - <<'PYPUBLISH'
import pathlib
import re


def require(condition, message):
    if not condition:
        raise SystemExit(f"wheels.yml: {message}")


text = pathlib.Path(".github/workflows/wheels.yml").read_text(encoding="utf-8")
lines = text.splitlines()
top = [line for line in lines if line and not line[0].isspace() and not line.startswith("#")]
require(top[0] == "name: wheels", "name must be wheels")
# Triggers: py-v* tags and workflow_dispatch only; no v* tag trigger.
on_block = []
inside = False
for line in lines:
    if line == "on:":
        inside = True
        continue
    if inside and line and not line[0].isspace():
        break
    if inside:
        on_block.append(line)
on_text = "\n".join(on_block)
require(re.search(r'tags:\s*\["py-v\*"\]', on_text) is not None, "trigger must be tags py-v*")
require('"v*"' not in on_text and "'v*'" not in on_text and "- v*" not in on_text, "no v* tag trigger may remain")
require(re.search(r"^\s*workflow_dispatch:", on_text, re.M) is not None, "workflow_dispatch trigger is required")
# Split the jobs by their two-space keys.
jobs = {}
current = None
in_jobs = False
for line in lines:
    if line == "jobs:":
        in_jobs = True
        continue
    if not in_jobs:
        continue
    match = re.fullmatch(r"  ([a-z][a-z0-9_-]*):", line)
    if match:
        current = match.group(1)
        jobs[current] = []
        continue
    if current is not None:
        jobs[current].append(line)
require("publish" in jobs, "job publish is missing")
publish = "\n".join(jobs["publish"])
build_jobs = [name for name in jobs if name != "publish"]
require(build_jobs, "build jobs are missing")
needs = re.search(r"^    needs:\s*(.+)$", publish, re.M)
require(needs is not None, "publish must declare needs")
needed = re.findall(r"[A-Za-z0-9_-]+", needs.group(1))
require(needed and set(needed) <= set(build_jobs) and set(build_jobs) <= set(needed) | set(build_jobs),
        "publish must need the build jobs")
require(set(needed) == set(build_jobs), "publish needs must list every build job")
require("refs/tags/py-v" in publish, "publish must run only on refs/tags/py-v")
require(re.search(r"^      name: pypi$", publish, re.M) is not None, "publish environment must be pypi")
require("url: https://pypi.org/p/pyrmathunitary" in publish, "publish environment url must name pyrmathunitary")
require(re.search(r"^      id-token: write$", publish, re.M) is not None, "publish must have id-token: write")
for name in build_jobs:
    require("id-token" not in "\n".join(jobs[name]), f"job {name} must not have id-token")
require("id-token" not in text.split("jobs:")[0], "id-token must not be set at the top level")
require("pattern: wheels-*" in publish and "merge-multiple: true" in publish,
        "publish must download the wheels-* artifacts into one folder")
require("python/pyproject.toml" in publish and "tag" in publish, "publish must check the version against the tag")
require("packages-dir: dist" in publish, "publish must upload dist")
require("pypa/gh-action-pypi-publish@" in publish, "publish must use pypa/gh-action-pypi-publish")
require("pyrmathunitary-" in publish, "publish must check the file names")
print("wheels.yml publish job ok")
PYPUBLISH

if [ -n "${GATE_PINS_ONLY:-}" ]; then echo "pins ok"; exit 0; fi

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

step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "each public function is in a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py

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

step "validation report is current"
cargo run --offline --locked $J --example validation_report | diff - docs/validation-report.json

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf

step "C library: header is generated"
python3 -I tools/gen_capi.py --check
step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-unitary-capi
mkdir -p target/capi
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
step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build (f64 and f32)"
cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-unitary-wasm
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_unitary_wasm.wasm target/wasm/ricemath_unitary_wasm.wasm
node wasm/tests/check-types.mjs target/wasm/ricemath_unitary_wasm.wasm
cargo run --offline --locked $J --quiet -p ricemath-unitary-wasm --example fixture_results > target/wasm/fixture_results.tsv
node wasm/tests/replay.mjs target/wasm/ricemath_unitary_wasm.wasm < target/wasm/fixture_results.tsv
step "WebAssembly: example of docs/wasm.md, output as in the document"
node wasm/js/example.mjs target/wasm/ricemath_unitary_wasm.wasm > target/wasm/example.actual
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
if git grep -n -I -P "${a}(?!ath)|${b}(?!ATH)" -- . ':!.git-msg'; then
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
cargo metadata --offline --locked --no-deps --format-version 1 > target/pyo3/metadata.json
step "Python: package tests under pytest (ctypes over the C library)"
mkdir -p target/python
cargo run --offline --locked $J --quiet -p ricemath-unitary-wasm --example fixture_results > target/python/fixture_results.tsv
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_UNITARY_PYO3="$PWD/target/pyo3/release/lib_native_pyo3.so" RICEMATH_UNITARY_METADATA="$PWD/target/pyo3/metadata.json" RICEMATH_UNITARY_LIB="$PWD/target/release/libricemath_unitary_capi.so" RICEMATH_UNITARY_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider --ignore=python/tests/test_bdd_pyo3_wheel.py python/tests
step "Python: maturin wheel build, install, pyo3 module check and replay"
command -v maturin >/dev/null 2>&1 || fail "required tool maturin is missing (pyo3 wheel build)"
rm -rf target/wheels target/wheel-venv target/wheel-run
mkdir -p target/wheels target/wheel-run
(cd python && maturin build --quiet --release --offline --locked -i python3 --target-dir ../target/pyo3-wheel -o ../target/wheels)
wheels=(target/wheels/*.whl)
[ "${#wheels[@]}" = 1 ] || fail "expected exactly one wheel in target/wheels: ${wheels[*]}"
wheel_file="$PWD/${wheels[0]}"
case "$(basename "$wheel_file")" in
  pyrmathunitary-0.1.0-cp311-abi3-*.whl) ;;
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
export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=
step "Go: build, vet, standard library only (go/)"
test ! -e go/go.sum
! grep -q '^require' go/go.mod || exit 1
(cd go && go build ./... && go vet ./...)
step "Go: gofumpt -l and goimports -l print nothing"
for tool in gofumpt goimports; do
  out=$("$tool" -l go)
  if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
done
step "Go: staticcheck and golangci-lint"
(cd go && staticcheck ./...)
(cd go && golangci-lint run ./...)
step "Go: tests with the race detector, benchmarks once"
(cd go && CGO_ENABLED=1 go test -race -count=1 ./... && CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...)
step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  (cd go && CGO_ENABLED=0 GOOS="${pair%/*}" GOARCH="${pair#*/}" go build ./...)
done
(cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)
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
printf '\nGATE GREEN\n'
