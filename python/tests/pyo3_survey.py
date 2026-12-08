# Copyright 2026 Kevin J. Rice
"""Print the backend, the public names with signatures, and the error classes of one import.

test_bdd_pyo3_wheel.py runs this module in a new process; PYRMATHUNITARY_SURVEY selects the mode.
"""

import importlib
import importlib.util
import inspect
import json
import os
import sys

mode = os.environ["PYRMATHUNITARY_SURVEY"]
if mode == "none":
    # A None entry makes the import raise ImportError, as Python documents for sys.modules.
    sys.modules["pyrmathunitary._native_pyo3"] = None  # type: ignore[assignment]
elif mode != "installed":
    spec = importlib.util.spec_from_file_location("pyrmathunitary._native_pyo3", mode)
    if spec is None or spec.loader is None:
        print("cannot load pyrmathunitary._native_pyo3 from", mode, file=sys.stderr)
        sys.exit(2)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    sys.modules["pyrmathunitary._native_pyo3"] = module
u = importlib.import_module("pyrmathunitary")

names = {}
for n in u.__all__:
    value = getattr(u, n)
    if n.islower() and callable(value):
        # Compare names, kinds and defaults; the pyo3 module carries its types in the .pyi stub.
        signature = inspect.signature(value)
        empty = inspect.Signature.empty
        bare = [p.replace(annotation=empty) for p in signature.parameters.values()]
        names[n] = str(signature.replace(parameters=bare, return_annotation=empty))
    elif isinstance(value, type) and issubclass(value, BaseException):
        names[n] = [c.__name__ for c in value.__mro__]
    else:
        names[n] = type(value).__name__
native = sys.modules.get("pyrmathunitary._native_pyo3")
print(json.dumps([u.BACKEND, names, getattr(native, "__file__", None), u.__version__]))
