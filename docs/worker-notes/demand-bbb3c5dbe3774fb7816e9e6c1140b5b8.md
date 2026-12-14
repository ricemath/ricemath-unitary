Loader lives in perl/lib/.../Unitary/FFI.pm (not Unitary.pm); I rewrote it there with find_library and library_names.
Added Changes, LICENSE, README.md, t/01-smoke.t, MANIFEST entries, Makefile.PL resources, gate.sh tarball step.
Tests 20-page.t (no 20-docs/21-dist exist) and 10-replay.t skip outside a checkout.
FFI::Platypus is not installed in this sandbox, so no Perl test could run here; the gate was not run.
