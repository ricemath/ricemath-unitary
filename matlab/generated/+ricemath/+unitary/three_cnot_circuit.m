function result = three_cnot_circuit(angles)
% THREE_CNOT_CIRCUIT Evaluate three_cnot_circuit.
% Usage: result = three_cnot_circuit(angles).
% angles: real radians. Single/double.
% Output: numeric or C-field struct; batch shape retained.
% Errors: ricemath:unitary:<kind> with C field, reason and status.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_unitary_call('three_cnot_circuit', [3], angles);
end
