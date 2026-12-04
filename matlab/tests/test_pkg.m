function test_pkg()
    % TEST_PKG Install and load the package from a temporary prefix.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    out_dir = tempname();
    prefix = tempname();
    list_file = tempname();
    mkdir(prefix);
    prefix = canonicalize_file_name(prefix);
    addpath(fullfile(root, 'matlab/pkg'));
    [old_prefix, old_arch] = pkg('prefix');
    old_list = pkg('local_list');
    cleaner = onCleanup(@() release_pkg(root, prefix, out_dir, list_file, ...
                                        old_prefix, old_arch, old_list));
    before = tree_stamp(root);
    mex_file = fullfile(root, 'target/matlab/ricemath_unitary_mex.mex');
    tarball = build_pkg(out_dir, mex_file);
    pkg('prefix', prefix, prefix);
    pkg('local_list', list_file);
    pkg('install', '-local', tarball);
    hide_dev_paths(root);
    pkg('load', 'ricemath-unitary');
    location = which('ricemath.unitary.rx');
    if isempty(strfind(location, prefix))
        error('test:pkg', 'loaded %s', location);
    end
    result = ricemath.unitary.rx(0);
    if ~isequal(result.m, eye(2))
        error('test:pkg', 'rx(0) was not eye(2)');
    end
    if ~strcmp(before, tree_stamp(root))
        error('test:pkg', 'package build wrote into the tree');
    end
    if ~strcmp(class(cleaner), 'onCleanup')
        error('test:pkg', 'cleanup was not armed');
    end
end

function hide_dev_paths(root)
    % Drop checkout paths so pkg load resolves the installed package.
    folders = { ...
               fullfile(root, 'matlab/src'), ...
               fullfile(root, 'matlab/generated'), ...
               fullfile(root, 'target/matlab')};
    current = path();
    for k = 1:numel(folders)
        if ~isempty(strfind(current, folders{k}))
            rmpath(folders{k});
        end
    end
end

function release_pkg(root, prefix, out_dir, list_file, old_prefix, old_arch, old_list)
    % Uninstall, restore pkg settings and remove the temporary folders.
    confirm_recursive_rmdir(false, 'local');
    try
        pkg('unload', 'ricemath-unitary');
    catch
        % The package may not have been loaded.
    end
    try
        pkg('uninstall', 'ricemath-unitary');
    catch
        % The package may not have been installed.
    end
    try
        pkg('local_list', old_list);
        pkg('prefix', old_prefix, old_arch);
    catch
        % Keep going so the temporary folders are still removed.
    end
    remove_dir(prefix);
    remove_dir(out_dir);
    if exist(list_file, 'file') == 2
        delete(list_file);
    end
    addpath(fullfile(root, 'matlab/src'), fullfile(root, 'matlab/generated'), ...
            fullfile(root, 'target/matlab'), fullfile(root, 'matlab/tests'));
    pkg_dir = fullfile(root, 'matlab/pkg');
    if ~isempty(strfind(path(), pkg_dir))
        rmpath(pkg_dir);
    end
end

function remove_dir(folder)
    % Remove a temporary directory tree when it exists.
    if exist(folder, 'dir') == 7
        rmdir(folder, 's');
    end
end

function text = tree_stamp(root)
    % List file sizes and times outside .git so a tree write is visible.
    format = ['find "%s" -path "%s/.git" -prune -o ' ...
              '-type f -printf "%%p %%s %%T@\\n" | sort'];
    command = sprintf(format, root, root);
    [status, text] = system(command);
    if status ~= 0
        error('test:pkg', 'tree stamp failed');
    end
end

%!test
%! test_pkg();
