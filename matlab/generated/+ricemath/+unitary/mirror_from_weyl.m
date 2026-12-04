function result = mirror_from_weyl(c)
% MIRROR_FROM_WEYL Evaluate the C library mirror_from_weyl function.
% Usage: result = ricemath.unitary.mirror_from_weyl(c).
%   c: real radians, single or double.
% Output: numeric value or struct with C field names; batch shape preserved.
% Errors: ricemath:unitary:<C kind>, with the C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_unitary_call('mirror_from_weyl', [3], c);
end
