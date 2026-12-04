function varargout = three_cnot_angles(c)
% THREE_CNOT_ANGLES Evaluate three_cnot_angles.
% Usage: result = three_cnot_angles(c).
% c: real radians. Single/double.
% Output: numeric or C-field struct.
% [result, err] returns C errors as data; batch shape retained.
% Errors: ricemath:unitary:<kind> with C field, reason and status.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_unitary_call('three_cnot_angles', [3], c);
end
