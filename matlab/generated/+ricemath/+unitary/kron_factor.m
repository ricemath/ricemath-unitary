function result = kron_factor(u)
% KRON_FACTOR Evaluate the C library kron_factor function.
% Usage: result = ricemath.unitary.kron_factor(u).
%   u: matrix (dimensionless), single or double.
% Output: numeric value or struct with C field names; batch shape preserved.
% Errors: ricemath:unitary:<C kind>, with the C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_unitary_call('kron_factor', [-4], u);
end
