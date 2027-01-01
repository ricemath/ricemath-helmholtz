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
%! % Given the new C number forms, only forms of supported plain calls may be skipped.
%! [status, listed] = system('python3 -I tools/matlab/gen_mex.py --list');
%! assert(status, 0);
%! supported = strsplit(strtrim(listed));
%! omitted = strsplit(strtrim(skipped));
%! root = fileparts(fileparts(fileparts(which('test_part1'))));
%! header = fileread(fullfile(root, 'capi', 'include', 'ricemath_helmholtz.h'));
%! forms = regexp(header, 'rm_helmholtz_(\w+_(?:ratio|i64))\(', 'tokens');
%! expected = cellfun(@(name) name{1}, forms, 'UniformOutput', false);
%! assert(sort(omitted(:)), sort(expected(:)));
%! for idx = 1:numel(omitted)
%!     plain = regexprep(omitted{idx}, '_(ratio|i64)$', '');
%!     assert(any(strcmp(supported, plain)), omitted{idx});
%! end
%! page = fileread(fullfile(root, 'docs', 'language-coverage.md'));
%! for suffix = {'ratio', 'i64'}
%!     reason = ['| matlab | *_', suffix{1}, ...
%!               ' | the forms of this language come with its own task |'];
%!     assert(~isempty(strfind(page, reason)), reason);
%! end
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
%! copyfile(fullfile(root, 'capi', 'include', 'ricemath_helmholtz_uncertain.h'), ...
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

%!test
%! % Given independent water rows, both precisions preserve reference bounds and errors.
%! root = fileparts(fileparts(fileparts(which('test_part1'))));
%! names = {'water_viscosity', 'water_conductivity', 'water_melting'};
%! checked = 0;
%! for single_mode = [false, true]
%!     suffix = '';
%!     if single_mode, suffix = '_f32'; end
%!     for file_idx = 1:numel(names)
%!         source = fullfile(root, 'tests', 'data', [names{file_idx}, '.tsv']);
%!         lines = strsplit(fileread(source), "\n");
%!         for row = 1:numel(lines)
%!             line = strtrim(lines{row});
%!             if isempty(line) || line(1) == '#' || strncmp(line, 'function', 8), continue; end
%!             a = strsplit(line, "\t");
%!             fn = ['ricemath.helmholtz.', a{1}, suffix];
%!             if file_idx < 3
%!                 vals = cellfun(@str2double, a(2:end));
%!                 if single_mode, vals = single(vals); end
%!                 args = {vals(1), vals(2)};
%!                 if !isempty(strfind(a{1}, 'enhanced'))
%!                     if file_idx == 1
%!                         args = [args, {vals(3), vals(4)}];
%!                     else
%!                         c = struct('cp', vals(3), 'cv', vals(4), 'viscosity', vals(5), ...
%!                                    'drho_dp', vals(6), 'drho_dp_ref', vals(7));
%!                         args = [args, {c}];
%!                     end
%!                 end
%!                 got = double(feval(fn, args{:}));
%!                 ocol = 6;
%!                 if file_idx == 2, ocol = 9; end
%!                 rel = str2double(a{ocol + 2 + single_mode});
%!                 assert(abs(got - str2double(a{ocol})) <= rel * abs(str2double(a{ocol})));
%!                 assert(abs(got - str2double(a{ocol+1})) <= rel * abs(str2double(a{ocol+1})));
%!                 args{1} = cast(0, class(vals));
%!                 [ignored, err] = feval(fn, args{:});
%!                 assert(err.kind_name, 'invalid_input');
%!             else
%!                 forms = {'Ih', 'III', 'V', 'VI', 'VII'};
%!                 ice = find(strcmp(forms, a{2})) - 1;
%!                 if isempty(ice), ice = 0; end
%!                 t = str2double(a{3});
%!                 if single_mode, t = single(t); end
%!                 bad = !strcmp(a{4}, '-');
%!                 rel = str2double(a{6 + single_mode});
%!                 if !bad && single_mode && (str2double(a{5}) < 1e-30 || rel > .05), continue; end
%!                 if strcmp(a{1}, 'melting_range')
%!                     got = feval(fn, ice);
%!                     if isstruct(got), got = [got.lo, got.hi]; end
%!                     got = double(got(str2double(a{3}) + 1)); rel = 1e-6;
%!                 else
%!                     args = {t};
%!                     if strcmp(a{1}, 'melting_pressure'), args = {ice, t}; end
%!                     [got, err] = feval(fn, args{:});
%!                     if bad
%!                         assert(err.kind_name, 'invalid_input');
%!                         checked = checked + 1;
%!                         continue;
%!                     end
%!                 end
%!                 assert(abs(double(got) - str2double(a{5})) <= rel * abs(str2double(a{5})));
%!             end
%!             checked = checked + 1;
%!         end
%!     end
%! end
%! assert(checked > 200);

%!test
%! % Given the documented water calls, their measured output remains on the page.
%! root = fileparts(fileparts(fileparts(which('test_part1'))));
%! text = fileread(fullfile(root, 'docs', 'matlab.md'));
%! c = struct('cp', 4200, 'cv', 4000, 'viscosity', .001, 'drho_dp', 0, 'drho_dp_ref', 0);
%! names = {'viscosity', 'enhanced viscosity', 'conductivity', 'enhanced conductivity', ...
%!          'melting pressure', 'sublimation pressure', 'melting lower', 'melting upper'};
%! r = ricemath.helmholtz.melting_range(0);
%! if isstruct(r), r = [r.lo, r.hi]; end
%! values = [ricemath.helmholtz.water_viscosity(298.15, 998), ...
%!           ricemath.helmholtz.water_viscosity_enhanced(298.15, 998, 0, 0), ...
%!           ricemath.helmholtz.water_conductivity(298.15, 998), ...
%!           ricemath.helmholtz.water_conductivity_enhanced(298.15, 998, c), ...
%!           ricemath.helmholtz.melting_pressure(0, 260), ...
%!           ricemath.helmholtz.sublimation_pressure(230), r(1), r(2)];
%! for idx = 1:numel(values)
%!     assert(!isempty(strfind(text, sprintf('%s = %.12g', names{idx}, values(idx)))));
%! end

%!test
%! % Given an unknown ice code, both range precisions report the invalid argument.
%! for suffix = {'', '_f32'}
%!     [value, err] = feval(['ricemath.helmholtz.melting_range', suffix{1}], -1);
%!     assert(isempty(value));
%!     assert(err.kind_name, 'invalid_input');
%!     assert(err.field, 'ice');
%! end
