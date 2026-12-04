function result = rz(theta)
% RZ Evaluate rz.
% Usage: result = rz(theta).
% theta: real radians. Single/double.
% Output: numeric or C-field struct; batch shape retained.
% Errors: ricemath:unitary:<kind> with C field, reason and status.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_unitary_call('rz', [0], theta);
end
