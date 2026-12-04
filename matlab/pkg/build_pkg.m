function tarball = build_pkg(out_dir, mex_file)
    % BUILD_PKG Write an Octave package tarball under out_dir only.
    % Usage: tarball = build_pkg(out_dir, mex_file).
    % The archive is ricemath-unitary-<version>.tar.gz. Writes stay under out_dir.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    version = read_version(root);
    check_description(root, version);
    out_dir = ensure_outside(root, out_dir);
    stage = fullfile(out_dir, 'ricemath-unitary');
    if exist(stage, 'dir') == 7
        error('ricemath:pkg:build', 'stage already exists');
    end
    mkdir(stage);
    copy_inputs(root, stage, mex_file);
    write_index(root, stage);
    tarball = pack_stage(out_dir, version);
end

function version = read_version(root)
    % Read the crate version from the first Cargo.toml version field.
    manifest = fileread(fullfile(root, 'Cargo.toml'));
    tokens = regexp(manifest, 'version = "([^"]+)"', 'tokens', 'once');
    version = tokens{1};
end

function check_description(root, version)
    % Require Name, Version, Author, Maintainer, License and Depends.
    text = fileread(fullfile(root, 'LICENSE-MIT'));
    lines = strsplit(text, sprintf('\n'));
    copyright = '';
    for k = 1:numel(lines)
        if strncmp(strtrim(lines{k}), 'Copyright', 9)
            copyright = strtrim(lines{k});
            break
        end
    end
    if isempty(copyright)
        error('ricemath:pkg:build', 'LICENSE-MIT has no copyright line');
    end
    description = fileread(fullfile(root, 'matlab/pkg/DESCRIPTION'));
    required = { ...
                'Name: ricemath-unitary', ...
                ['Version: ' version], ...
                ['Author: ' copyright], ...
                ['Maintainer: ' copyright], ...
                'License: MIT OR Apache-2.0', ...
                'Depends: octave (>= 8.0.0)'};
    for k = 1:numel(required)
        if isempty(strfind(description, required{k}))
            error('ricemath:pkg:build', 'DESCRIPTION missing %s', required{k});
        end
    end
end

function out_dir = ensure_outside(root, out_dir)
    % Create out_dir and reject a path inside the source tree.
    if exist(out_dir, 'dir') ~= 7
        [status, message] = mkdir(out_dir);
        if status ~= 1
            error('ricemath:pkg:build', '%s', message);
        end
    end
    out_dir = canonicalize_file_name(out_dir);
    root = canonicalize_file_name(root);
    prefix = [root filesep];
    if strcmp(out_dir, root) || strncmp(out_dir, prefix, numel(prefix))
        error('ricemath:pkg:build', 'out_dir is inside the source tree');
    end
end

function copy_inputs(root, stage, mex_file)
    % Copy sources, both licences, COPYING and the MEX into the stage.
    copy_one(fullfile(root, 'matlab/pkg/DESCRIPTION'), fullfile(stage, 'DESCRIPTION'));
    copy_one(fullfile(root, 'LICENSE-MIT'), fullfile(stage, 'LICENSE-MIT'));
    copy_one(fullfile(root, 'LICENSE-APACHE'), fullfile(stage, 'LICENSE-APACHE'));
    copy_one(fullfile(root, 'LICENSE-MIT'), fullfile(stage, 'COPYING'));
    copy_one(fullfile(root, 'matlab/src'), fullfile(stage, 'src'));
    copy_one(mex_file, fullfile(stage, 'src/ricemath_unitary_mex.mex'));
    [status, message] = mkdir(fullfile(stage, 'inst'));
    if status ~= 1
        error('ricemath:pkg:build', '%s', message);
    end
    copy_one(fullfile(root, 'matlab/generated/+ricemath'), fullfile(stage, 'inst/+ricemath'));
end

function copy_one(source, destination)
    % Copy one file or directory and fail when Octave cannot copy it.
    [status, message] = copyfile(source, destination);
    if status ~= 1
        error('ricemath:pkg:build', '%s', message);
    end
end

function write_index(root, stage)
    % Write INDEX from tools/matlab/gen_mex.py --list, one qualified name per line.
    generator = fullfile(root, 'tools/matlab/gen_mex.py');
    command = sprintf('python3 -I "%s" --list', generator);
    [status, listed] = system(command);
    if status ~= 0
        error('ricemath:pkg:build', '%s', listed);
    end
    names = strsplit(strtrim(listed), sprintf('\n'));
    handle = fopen(fullfile(stage, 'INDEX'), 'w');
    if handle < 0
        error('ricemath:pkg:build', 'could not write INDEX');
    end
    fprintf(handle, 'ricemath-unitary >> Unitary gate functions\n');
    fprintf(handle, 'Functions\n');
    for k = 1:numel(names)
        fprintf(handle, ' ricemath.unitary.%s\n', names{k});
    end
    fclose(handle);
end

function tarball = pack_stage(out_dir, version)
    % Pack the stage and leave only ricemath-unitary-<version>.tar.gz.
    plain = fullfile(out_dir, ['ricemath-unitary-' version '.tar']);
    tar(plain, 'ricemath-unitary', out_dir);
    gzip(plain);
    tarball = [plain '.gz'];
    delete(plain);
end
