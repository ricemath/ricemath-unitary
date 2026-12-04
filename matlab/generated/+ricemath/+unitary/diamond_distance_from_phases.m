function result = diamond_distance_from_phases(phases)
% DIAMOND_DISTANCE_FROM_PHASES Evaluate diamond_distance_from_phases.
% Usage: result = diamond_distance_from_phases(phases).
% phases: real phase vector (radians). Single/double.
% Output: numeric or C-field struct; batch shape retained.
% Errors: ricemath:unitary:<kind> with C field, reason and status.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_unitary_call('diamond_distance_from_phases', [Inf], phases);
end
