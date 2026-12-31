I will inspect the existing assistant metadata implementation and the Python gate environment.
I will repair the reported package import failure without changing the task plan or core library.
I will run focused tests with mw-test where available; the full gate is reserved for merge tests.
Confirmed that python3 -I ignores the PYTHONPATH assigned by the assistant gate fragment; added a focused Node regression that executes both checker modes through that fragment.
The regression reproduced ModuleNotFoundError before the fix. Removed -I from both assistant checker calls; added a gate part for regression tests and made the resource test independent of its working directory so it can also verify the installed wheel under isolated Python.
Native C library build passed offline with two jobs. Ruff and shell syntax checks passed; building the Python wheel offline before running the focused regression and installed-resource checks.
