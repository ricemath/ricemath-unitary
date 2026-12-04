function result = cnot_count_from_weyl(c, tol)
% CNOT_COUNT_FROM_WEYL Evaluate cnot_count_from_weyl.
% Usage: result = cnot_count_from_weyl(c, tol).
% c: real radians. Single/double.
% tol: real radians. Single/double.
% Output: numeric or C-field struct; batch shape retained.
% Errors: ricemath:unitary:<kind> with C field, reason and status.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_unitary_call('cnot_count_from_weyl', [3 0], c, tol);
end
