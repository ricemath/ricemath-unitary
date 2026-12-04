function result = special_unitary(u)
% SPECIAL_UNITARY Evaluate the C library special_unitary function.
% Usage: result = ricemath.unitary.special_unitary(u).
%   u: matrix (dimensionless), single or double.
% Output: numeric value or struct with C field names; batch shape preserved.
% Errors: ricemath:unitary:<C kind>, with the C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_unitary_call('special_unitary', [-4], u);
end
