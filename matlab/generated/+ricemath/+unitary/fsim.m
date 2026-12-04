function result = fsim(theta, phi)
% FSIM Evaluate fsim.
% Usage: result = fsim(theta, phi).
% theta: real radians. Single/double.
% phi: real radians. Single/double.
% Output: numeric or C-field struct; batch shape retained.
% Errors: ricemath:unitary:<kind> with C field, reason and status.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_unitary_call('fsim', [0 0], theta, phi);
end
