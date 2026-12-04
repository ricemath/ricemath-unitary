function result = magic_basis(u)
% MAGIC_BASIS Evaluate the C library magic_basis function.
% Usage: result = ricemath.unitary.magic_basis(u).
%   u: matrix (dimensionless), single or double.
% Output: numeric value or struct with C field names; batch shape preserved.
% Errors: ricemath:unitary:<C kind>, with the C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_unitary_call('magic_basis', [-4], u);
end
