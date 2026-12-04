function result = ry(theta)
% RY Evaluate the C library ry function.
% Usage: result = ricemath.unitary.ry(theta).
%   theta: real radians, single or double.
% Output: numeric value or struct with C field names; batch shape preserved.
% Errors: ricemath:unitary:<C kind>, with the C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_unitary_call('ry', [0], theta);
end
