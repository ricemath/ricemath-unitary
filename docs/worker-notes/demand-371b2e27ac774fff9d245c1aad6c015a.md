I will inspect the existing assistant metadata implementation and the Python gate environment.
I will repair the reported package import failure without changing the task plan or core library.
I will run focused tests with mw-test where available; the full gate is reserved for merge tests.
Confirmed that python3 -I ignores the PYTHONPATH assigned by the assistant gate fragment; added a focused Node regression that executes both checker modes through that fragment.
The regression reproduced ModuleNotFoundError before the fix. Removed -I from both assistant checker calls; added a gate part for regression tests and made the resource test independent of its working directory so it can also verify the installed wheel under isolated Python.
Native C library build passed offline with two jobs. Ruff and shell syntax checks passed; building the Python wheel offline before running the focused regression and installed-resource checks.
The checker now imports successfully without isolated mode. The wheel-resource regression uses isolated Python deliberately so the installed package supplies assistant.json rather than the source directory.
Both checker modes passed: 55 functions and 30 questions. The offline wheel build is still compiling its pyo3 dependencies; the focused regression will run once the wheel is installed locally.
The offline abi3 wheel built and installed successfully. Running mw-test tests/assistant_gate.mjs checks both source checker modes and importlib.resources against the installed wheel; the full gate remains reserved for merge tests as instructed.
Complete: mw-test tests/assistant_gate.mjs passed both tests in 1.62 seconds; checker self-test and normal mode each validated 55 functions and 30 questions. Ruff, Python formatting, Node and shell syntax, and git diff --check passed. Full gate was not run because this session reserves it for merge tests.
