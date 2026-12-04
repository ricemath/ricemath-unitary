function result = canonical_gate(a, b, c)
% CANONICAL_GATE Evaluate the C library canonical_gate function.
% Usage: result = ricemath.unitary.canonical_gate(a, b, c).
% a: real radians. Single/double.
% b: real radians. Single/double.
% c: real radians. Single/double.
% Output: numeric value or struct with C field names; batch shape preserved.
% Errors: ricemath:unitary:<C kind>, with the C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_unitary_call('canonical_gate', [0 0 0], a, b, c);
end
