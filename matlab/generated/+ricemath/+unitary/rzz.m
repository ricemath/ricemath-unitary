function result = rzz(theta)
% RZZ Evaluate the C library rzz function.
% Usage: result = ricemath.unitary.rzz(theta).
%   theta: real radians, single or double.
% Output: numeric value or struct with C field names; batch shape preserved.
% Errors: ricemath:unitary:<C kind>, with the C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_unitary_call('rzz', [0], theta);
end
