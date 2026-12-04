function result = mirror_from_weyl(c)
% MIRROR_FROM_WEYL Evaluate mirror_from_weyl.
% Usage: result = mirror_from_weyl(c).
% c: real radians. Single/double.
% Output: numeric or C-field struct; batch shape retained.
% Errors: ricemath:unitary:<kind> with C field, reason and status.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_unitary_call('mirror_from_weyl', [3], c);
end
