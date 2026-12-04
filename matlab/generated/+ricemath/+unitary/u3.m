function result = u3(theta, phi, lambda)
% U3 Evaluate the C library u3 function.
% Usage: result = ricemath.unitary.u3(theta, phi, lambda).
%   theta: real radians, single or double.
%   phi: real radians, single or double.
%   lambda: real radians, single or double.
% Output: numeric value or struct with C field names; batch shape preserved.
% Errors: ricemath:unitary:<C kind>, with the C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_unitary_call('u3', [0 0 0], theta, phi, lambda);
end
