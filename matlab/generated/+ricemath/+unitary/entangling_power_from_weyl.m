function varargout = entangling_power_from_weyl(c)
% ENTANGLING_POWER_FROM_WEYL Evaluate entangling_power_from_weyl.
% Usage: result = entangling_power_from_weyl(c).
% c: real radians. Single/double.
% Output: numeric or C-field struct.
% [result, err] returns C errors as data; batch shape retained.
% Errors: ricemath:unitary:<kind> with C field, reason and status.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_unitary_call('entangling_power_from_weyl', [3], c);
end
