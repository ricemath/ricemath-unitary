Feature: pyo3 package of pyrmathunitary
  The extension module pyrmathunitary._native_pyo3 is a Cargo package outside the root workspace.
  Its exception classes are equal to the classes of the ctypes layer (python/pyrmathunitary/_native.py).
  The scenarios are proved by python/tests/test_bdd_pyo3_package.py (plain pytest, one test per scenario).

  Scenario: pyo3 package is outside the root workspace
    Given the root Cargo.toml
    When cargo metadata runs at the repository root
    Then python/pyo3 is not a workspace member and the workspace exclude list contains "python/pyo3"

  Scenario: pyo3 manifest is pinned and linted
    Given python/pyo3/Cargo.toml
    When it is parsed
    Then crate-type is ["cdylib"], pyo3 has one exact pinned version with abi3-py311 and extension-module, and the lint tables are equal to the root lint tables

  Scenario: pyo3 error classes match the ctypes error classes
    Given the built module
    When pyrmathunitary._native_pyo3 is imported
    Then each exception class of the ctypes layer exists in it with the same name, base class names, field names and status number

  Scenario: each status maps to the same error class
    Given each C status number
    When the pyo3 module raises the error for that status
    Then the exception class name and status field are equal to the ones the ctypes layer raises for that status

  Scenario: pyo3 crate has no unsafe code and no numpy crate
    Given the source tree python/pyo3/src
    When it is compiled
    Then #![forbid(unsafe_code)] is present in the crate root and Cargo.lock lists no numpy crate
