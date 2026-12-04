function result = canonical_gate(a, b, c)
% CANONICAL_GATE Evaluate canonical_gate.
% Usage: result = canonical_gate(a, b, c).
% a: real radians. Single/double.
% b: real radians. Single/double.
% c: real radians. Single/double.
% Output: numeric or C-field struct; batch shape retained.
% Errors: ricemath:unitary:<kind> with C field, reason and status.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_unitary_call('canonical_gate', [0 0 0], a, b, c);
end
