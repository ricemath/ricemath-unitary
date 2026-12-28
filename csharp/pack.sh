#!/usr/bin/env bash
# Packs RiceMath.Unitary into target/csharp/pkg, checks the metadata, then builds and runs the fixture replay
# against that package with no other package source and no library variable. Run by tools/gate.sh and nuget.yml.
# Usage: csharp/pack.sh [native-dir]   native-dir holds <rid>/native/<library file> for each platform;
# with no argument the library of this platform in target/release is used.
set -euo pipefail
cd "$(dirname "$0")/.."
out="$PWD/target/csharp"
command -v dotnet >/dev/null 2>&1 || { echo "csharp/pack.sh: required tool dotnet is not installed" >&2; exit 1; }
export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 DOTNET_SKIP_FIRST_TIME_EXPERIENCE=1
unset RICEMATH_UNITARY_LIB LD_LIBRARY_PATH DYLD_LIBRARY_PATH

version=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)
[ -n "$version" ] || { echo "csharp/pack.sh: no version in Cargo.toml" >&2; exit 1; }
proj_version=$(sed -n 's|.*<Version>\(.*\)</Version>.*|\1|p' csharp/src/RiceMath.Unitary.csproj)
[ "$proj_version" = "$version" ] || { echo "csharp/pack.sh: csproj version $proj_version differs from Cargo.toml $version" >&2; exit 1; }

native="${1:-}"
if [ -z "$native" ]; then
  case "$(uname -s)-$(uname -m)" in
    Linux-x86_64) rid=linux-x64; file=libricemath_unitary_capi.so ;;
    Linux-aarch64|Linux-arm64) rid=linux-arm64; file=libricemath_unitary_capi.so ;;
    Darwin-x86_64) rid=osx-x64; file=libricemath_unitary_capi.dylib ;;
    Darwin-arm64) rid=osx-arm64; file=libricemath_unitary_capi.dylib ;;
    MINGW*-x86_64|MSYS*-x86_64) rid=win-x64; file=ricemath_unitary_capi.dll ;;
    *) echo "csharp/pack.sh: unknown platform $(uname -s)-$(uname -m)" >&2; exit 1 ;;
  esac
  [ -f "target/release/$file" ] || { echo "csharp/pack.sh: build the C library first (target/release/$file)" >&2; exit 1; }
  native="$out/native"
  rm -rf "$native"
  mkdir -p "$native/$rid/native"
  cp "target/release/$file" "$native/$rid/native/"
fi
native="$(cd "$native" && pwd)"

rm -rf "$out/pkg" "$out/pkgtest" "$out/pkgcache"
mkdir -p "$out/pkg" "$out/pkgtest"
dotnet pack csharp/src/RiceMath.Unitary.csproj -c Release -p:NativeDir="$native" -o "$out/pkg"
nupkg="$out/pkg/RiceMath.Unitary.$version.nupkg"
[ -f "$nupkg" ] || { echo "csharp/pack.sh: $nupkg was not made" >&2; exit 1; }

# Metadata and contents of the package.
rids=$(cd "$native" && ls)
# shellcheck disable=SC2086
python3 -I csharp/tools/check_package.py "$nupkg" Cargo.toml $rids

# Replay against the package: the local folder is the only package source.
cp csharp/tests/*.cs csharp/tests/RiceMath.Unitary.Tests.csproj "$out/pkgtest/"
dotnet restore "$out/pkgtest/RiceMath.Unitary.Tests.csproj" -p:PackageVersionUnderTest="$version" -p:RestoreSources="$out/pkg" -p:RestorePackagesPath="$out/pkgcache"
dotnet build "$out/pkgtest/RiceMath.Unitary.Tests.csproj" --no-restore -warnaserror -p:PackageVersionUnderTest="$version" -o "$out/pkgtest/out"
dotnet "$out/pkgtest/out/RiceMath.Unitary.Tests.dll"
