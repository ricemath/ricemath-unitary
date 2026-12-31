step "assistant: descriptions, examples and search words of the functions"
RICEMATH_UNITARY_LIB="$PWD/target/release/libricemath_unitary_capi.so" PYTHONPATH=python python3 -I tools/check_assistant.py pyrmathunitary --self-test
RICEMATH_UNITARY_LIB="$PWD/target/release/libricemath_unitary_capi.so" PYTHONPATH=python python3 -I tools/check_assistant.py pyrmathunitary
