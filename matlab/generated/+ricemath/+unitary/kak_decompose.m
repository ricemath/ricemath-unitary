function result = kak_decompose(u)
% KAK_DECOMPOSE Evaluate the C library kak_decompose function.
% Usage: result = ricemath.unitary.kak_decompose(u).
%   u: matrix (dimensionless), single or double.
% Output: numeric value or struct with C field names; batch shape preserved.
% Errors: ricemath:unitary:<C kind>, with the C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_unitary_call('kak_decompose', [-4], u);
end
