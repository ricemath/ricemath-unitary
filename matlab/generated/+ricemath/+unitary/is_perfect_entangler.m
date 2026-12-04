function varargout = is_perfect_entangler(c)
% IS_PERFECT_ENTANGLER Evaluate is_perfect_entangler.
% Usage: result = is_perfect_entangler(c).
% c: real radians. Single/double.
% Output: numeric or C-field struct.
% [result, err] returns C errors as data; batch shape retained.
% Errors: ricemath:unitary:<kind> with C field, reason and status.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_unitary_call('is_perfect_entangler', [3], c);
end
