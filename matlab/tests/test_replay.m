function test_replay()
    % Replay native Rust results through the public MATLAB wrappers, bit for bit.
    % Copyright (c) 2026 Kevin J. Rice
    path = getenv('RICEMATH_UNITARY_RESULTS');
    assert(~isempty(path), 'RICEMATH_UNITARY_RESULTS must name the native results file');
    lines = strsplit(strtrim(fileread(path)), '\n');
    names = {};
    counts = [0, 0];
    differences = {};
    ending = false;
    for line = 1:numel(lines)
        text = lines{line};
        if strncmp(text, 'END ', 4)
            assert(~ending && line == numel(lines), 'Duplicate END or rows after END');
            assert(str2double(text(5:end)) == sum(counts), 'END count differs');
            ending = true;
            continue
        end
        cols = strsplit(text, '\t');
        assert(~ending && numel(cols) == 8 && strcmp(cols{1}, 'R'), 'Bad R row');
        precision = find(strcmp(cols{2}, {'f64', 'f32'}));
        assert(~isempty(precision), 'Unknown precision');
        counts(precision) = counts(precision) + 1;
        names{end + 1} = cols{3};
        try
            replay_row(cols, precision);
        catch exception
            differences{end + 1} = sprintf('line %d %s %s: %s', ...
                                           line, cols{3}, cols{4}, exception.message);
        end
    end
    fprintf('MATLAB replay: %d rows (f64 %d, f32 %d), %d differences\n', ...
            sum(counts), counts(1), counts(2), numel(differences));
    for k = 1:min(10, numel(differences))
        fprintf('%s\n', differences{k});
    end
    assert(ending, 'Missing END');
    assert(isequal(counts, [369, 369]), 'Fixture counts changed');
    assert(isempty(differences), 'Fixture replay differs');
    check_coverage(unique(names));
end

function replay_row(cols, precision)
    % Given an R row, its public wrapper must preserve status, bits and field.
    input = decode_bits(cols{5});
    if precision == 2
        input = single(input);
    end
    args = arguments_for(cols{3}, input);
    [result, err] = feval(['ricemath.unitary.' cols{3}], args{:});
    code = str2double(cols{6});
    if code == 0
        assert(isempty(err), 'Unexpected C error');
        actual = flatten_result(result);
        expected = decode_bits(cols{7});
        assert(isequal(typecast(actual(:), 'uint64'), typecast(expected(:), 'uint64')), ...
               'Result bits differ');
        assert(strcmp(cols{8}, '-'), 'Success field must be none');
    else
        assert(isempty(result) && isstruct(err) && err.status == code, 'Status differs');
        field = cols{8};
        if strcmp(field, '-')
            field = '';
        end
        assert(strcmp(err.field, field), 'Detail field differs');
        assert(strcmp(cols{7}, '-'), 'Error result must be none');
        assert(err.code == code && err.set == 0, 'Detail code or set differs');
    end
end

function values = decode_bits(text)
    % A dash is an absent value, never a hexadecimal number.
    values = [];
    if strcmp(text, '-')
        return
    end
    hex = strsplit(text, ',');
    assert(all(cellfun(@(h) numel(h) == 16 && all(isstrprop(h, 'xdigit')), hex)), ...
           'Invalid hexadecimal field');
    bits = cellfun(@(h) bitor(bitshift(uint64(hex2dec(h(1:8))), 32), ...
                              uint64(hex2dec(h(9:16)))), hex);
    values = typecast(bits, 'double');
end

function args = arguments_for(name, input)
    % Rebuild the native dispatch layout using each public signature.
    switch name
        case {'rx', 'ry', 'rz', 'u3', 'canonical_gate'}
            args = num2cell(input);
        case {'makhlin_from_weyl', 'weyl_chamber'}
            args = {input(:)};
        case {'zyz_angles', 'zxz_angles', 'u3_angles'}
            args = {matrix_input(input, 2)};
        case 'kron'
            args = {matrix_input(input(1:8), 2), matrix_input(input(9:end), 2)};
        case {'unitarity_defect', 'trace_overlap', 'process_fidelity', ...
              'average_gate_fidelity', 'average_gate_infidelity', ...
              'frobenius_distance', 'phase_invariant_distance'}
            count = 2 * double(input(2));
            args = {double(input(1)), complex(input(3:2:2 + count), input(4:2:2 + count))};
            if ~strcmp(name, 'unitarity_defect')
                args{3} = complex(input(3 + count:2:end), input(4 + count:2:end));
            end
        otherwise
            args = {matrix_input(input, 4)};
    end
end

function result = matrix_input(input, dimension)
    % Native matrices use interleaved complex values in row-major order.
    result = reshape(complex(input(1:2:end), input(2:2:end)), dimension, dimension).';
end

function flat = flatten_result(value)
    % Flatten C-field structs in declaration order, including unused chamber moves.
    flat = [];
    if isstruct(value)
        fields = fieldnames(value);
        for k = 1:numel(fields)
            item = value.(fields{k});
            if strcmp(fields{k}, 'm')
                item = reshape(item.', 1, []);
                parts = [double(real(item)); double(imag(item))];
                flat = [flat, reshape(parts, 1, [])];
            else
                flat = [flat, flatten_result(item)];
            end
        end
    elseif iscell(value)
        for k = 1:numel(value)
            flat = [flat, flatten_result(value{k})];
        end
    else
        flat = reshape(double(value).', 1, []);
    end
end

function check_coverage(names)
    % These later functions have no rows in the native 26-function producer yet.
    missing = {'xyx_angles', 'xzx_angles', 'yzy_angles', 'zsx_angles', 'psx_angles', ...
               'rxx', 'ryy', 'rzz', 'cphase', 'fsim', 'controlled', ...
               'entangling_power_from_weyl', 'entangling_power', 'locally_equivalent', ...
               'operator_schmidt_from_weyl', 'operator_entanglement_from_weyl', ...
               'operator_entanglement', 'diamond_distance_one_qubit', 'canonical_overlap', ...
               'canonical_process_fidelity', 'canonical_average_gate_infidelity', ...
               'three_cnot_angles', 'three_cnot_circuit', 'synthesize', ...
               'mirror_weyl_coordinates', 'mirror_from_weyl', 'cnot_count_from_weyl', ...
               'cnot_count', 'is_perfect_entangler', 'diamond_distance_from_phases'};
    bound = ricemath_unitary_mex('functions');
    bound(strcmp(bound, 'version')) = [];
    assert(isempty(setdiff(names, bound)), 'Replay names an unbound function');
    assert(isequal(sort(setdiff(bound, names)), sort(missing(:))), ...
           'Native fixture coverage changed; update the missing-function list');
end

%!test
%! test_replay();

%!test
%! previous = getenv('RICEMATH_UNITARY_RESULTS');
%! restore = onCleanup(@() setenv('RICEMATH_UNITARY_RESULTS', previous));
%! setenv('RICEMATH_UNITARY_RESULTS', '');
%! caught = false;
%! try
%!     test_replay();
%! catch exception
%!     caught = true;
%!     assert(~isempty(strfind(exception.message, 'RICEMATH_UNITARY_RESULTS')));
%! end
%! assert(caught);
