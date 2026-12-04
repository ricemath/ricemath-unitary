function [result, err] = ricemath_unitary_call(name, cores, varargin)
    % Broadcast inputs in radians (matrices dimensionless) through the MEX gateway.
    % Usage: result = ricemath_unitary_call(name, cores, inputs...).
    % Output keeps C fields; errors use ricemath:unitary:<kind> and C details.
    % Copyright (c) 2026 Kevin J. Rice
    args = cell(size(varargin));
    shape = [1, 1];
    for k = 1:numel(args)
        value = varargin{k};
        if ~(isa(value, 'single') || isa(value, 'double')) || issparse(value)
            error('ricemath:unitary:invalid_input', 'Expected full single or double input');
        end
        if cores(k) == 0
            args{k} = num2cell(value);
        else
            args{k} = core_input(value, cores(k));
        end
        shape = size(bsxfun(@plus, zeros(shape), zeros(size(args{k}))));
    end
    for k = 1:numel(args)
        dims = size(args{k});
        dims(end + 1:numel(shape)) = 1;
        args{k} = repmat(args{k}, shape ./ dims);
    end
    [output, err] = ricemath_unitary_mex(name, args{:});
    if ~isempty(err)
        result = [];
        if strcmp(err.kind_name, 'invalid_input')
            err.message = sprintf('invalid input %s: %s', err.field, err.reason);
        else
            err.message = ['no value: ' err.reason];
        end
        if nargout < 2
            error(['ricemath:unitary:' err.kind_name], '%s', err.message);
        end
        return;
    end
    if numel(output) == 1
        result = output{1};
    elseif isempty(output) || isstruct(output{1}) || isscalar(output{1})
        result = reshape([output{:}], shape);
    else
        result = reshape(output, shape);
    end
end

function result = core_input(value, core)
    % Keep a vector or fixed-size argument together as one broadcast input.
    if isinf(core)
        if ~ismatrix(value) || (~isvector(value) && ~isempty(value)) || ...
                (core > 0 && ~isreal(value))
            error('ricemath:unitary:invalid_input', 'Expected a slice vector');
        end
    else
        count = abs(core);
        bad = core < 0 && (size(value, 1) ~= count || size(value, 2) ~= count);
        count = count^(1 + (core < 0));
        if bad || numel(value) ~= count
            error('ricemath:unitary:invalid_input', 'Wrong fixed-size input shape');
        end
    end
    result = {value};
end
