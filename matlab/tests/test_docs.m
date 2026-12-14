function test_docs()
    % TEST_DOCS Keep the example, its output and the function list in the document.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    document = fileread(fullfile(root, 'docs/matlab.md'));
    script = fileread(fullfile(root, 'matlab/examples/example.m'));
    marker = '<!-- expected output of matlab/examples/example.m -->';
    marker_at = strfind(document, marker);
    if numel(marker_at) ~= 1
        error('test:docs', 'line marker missing');
    end
    before = document(1:marker_at(1));
    opens = strfind(before, '```matlab');
    matlab_block = fenced_after(before(opens(end):end), 'matlab');
    if ~strcmp(matlab_block, script)
        error('test:docs', 'line matlab block differs from example.m');
    end
    compare_lines(evalc(script), fenced_after(document(marker_at(1):end), 'text'));
    check_page_examples(document);
    names = list_names(root);
    for k = 1:numel(names)
        pattern = ['(?<![A-Za-z0-9_])' regexptranslate('escape', names{k}) '(?![A-Za-z0-9_])'];
        if isempty(regexp(document, pattern, 'once'))
            error('test:docs', 'line missing function %s', names{k});
        end
    end
end

function check_page_examples(document)
    % Run each matlab block that ends with "% " result lines, and compare the output.
    found = regexp(document, '```matlab\n((?:(?!```).)*)```', 'tokens');
    checked = 0;
    for block_at = 1:numel(found)
        lines = split_lines(found{block_at}{1});
        is_result = cellfun(@(t) strncmp(t, '% ', 2), lines);
        if ~is_result(end) || is_result(1)
            continue
        end
        first = find(~is_result, 1, 'last') + 1;
        code = strjoin(lines(1:first - 1), newline_char());
        shown = cellfun(@(t) t(3:end), lines(first:end), 'UniformOutput', false);
        expected = strjoin(shown, newline_char());
        compare_lines(evalc(code), expected);
        checked = checked + 1;
    end
    if checked < 59
        error('test:docs', 'line only %d examples with a printed result', checked);
    end
end

function block = fenced_after(text, language)
    % Return the first fenced block of this language, with its final newline.
    open = ['```' language];
    at = strfind(text, open);
    if isempty(at)
        error('test:docs', 'line missing %s block', language);
    end
    content_at = at(1) + numel(open);
    if text(content_at) ~= newline_char()
        error('test:docs', 'line %s fence', language);
    end
    rest = text(content_at + 1:end);
    close_at = strfind(rest, [newline_char() '```']);
    if isempty(close_at)
        error('test:docs', 'line unclosed %s block', language);
    end
    block = rest(1:close_at(1));
end

function compare_lines(actual, expected)
    % Fail on the first different output line and name that line.
    actual_lines = split_lines(actual);
    expected_lines = split_lines(expected);
    count = min(numel(actual_lines), numel(expected_lines));
    for k = 1:count
        if ~strcmp(actual_lines{k}, expected_lines{k})
            error('test:docs', 'line %d: %s (got %s)', k, expected_lines{k}, actual_lines{k});
        end
    end
    if numel(actual_lines) ~= numel(expected_lines)
        error('test:docs', 'line %d: length', count + 1);
    end
end

function lines = split_lines(text)
    % Split on newlines and drop one trailing empty piece.
    lines = strsplit(text, newline_char());
    if ~isempty(lines) && isempty(lines{end})
        lines(end) = [];
    end
end

function names = list_names(root)
    % Read function names from the generator --list output.
    generator = fullfile(root, 'tools/matlab/gen_mex.py');
    command = sprintf('python3 -I "%s" --list', generator);
    [status, listed] = system(command);
    if status ~= 0
        error('test:docs', '%s', listed);
    end
    names = strsplit(strtrim(listed), newline_char());
end

function value = newline_char()
    % Return the newline character without a literal escape in every caller.
    value = sprintf('\n');
end

%!test
%! test_docs();
