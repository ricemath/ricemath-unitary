function result = rxx(theta)
% RXX Evaluate the C library rxx function.
% Usage: result = ricemath.unitary.rxx(theta).
%   theta: real radians, single or double.
% Output: numeric value or struct with C field names; batch shape preserved.
% Errors: ricemath:unitary:<C kind>, with the C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_unitary_call('rxx', [0], theta);
end
