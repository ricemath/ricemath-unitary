function result = fsim(theta, phi)
% FSIM Evaluate the C library fsim function.
% Usage: result = ricemath.unitary.fsim(theta, phi).
% theta: real radians. Single/double.
% phi: real radians. Single/double.
% Output: numeric value or struct with C field names; batch shape preserved.
% Errors: ricemath:unitary:<C kind>, with the C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_unitary_call('fsim', [0 0], theta, phi);
end
