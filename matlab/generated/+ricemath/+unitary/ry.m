function result = ry(theta)
% RY Evaluate ry.
% Usage: result = ry(theta).
% theta: real radians. Single/double.
% Output: numeric or C-field struct; batch shape retained.
% Errors: ricemath:unitary:<kind> with C field, reason and status.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_unitary_call('ry', [0], theta);
end
