I will inspect the pinned base and current sdist gate/workflows.
I will add only missing helper, workflow wiring, and focused tests.
I will run focused checks and the declared gate where practical.
Base had inline sdist in gate and workflow; no platform-wheels.yml exists.
Added shared builder, routed both callers, and tightened archive/workflow checks.
Next: run focused Rust test and inspect diff; then run gate if tools permit.
Focused workflow test passes; shell syntax check passes.
Next: run declared gate to exercise real source archive and restoration checks.
