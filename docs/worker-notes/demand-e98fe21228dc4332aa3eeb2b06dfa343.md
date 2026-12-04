I will add a harness check for the XLL guide before writing the guide.
I will document the registered functions, installation and unsigned-file unblock steps from repository sources.
I will add only the requested README bullet, validate example mismatch detection, and run the project gate.
The launcher owns commits; I will keep the requested changes on disk.
Read the XLL registration and ABI sources: 56 UDFs; the gate includes replay.c directly, so docs.c will use the same inclusion pattern. The Rust Windows target is absent; mingw-w64 and Wine are available.
Wrote docs.c first and wired it into the harness. The strict cross-compile found mingw printf and C11 array-qualifier issues; corrected both. Preparing a temporary host adapter to exercise the actual UDF source despite the missing Rust Windows target.
