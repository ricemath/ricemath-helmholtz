function test_pkg()
    % TEST_PKG Build the Octave package, install it in a temporary prefix and call it.
    %   TEST_PKG() contains Octave test blocks run by RUN_TESTS.
    % Copyright (c) 2026 Kevin J. Rice
end

%!function state = save_state(work, dirs)
%!   [prefix, arch] = pkg('prefix');
%!   state = struct('work', work, 'path', path(), 'prefix', prefix, 'arch', arch, ...
%!                  'list', pkg('local_list'), 'name', 'ricemath-helmholtz');
%!endfunction
%!function restore_state(state)
%!   try
%!       pkg('unload', state.name);
%!       pkg('uninstall', state.name);
%!   catch
%!       disp('package was not installed');
%!   end
%!   pkg('prefix', state.prefix, state.arch);
%!   pkg('local_list', state.list);
%!   path(state.path);
%!   clear functions;
%!   rehash();
%!   confirm_recursive_rmdir(false, 'local');
%!   rmdir(state.work, 's');
%!endfunction
%!test
%! % Given the built package, when it is installed in a temporary prefix, then it loads and runs.
%! root = fileparts(fileparts(fileparts(which('test_pkg'))));
%! mex_file = which('ricemath_helmholtz_mex');
%! assert(!isempty(mex_file));
%! [status, before] = system(['git -C ', root, ' status --porcelain --untracked-files=all']);
%! assert(status, 0);
%! work = tempname();
%! mkdir(work);
%! dirs = {fileparts(mex_file), fullfile(root, 'matlab', 'src'), ...
%!         fullfile(root, 'matlab', 'generated')};
%! state = save_state(work, dirs);
%! guard = onCleanup(@() restore_state(state));
%! addpath(fullfile(root, 'matlab', 'pkg'));
%! tarball = build_pkg(fullfile(work, 'out'), mex_file);
%! assert(exist(tarball, 'file'), 2);
%! assert(!isempty(regexp(tarball, 'ricemath-helmholtz-[0-9.]+\.tar\.gz$', 'once')));
%! rmpath(dirs{:});
%! clear functions;
%! mkdir(fullfile(work, 'prefix'));
%! mkdir(fullfile(work, 'arch'));
%! pkg('prefix', fullfile(work, 'prefix'), fullfile(work, 'arch'));
%! pkg('local_list', fullfile(work, 'octave_packages'));
%! pkg('install', '-local', tarball);
%! pkg('load', 'ricemath-helmholtz');
%! found = which('ricemath_helmholtz_mex');
%! assert(strncmp(found, work, numel(work)));
%! assert(ricemath.helmholtz.error_kind_name(257), 'invalid_input');
%! [status, after] = system(['git -C ', root, ' status --porcelain --untracked-files=all']);
%! assert(status, 0);
%! assert(after, before);
%! % Given package cleanup, when a source wrapper is called, then it remains available.
%! clear guard;
%! [result, err] = ricemath.helmholtz.saturation_p_from_ancillary([], [], [], [], 0, 0);
%! assert(isempty(result));
%! assert(err.kind_name, 'invalid_input');
