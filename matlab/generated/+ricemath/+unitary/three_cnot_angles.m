function result = three_cnot_angles(c)
% THREE_CNOT_ANGLES Evaluate the C library three_cnot_angles function.
% Usage: result = ricemath.unitary.three_cnot_angles(c).
%   c: real radians, single or double.
% Output: numeric value or struct with C field names; batch shape preserved.
% Errors: ricemath:unitary:<C kind>, with the C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_unitary_call('three_cnot_angles', [3], c);
end
