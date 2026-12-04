function test_part1()
    % TEST_PART1 Fixed-interface gateway checks; numerical marshalling is part 2.
    %   TEST_PART1() contains Octave test blocks run by RUN_TESTS.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! codes = int32([0, 257, 514; -1, 1028, 6]);
%! assert(ricemath.helmholtz.error_kind(codes), bitand(codes, int32(255)));
%! assert(size(ricemath.helmholtz.error_kind(codes)), size(codes));
%! assert(ricemath.helmholtz.error_kind(single(257)), int32(1));
%! assert(size(ricemath.helmholtz.error_kind(zeros(0, 3))), [0, 3]);
%! names = ricemath.helmholtz.error_kind_name(codes);
%! assert(names, {'ok', 'invalid_input', 'no_value'; ...
%!                'unknown', 'null_pointer', 'unknown_error'});
%! assert(ricemath.helmholtz.error_kind_name(259), 'no_convergence');

%!test
%! root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
%! manifest = fileread(fullfile(root, 'Cargo.toml'));
%! version = regexp(manifest, 'version = "([^"]+)"', 'tokens', 'once');
%! assert(ricemath.helmholtz.version(), version{1});
%! [status, listed] = system('python3 -I tools/matlab/gen_mex.py --list');
%! assert(status, 0);
%! names = strsplit(strtrim(listed));
%! assert(sort(names(:)), sort(ricemath_helmholtz_mex('functions')));
%! for idx = 1:numel(names)
%!     assert(exist(fullfile(root, 'matlab', 'generated', '+ricemath', ...
%!                           '+helmholtz', [names{idx}, '.m']), 'file'), 2);
%! end

%!test
%! invalid = {NaN, Inf, 1.5, 2147483648, -2147483649, 1i, sparse(1), {1}};
%! for idx = 1:numel(invalid)
%!     caught = false;
%!     try
%!         ricemath.helmholtz.error_kind(invalid{idx});
%!     catch err
%!         caught = strcmp(err.identifier, 'ricemath:helmholtz:invalid_input');
%!     end
%!     assert(caught);
%! end

%!test
%! calls = {{'version', 1}, {'error_kind'}, {'error_kind', 1, 2}, {'missing'}, {1}};
%! for idx = 1:numel(calls)
%!     caught = false;
%!     try
%!         ricemath_helmholtz_call(calls{idx}{:});
%!     catch err
%!         caught = strcmp(err.identifier, 'ricemath:helmholtz:invalid_input');
%!     end
%!     assert(caught);
%! end

%!test
%! [status, skipped] = system('python3 -I tools/matlab/gen_mex.py --list-skipped');
%! assert(status, 0);
%! names = strsplit(strtrim(skipped));
%! assert(any(strcmp(names, 'state')));
%! assert(any(strcmp(names, 'state_f32')));
%! assert(~any(strcmp(names, 'version')));
%! assert(system('python3 -I tools/matlab/gen_mex.py --check'), 0);
%! assert(~isempty(strfind(help('ricemath.helmholtz.error_kind'), 'int32 array')));
%! assert(~isempty(strfind(help('ricemath.helmholtz.error_kind_name'), 'cell array')));
%! assert(~isempty(strfind(help('ricemath.helmholtz.version'), 'character row')));

%!test
%! % Dispatch must reject a name with a hidden suffix rather than truncate it.
%! caught = false;
%! try
%!     ricemath_helmholtz_call(['version', char(0), 'suffix']);
%! catch err
%!     caught = strcmp(err.identifier, 'ricemath:helmholtz:invalid_input');
%! end
%! assert(caught);

%!test
%! % Exercise generation in an isolated tree, without altering tracked outputs.
%! root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
%! sandbox = tempname(fullfile(root, 'target', 'matlab'));
%! mkdir(fullfile(sandbox, 'tools', 'matlab'));
%! mkdir(fullfile(sandbox, 'capi', 'include'));
%! copyfile(fullfile(root, 'tools', 'matlab', 'gen_mex.py'), ...
%!          fullfile(sandbox, 'tools', 'matlab'));
%! copyfile(fullfile(root, 'capi', 'include', 'ricemath_helmholtz.h'), ...
%!          fullfile(sandbox, 'capi', 'include'));
%! command = ['python3 -I "', fullfile(sandbox, 'tools', 'matlab', 'gen_mex.py'), '"'];
%! assert(system(command), 0);
%! wrapper = fullfile(sandbox, 'matlab', 'generated', '+ricemath', ...
%!                    '+helmholtz', 'version.m');
%! fid = fopen(wrapper, 'a');
%! fprintf(fid, '%% hand edit\n');
%! fclose(fid);
%! [status, difference] = system([command, ' --check']);
%! assert(status, 1);
%! assert(~isempty(strfind(difference, '-% hand edit')));
%! assert(system(command), 0);
%! fid = fopen(fullfile(sandbox, 'matlab', 'generated', 'stale.m'), 'w');
%! fclose(fid);
%! [status, difference] = system([command, ' --check']);
%! assert(status, 1);
%! assert(~isempty(strfind(difference, 'stale.m')));
