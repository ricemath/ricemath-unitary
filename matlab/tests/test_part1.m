function test_part1()
    % Check generated bindings against one native Rust fixture-results run.
    % Usage: test('test_part1.m'). Inputs and expected bits come from the Rust run.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given three modules, when called, then match bits from one Rust run.
%! lines = strsplit(fileread(getenv('RICEMATH_UNITARY_RESULTS')), '\n');
%! names = {'rx', 'makhlin_from_weyl', 'zyz_angles'};
%! for precision = {'f64', 'f32'}
%!     for name = names
%!         prefix = sprintf('R\t%s\t%s\t', precision{1}, name{1});
%!         rows = find(strncmp(lines, prefix, numel(prefix)));
%!         row = lines{rows(3)};
%!         cols = strsplit(row, '\t');
%!         hex = strsplit(cols{5}, ',');
%!         bits = cellfun(@(h) bitor(bitshift(uint64(hex2dec(h(1:8))), 32), ...
%!                                   uint64(hex2dec(h(9:16)))), hex);
%!         args = typecast(bits, 'double');
%!         expected = strsplit(cols{7}, ',');
%!         if strcmp(precision{1}, 'f32'), args = single(args); end
%!         if strcmp(name{1}, 'rx')
%!             args = {args(1)};
%!         elseif strcmp(name{1}, 'zyz_angles')
%!             args = {reshape(complex(args(1:2:end), args(2:2:end)), 2, 2).'};
%!         else
%!             args = {args(:)};
%!         end
%!         result = feval(['ricemath.unitary.' name{1}], args{:});
%!         if isstruct(result) && isfield(result, 'm')
%!             z = reshape(result.m.', 1, []); result = [real(z); imag(z)];
%!         elseif isstruct(result)
%!             result = cell2mat(struct2cell(result));
%!         end
%!         actual = cellstr(lower(dec2hex(typecast(double(result(:)), 'uint64'), 16)));
%!         assert(actual(:), expected(:));
%!     end
%! end

%!test
%! % Given broadcast angles, when evaluated, then preserve the expanded shape.
%! result = ricemath.unitary.u3(single([0.1; 0.2]), single([0.3, 0.4, 0.5]), 0);
%! assert(size(result), [2, 3]);
%! assert(isa(result(1).m, 'single'));
%! scalar = ricemath.unitary.u3(single(0.2), single(0.5), single(0));
%! assert(result(2, 3).m, scalar.m);

%!test
%! % Given invalid input, when evaluated, then throw the C kind identifier.
%! try
%!     ricemath.unitary.rx(NaN);
%!     error('test:missing', 'Expected invalid input');
%! catch fault
%!     assert(fault.identifier, 'ricemath:unitary:invalid_input');
%!     assert(~isempty(strfind(fault.message, 'theta')));
%! end

%!test
%! % Given generated names, when enumerated, then every name has a wrapper.
%! root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
%! [status, names] = system(['python3 -I ' fullfile(root, 'tools/matlab/gen_mex.py') ' --list']);
%! assert(status, 0);
%! names = strsplit(strtrim(names), '\n');
%! for k = 1:numel(names)
%!     path = fullfile(root, 'matlab/generated/+ricemath/+unitary', [names{k} '.m']);
%!     assert(exist(path, 'file'), 2);
%! end
%! manifest = fileread(fullfile(root, 'Cargo.toml'));
%! version = regexp(manifest, 'version = "([^"]+)"', 'tokens', 'once');
%! assert(ricemath.unitary.version(), version{1});
%! assert(sort(ricemath_unitary_mex('functions')), sort(names(:)));
