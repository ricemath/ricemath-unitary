function result = symmetric_unitary_eigen(m)
% SYMMETRIC_UNITARY_EIGEN Evaluate the C library symmetric_unitary_eigen function.
% Usage: result = ricemath.unitary.symmetric_unitary_eigen(m).
%   m: matrix (dimensionless), single or double.
% Output: numeric value or struct with C field names; batch shape preserved.
% Errors: ricemath:unitary:<C kind>, with the C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_unitary_call('symmetric_unitary_eigen', [-4], m);
end
