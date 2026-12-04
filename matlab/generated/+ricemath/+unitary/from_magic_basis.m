function result = from_magic_basis(y)
% FROM_MAGIC_BASIS Evaluate the C library from_magic_basis function.
% Usage: result = ricemath.unitary.from_magic_basis(y).
%   y: matrix (dimensionless), single or double.
% Output: numeric value or struct with C field names; batch shape preserved.
% Errors: ricemath:unitary:<C kind>, with the C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_unitary_call('from_magic_basis', [-4], y);
end
