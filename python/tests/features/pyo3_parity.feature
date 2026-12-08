Feature: The pyo3 module has every public function of the ctypes layer
  The tests are plain pytest tests in python/tests/test_bdd_pyo3_parity.py, one per scenario.

  Scenario: every ctypes name exists in pyo3
    Given the ctypes layer and the pyo3 module
    When their public names are compared
    Then each public function name of the ctypes layer exists in the pyo3 module

  Scenario: signatures are equal
    Given each public function
    When its signature is read in both layers
    Then the parameter names, order, kinds and defaults are equal

  Scenario: f64 and f32 forms are present
    Given each function that the ctypes layer has in f64 and f32 forms
    When the pyo3 module is inspected
    Then it has both forms with the same names

  Scenario: same bad input raises the same error class
    Given each function and an input that the ctypes layer rejects
    When the same input goes to the pyo3 function
    Then the raised exception class and status field are equal to the ctypes ones

  Scenario: buffer protocol inputs give equal bits
    Given a slice input as bytes, array.array and memoryview
    When each function is called in both layers with the same sample input
    Then the results are equal bit for bit

  Scenario: stubs match the pyo3 module
    Given the .pyi stubs
    When they are compared with the pyo3 module
    Then each public name of the module is in the stubs with the same parameters and defaults
