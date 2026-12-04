function result = is_perfect_entangler(c)
% IS_PERFECT_ENTANGLER Evaluate is_perfect_entangler.
% Usage: result = is_perfect_entangler(c).
% c: real radians. Single/double.
% Output: numeric or C-field struct; batch shape retained.
% Errors: ricemath:unitary:<kind> with C field, reason and status.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_unitary_call('is_perfect_entangler', [3], c);
end
