function varargout = canonical_gate(a, b, c)
% CANONICAL_GATE Evaluate canonical_gate.
% Usage: result = canonical_gate(a, b, c).
% a: real radians. Single/double.
% b: real radians. Single/double.
% c: real radians. Single/double.
% Output: numeric or C-field struct.
% [result, err] returns C errors as data; batch shape retained.
% Errors: ricemath:unitary:<kind> with C field, reason and status.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_unitary_call('canonical_gate', [0 0 0], a, b, c);
end
