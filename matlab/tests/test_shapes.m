function test_shapes()
    % Check slice input shapes, native Rust result bits, and error identifiers.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test % Given slice wrappers, when called, then match one native Rust run in both precisions.
%! % Expected bits recorded from Rust unitarity_defect(2, half), trace_overlap(2, u, v),
%! % both distances(2, u, v), diamond_distance_from_phases([0, .75]), and three fidelities.
%! % u = [0, 1, i, 0], v = [0, 1, .6+.8i, 0], half = [0, .5, i, 0], row-major.
%! expected = { ...
%!     '3fe8000000000000', ...
%!     '3ffccccccccccccd', ...
%!     'bfe3333333333333', ...
%!     '3fe43d136248490f', ...
%!     '3fdcfeff50197532', ...
%!     '3fe7710255764214', ...
%!     '3feccccccccccccc', ...
%!     '3feddddddddddddd', ...
%!     '3fb1111111111111'; ...
%!     '3fe8000000000000', ...
%!     '3ffcccccc0000000', ...
%!     'bfe3333340000000', ...
%!     '3fe43d1360000000', ...
%!     '3fdcfeff60000000', ...
%!     '3fe7710260000000', ...
%!     '3feccccca0000000', ...
%!     '3feddddda0000000', ...
%!     '3fb1111120000000'};
%! names = {'unitarity_defect', 'trace_overlap', 'frobenius_distance', ...
%!          'phase_invariant_distance', 'diamond_distance_from_phases', ...
%!          'process_fidelity', 'average_gate_fidelity', 'average_gate_infidelity'};
%! for p = 1:2
%!     u = [0, 1, 1i, 0]; v = [0; 1; .6+.8i; 0]; half = [0, .5, 1i, 0];
%!     phases = [0; .75];
%!     if p == 2, u = single(u); v = single(v); half = single(half); phases = single(phases); end
%!     args = {{2, half}, {2, u, v}, {2, u, v}, {2, u, v}, ...
%!             {phases}, {2, u, v}, {2, u, v}, {2, u, v}};
%!     actual = [];
%!     for k = 1:numel(names)
%!         result = feval(['ricemath.unitary.' names{k}], args{k}{:});
%!         if p == 2
%!             if isstruct(result), assert(isa(result.re, 'single'));
%!             else, assert(isa(result, 'single')); end
%!         end
%!         if isstruct(result), result = [result.re, result.im]; end
%!         actual = [actual, double(result)];
%!     end
%!     bits = cellstr(lower(dec2hex(typecast(actual, 'uint64'), 16)));
%!     assert(bits(:), expected(p, :).');
%! end

%!test % Given each slice wrapper, when length is wrong, then throw invalid_input.
%! names = {'unitarity_defect', 'trace_overlap', 'frobenius_distance', ...
%!          'phase_invariant_distance', 'process_fidelity', ...
%!          'average_gate_fidelity', 'average_gate_infidelity', 'diamond_distance_from_phases'};
%! for p = {'double', 'single'}
%!     for k = 1:numel(names)
%!         bad = cast(zeros(1, 3), p{1}); good = cast([1, 0, 0, 1], p{1});
%!         if k == 1, args = {2, bad};
%!         elseif k == 8, args = {cast(zeros(0, 1), p{1})};
%!         else, args = {2, good, bad}; end
%!         try, feval(['ricemath.unitary.' names{k}], args{:});
%!             error('test:missing', 'Expected invalid input');
%!         catch fault, assert(fault.identifier, 'ricemath:unitary:invalid_input'); end
%!     end
%! end

%!test % Given boundary dimensions and orientations, when called, then preserve scalar results.
%! u = reshape(eye(16).', 1, []);
%! assert(ricemath.unitary.unitarity_defect(16, u), 0);
%! assert(ricemath.unitary.process_fidelity(16, u, u.'), 1);
%! assert(ricemath.unitary.diamond_distance_from_phases(zeros(1, 16)), 0);
%! assert(ricemath.unitary.diamond_distance_from_phases(single(.5)), single(0));
%! z = ricemath.unitary.trace_overlap(1, 1i, 1);
%! assert(z.re, 0); assert(z.im, -1);
%! u = [1, 0, 0, 1];
%! assert(ricemath.unitary.unitarity_defect([2; 2], u), [0; 0]);

%!test % Given invalid dimensions or vectors, when called, then reject before unsafe conversion.
%! u = [1, 0, 0, 1];
%! cases = {{'unitarity_defect', {NaN, u}}, {'unitarity_defect', {Inf, u}}, ...
%!          {'unitarity_defect', {-1, u}}, {'unitarity_defect', {1.5, u}}, ...
%!          {'unitarity_defect', {17, u}}, {'unitarity_defect', {2, []}}, ...
%!          {'unitarity_defect', {2, eye(2)}}, ...
%!          {'unitarity_defect', {2, zeros(1, 257)}}, ...
%!          {'unitarity_defect', {2, [NaN, 0, 0, 1]}}, ...
%!          {'diamond_distance_from_phases', {zeros(1, 17)}}, ...
%!          {'diamond_distance_from_phases', {eye(2)}}, ...
%!          {'diamond_distance_from_phases', {[0, 1i]}}, ...
%!          {'diamond_distance_from_phases', {[0, Inf]}}};
%! for k = 1:numel(cases)
%!     entry = cases{k};
%!     try, feval(['ricemath.unitary.' entry{1}], entry{2}{:});
%!         error('test:missing', 'Expected invalid input');
%!     catch fault, assert(fault.identifier, 'ricemath:unitary:invalid_input'); end
%! end
%! % The public MEX entry also validates callers that bypass the MATLAB shape helper.
%! try, ricemath_unitary_mex('unitarity_defect', {NaN}, {u});
%!     error('test:missing', 'Expected invalid input');
%! catch fault, assert(fault.identifier, 'ricemath:unitary:invalid_input'); end
%! try, ricemath_unitary_mex('diamond_distance_from_phases', {eye(2)});
%!     error('test:missing', 'Expected invalid input');
%! catch fault, assert(fault.identifier, 'ricemath:unitary:invalid_input'); end

%!test % Given pair slices, when either length differs from d*d, then name the core field.
%! names = {'trace_overlap', 'frobenius_distance', 'phase_invariant_distance', ...
%!          'process_fidelity', 'average_gate_fidelity', 'average_gate_infidelity'};
%! for precision = {'double', 'single'}
%!     good = cast([1, 0, 0, 1], precision{1});
%!     for count = [0, 3, 5]
%!         bad = cast(zeros(count, 1), precision{1});
%!         for slot = 2:3
%!             args = {2, good, good}; args{slot} = bad;
%!             field = 'u'; if slot == 3, field = 'v'; end
%!             for k = 1:numel(names)
%!                 try, feval(['ricemath.unitary.' names{k}], args{:});
%!                     error('test:missing', 'Expected invalid input');
%!                 catch fault
%!                     assert(fault.identifier, 'ricemath:unitary:invalid_input');
%!                     assert(~isempty(strfind(fault.message, [field ':'])));
%!                 end
%!             end
%!         end
%!     end
%! end
