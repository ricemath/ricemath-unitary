# Copyright 2026 Kevin J. Rice
"""Build the platform wheel: compile the Rust C library and place it in pyrmathunitary/_lib/."""

import os
import shutil
import sys
from pathlib import Path

from setuptools import setup
from setuptools.command.bdist_wheel import bdist_wheel
from setuptools.command.build_py import build_py
from setuptools.dist import Distribution

ROOT = Path(__file__).resolve().parent.parent
LIBRARIES = {
    "darwin": "libricemath_unitary_capi.dylib",
    "win32": "ricemath_unitary_capi.dll",
}


def library_name() -> str:
    """Return the shared library file name of the host platform."""
    return LIBRARIES.get(sys.platform, "libricemath_unitary_capi.so")


class BuildWithLibrary(build_py):
    """Run the cargo release build and copy the shared library into the build package."""

    def run(self) -> None:
        """Build the Python files, then add the C library to pyrmathunitary/_lib/."""
        super().run()
        cargo = shutil.which("cargo")
        if cargo is None:
            message = "cargo is required to build the pyrmathunitary wheel"
            raise RuntimeError(message)
        manifest = str(ROOT / "Cargo.toml")
        build = ["build", "--release", "--locked", "-p", "ricemath-unitary-capi"]
        self.spawn([cargo, *build, "--manifest-path", manifest])
        triple = os.environ.get("CARGO_BUILD_TARGET")
        release = (
            ROOT / "target" / triple / "release"
            if triple
            else ROOT / "target" / "release"
        )
        source = release / library_name()
        if not source.is_file():
            message = f"cargo did not produce {source}"
            raise FileNotFoundError(message)
        destination = Path(self.build_lib) / "pyrmathunitary" / "_lib"
        destination.mkdir(parents=True, exist_ok=True)
        shutil.copy2(source, destination / library_name())


class PlatformDistribution(Distribution):
    """Mark the distribution as platform specific: it carries a native library."""

    def has_ext_modules(self) -> bool:
        """Return True so the wheel gets a platform tag."""
        return True


class PlatformWheel(bdist_wheel):
    """Tag the wheel py3-none-<platform>: ctypes needs no Python ABI."""

    def get_tag(self) -> tuple[str, str, str]:
        """Keep the platform tag; use the generic Python and ABI tags."""
        _, _, platform = super().get_tag()
        return "py3", "none", platform


BUILD = ROOT / "target" / "python-build"
BUILD.mkdir(parents=True, exist_ok=True)

setup(
    distclass=PlatformDistribution,
    # Keep build output and egg-info in the ignored target/ folder, not in python/.
    options={"build": {"build_base": str(BUILD)}, "egg_info": {"egg_base": str(BUILD)}},
    cmdclass={"build_py": BuildWithLibrary, "bdist_wheel": PlatformWheel},
)
