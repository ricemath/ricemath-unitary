function result = operator_schmidt_from_weyl(c)
% OPERATOR_SCHMIDT_FROM_WEYL Evaluate the C library operator_schmidt_from_weyl function.
% Usage: result = ricemath.unitary.operator_schmidt_from_weyl(c).
%   c: real radians, single or double.
% Output: numeric value or struct with C field names; batch shape preserved.
% Errors: ricemath:unitary:<C kind>, with the C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_unitary_call('operator_schmidt_from_weyl', [3], c);
end
