# demand-9ce7824e notes
Task: chamber_large_cancelling_boundary_terminates fails under qemu (aarch64, s390x, riscv64).
Plan: read the test at line 240, find whether it is a wall-clock timeout (qemu slow) or a real platform difference, fix it, run gate.
- cause: test re-execs itself via current_exe (no qemu runner/-L sysroot) with 500 ms wall budget; plan: in-process thread + recv_timeout
- fix applied; focused test passes on host, s390x, aarch64, riscv64gc under qemu; running gate
