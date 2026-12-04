% EXAMPLE Gates, Weyl coordinates, KAK, fidelity, and a two-output error.
% Copyright (c) 2026 Kevin J. Rice
x = ricemath.unitary.rx(0.5);
gate = ricemath.unitary.canonical_gate(0.1, 0.2, 0.3);
coords = ricemath.unitary.weyl_coordinates(gate.m);
kak = ricemath.unitary.kak_decompose(gate.m);
flat = reshape(transpose(x.m), 1, []);
identity = reshape(transpose(eye(2)), 1, []);
fidelity = ricemath.unitary.process_fidelity(2, flat, identity);
[empty_result, err] = ricemath.unitary.process_fidelity(17, flat, identity);
fprintf('rx: %.12g %.12g %.12g %.12g\n', ...
        real(x.m(1, 1)), imag(x.m(1, 1)), real(x.m(1, 2)), imag(x.m(1, 2)));
fprintf('weyl: %.12g %.12g %.12g\n', coords(1), coords(2), coords(3));
fprintf('kak: %.12g %.12g %.12g %.12g\n', ...
        kak.phase, kak.c(1), kak.c(2), kak.c(3));
fprintf('process fidelity: %.12g\n', fidelity);
fprintf('error: %.12g %.12g %s %s %s\n', ...
        err.status, err.code, err.kind_name, err.field, err.reason);
if ~isempty(empty_result)
    error('ricemath:pkg:example', 'error result was not empty');
end
