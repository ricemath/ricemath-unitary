function result = ricemath_unitary_call(name, cores, varargin)
    % Broadcast arguments and call the fixed-size MEX dispatcher.
    % Usage: result = ricemath_unitary_call(name, cores, inputs...).
    % Inputs: real scalars/arrays in radians, complex matrices dimensionless.
    % Outputs retain C field names. Errors use ricemath:unitary:<kind>.
    % Copyright (c) 2026 Kevin J. Rice
    args = cell(size(varargin));
    shape = [1, 1];
    for k = 1:numel(args)
        value = varargin{k};
        if isstruct(value) && isfield(value, 'm'), value = value.m; end
        if ~(isa(value, 'single') || isa(value, 'double')) || issparse(value)
            error('ricemath:unitary:invalid_input', 'Expected full single or double input');
        end
        if cores(k) == 0
            args{k} = num2cell(value);
        else
            count = abs(cores(k));
            if cores(k) < 0
                if size(value, 1) ~= count || size(value, 2) ~= count
                    error('ricemath:unitary:invalid_input', 'Wrong matrix shape');
                end
                count = count * count;
            end
            if numel(value) ~= count
                error('ricemath:unitary:invalid_input', 'Wrong fixed-size input length');
            end
            args{k} = {value};
        end
        expanded = bsxfun(@plus, zeros(shape), zeros(size(args{k})));
        shape = size(expanded);
    end
    for k = 1:numel(args)
        dims = size(args{k});
        dims(end + 1:numel(shape)) = 1;
        args{k} = repmat(args{k}, shape ./ dims);
    end
    output = ricemath_unitary_mex(name, args{:});
    if numel(output) == 1
        result = output{1};
    elseif isempty(output), result = reshape([], shape);
    elseif isstruct(output{1}) || isscalar(output{1})
        result = reshape([output{:}], shape);
    else
        result = reshape(output, shape);
    end
end
