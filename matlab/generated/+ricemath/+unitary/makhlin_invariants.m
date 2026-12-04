function result = makhlin_invariants(u)
% MAKHLIN_INVARIANTS Evaluate the C library makhlin_invariants function.
% Usage: result = ricemath.unitary.makhlin_invariants(u).
%   u: matrix (dimensionless), single or double.
% Output: numeric value or struct with C field names; batch shape preserved.
% Errors: ricemath:unitary:<C kind>, with the C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_unitary_call('makhlin_invariants', [-4], u);
end
