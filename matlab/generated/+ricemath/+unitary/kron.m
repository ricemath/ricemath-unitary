function result = kron(a, b)
% KRON Evaluate the C library kron function.
% Usage: result = ricemath.unitary.kron(a, b).
%   a: matrix (dimensionless), single or double.
%   b: matrix (dimensionless), single or double.
% Output: numeric value or struct with C field names; batch shape preserved.
% Errors: ricemath:unitary:<C kind>, with the C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_unitary_call('kron', [-2 -2], a, b);
end
