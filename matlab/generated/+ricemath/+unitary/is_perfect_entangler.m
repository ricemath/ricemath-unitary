function result = is_perfect_entangler(c)
% IS_PERFECT_ENTANGLER Evaluate the C library is_perfect_entangler function.
% Usage: result = ricemath.unitary.is_perfect_entangler(c).
%   c: real radians, single or double.
% Output: numeric value or struct with C field names; batch shape preserved.
% Errors: ricemath:unitary:<C kind>, with the C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_unitary_call('is_perfect_entangler', [3], c);
end
