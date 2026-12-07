function test_pkg(root, mex_file)
    % TEST_PKG Build and install the package in an isolated Octave process.
    %   TEST_PKG() runs the package lifecycle without changing the caller's paths.
    % Copyright (c) 2026 Kevin J. Rice

    if nargin == 0
        root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
        mex_file = which('ricemath_helmholtz_mex');
        assert(~isempty(mex_file));
        expression = sprintf('addpath(''%s''); test_pkg(''%s'', ''%s'');', ...
                             strrep(fullfile(root, 'matlab', 'tests'), '''', ''''''), ...
                             strrep(root, '''', ''''''), strrep(mex_file, '''', ''''''));
        command = ['octave --no-gui --no-window-system --norc --quiet --eval ', ...
                   shell_quote(expression)];
        [status, output] = system(command);
        assert(status == 0, output);
        return
    end
    % Package installation changes directories and caches package lookups in Octave.
    % Keep that state in the child process, with only absolute paths on its load path.
    addpath(fullfile(root, 'matlab', 'pkg'));
    work = tempname();
    mkdir(work);
    [prefix, arch] = pkg('prefix');
    state = struct('work', work, 'prefix', prefix, 'arch', arch, ...
                   'list', pkg('local_list'), 'name', 'ricemath-helmholtz');
    guard = onCleanup(@() restore_state(state));
    tarball = build_pkg(fullfile(work, 'out'), mex_file);
    assert(exist(tarball, 'file'), 2);
    assert(~isempty(regexp(tarball, 'ricemath-helmholtz-[0-9.]+\.tar\.gz$', 'once')));
    mkdir(fullfile(work, 'prefix'));
    mkdir(fullfile(work, 'arch'));
    pkg('prefix', fullfile(work, 'prefix'), fullfile(work, 'arch'));
    pkg('local_list', fullfile(work, 'octave_packages'));
    pkg('install', '-local', tarball);
    pkg('load', state.name);
    found = which('ricemath_helmholtz_mex');
    assert(strncmp(found, work, numel(work)));
    assert(ricemath.helmholtz.error_kind_name(257), 'invalid_input');
    clear guard;
    assert(~exist(work, 'dir'));
end

function restore_state(state)
    % Uninstall from the temporary prefix before restoring package settings.
    installed = pkg('list');
    if any(cellfun(@(item) strcmp(item.name, state.name), installed))
        pkg('unload', state.name);
        pkg('uninstall', state.name);
    end
    pkg('prefix', state.prefix, state.arch);
    pkg('local_list', state.list);
    confirm_recursive_rmdir(false, 'local');
    rmdir(state.work, 's');
end

function quoted = shell_quote(value)
    % Protect paths and expressions passed as one shell argument.
    quoted = ['''', strrep(value, '''', '''"''"'''), ''''];
end

%!test
%! % Given a temporary package install, when it finishes, then source lookups still work.
%! original_path = path();
%! original_list = pkg('local_list');
%! [prefix, arch] = pkg('prefix');
%! root = fileparts(fileparts(fileparts(which('test_pkg'))));
%! command = ['git -C "', root, '" status --porcelain --untracked-files=all'];
%! [status, before] = system(command);
%! assert(status, 0);
%! test_pkg();
%! assert(path(), original_path);
%! assert(pkg('local_list'), original_list);
%! [after_prefix, after_arch] = pkg('prefix');
%! assert(after_prefix, prefix);
%! assert(after_arch, arch);
%! assert(~isempty(which('ricemath.helmholtz.saturation_p_from_ancillary')));
%! assert(ricemath.helmholtz.version(), '0.1.0');
%! [status, after] = system(command);
%! assert(status, 0);
%! assert(after, before);
