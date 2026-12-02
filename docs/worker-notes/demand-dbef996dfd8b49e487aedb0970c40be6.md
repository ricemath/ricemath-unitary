Implement the Go fixture replay helper and Weyl chamber reduction in the three assigned Go files.
Read the plan and Rust reference helpers first; preserve their operation order and tolerances.
Write and run failing tests before implementation, then exercise deliberate replay perturbations.
Run the focused race tests and project gate; leave git writes to the launcher.
Read the Rust chamber method and shared replay formulas; added chamber tests first and ran them to establish missing-symbol failure before implementing the reduction.
The test-first run failed on missing WeylChamber and replay symbols as expected; implemented the reduction and generic replay, and started focused race verification.
Implemented route O/X bounds and chamber step identity tests using independent Pauli-matrix exponentials; now checking race tests and Go lint before adding replay rejection checks and reducing file size to the row limit.
