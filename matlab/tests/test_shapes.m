function test_shapes()
    % TEST_SHAPES Term-table wrappers: C results bit for bit, empty tables, bad shapes.
    %   TEST_SHAPES() contains Octave test blocks run by RUN_TESTS.
    % Copyright (c) 2026 Kevin J. Rice
end

%!function cases = shape_cases()
%!   % Expected bits come from one run of each Rust function through its C entry point,
%!   % on the inputs listed here (single functions: the same inputs rounded to single).
%!   cases = { ...
%!     'ancillary_pressure', {[-7.8, 1; 1.2, 1.5], 300, 4e6, 280}, '4141df7d15092608'; ...
%!     'ancillary_pressure_f32', {[-7.8, 1; 1.2, 1.5], 300, 4e6, 280}, '4a0efbe8'; ...
%!     'ancillary_liquid_density', {[-7.8, 1; 1.2, 1.5], 300, 1e4, 280}, '40b38e8f21f3660d'; ...
%!     'ancillary_liquid_density_f32', {[-7.8, 1; 1.2, 1.5], 300, 1e4, 280}, '459c7479'; ...
%!     'ancillary_vapor_density', {[-7.8, 1; 1.2, 1.5], 300, 1e4, 280}, '40b7b54944b31e5c'; ...
%!     'ancillary_vapor_density_f32', {[-7.8, 1; 1.2, 1.5], 300, 1e4, 280}, '45bdaa49'; ...
%!     'ancillary_pressure_dt', {[-7.8, 1; 1.2, 1.5], 300, 4e6, 280}, '40f013752eea9543'; ...
%!     'ancillary_pressure_dt_f32', {[-7.8, 1; 1.2, 1.5], 300, 4e6, 280}, '47809ba9'; ...
%!     'ancillary_liquid_density_dt', {[-7.8, 1; 1.2, 1.5], 300, 1e4, 280}, '406e904214eb0b13'; ...
%!     'ancillary_liquid_density_dt_f32', {[-7.8, 1; 1.2, 1.5], 300, 1e4, 280}, '43748211'; ...
%!     'ancillary_vapor_density_dt', {[-7.8, 1; 1.2, 1.5], 300, 1e4, 280}, '40628cc42549041a'; ...
%!     'ancillary_vapor_density_dt_f32', {[-7.8, 1; 1.2, 1.5], 300, 1e4, 280}, '43146620'; ...
%!     'surface_tension', {[-7.8, 1; 1.2, 1.5], 300, 280}, 'bfdff540e8bbc34b'; ...
%!     'surface_tension_f32', {[-7.8, 1; 1.2, 1.5], 300, 280}, 'beffaa09'; ...
%!     'surface_tension_dt', {[-7.8, 1; 1.2, 1.5], 300, 280}, '3f9909a1dbe35d09'; ...
%!     'surface_tension_dt_f32', {[-7.8, 1; 1.2, 1.5], 300, 280}, '3cc84d0f'; ...
%!     'ancillary_temperature', {[-7.8, 1; 1.2, 1.5], 300, 4e6, 200, 2e6}, '4071276acb6b4022'; ...
%!     'ancillary_temperature_f32', {[-7.8, 1; 1.2, 1.5], 300, 4e6, 200, 2e6}, '43893b58'; ...
%!     'power_terms', {[0.5, 1, 0.25, 0, 0; -0.3, 2, 1.5, 2, 1], 0.8, 1.2}, ...
%!         ['3fd246c930bee2ce 3fd9d3a31ac79e13 bfb4422ff7a924a2 ', ...
%!          '3fe2604dced8cc2e bfa4d5ebc0acc1da bfbfb31a383b387a']; ...
%!     'power_terms_f32', {[0.5, 1, 0.25, 0, 0; -0.3, 2, 1.5, 2, 1], 0.8, 1.2}, ...
%!         '3e923649 3ece9d19 bda21183 3f13026f bd26af5a bdfd98d2'; ...
%!     'gauss_terms', {[0.4, 2, 1.1, 1, 1.2, 1.1, 0.9], 0.8, 1.2}, ...
%!         ['3fd3963c7e35aa92 3fea713810c87312 3fca81eee16ac304 ', ...
%!          '3fe533e929e6e4ca 3fe1e4813e8e76d6 bfea804a2161a0ae']; ...
%!     'gauss_terms_f32', {[0.4, 2, 1.1, 1, 1.2, 1.1, 0.9], 0.8, 1.2}, ...
%!         '3e9cb1e5 3f5389c1 3e540f76 3f299f48 3f0f2409 bf540253'; ...
%!     'nonanalytic_terms', {[0.3, 3.5, 0.85, 0.3, 0.7, 0.3, 10, 275], 0.8, 1.2}, ...
%!         ['3e86bbb8d58e40de 3eb040220efaf008 bef20076900ca018 ', ...
%!          '3eafd2c5004274c1 bf19d778ee5176a5 3f5adcae8bf845b4']; ...
%!     'nonanalytic_terms_f32', {[0.3, 3.5, 0.85, 0.3, 0.7, 0.3, 10, 275], 0.8, 1.2}, ...
%!         '3435dd97 358200ee b7900390 357e95db b8cebb93 3ad6e544'; ...
%!     'double_exp_terms', {[0.2, 1, 0.9, 2, 1, 1, 0.5], 0.8, 1.2}, ...
%!         ['3fabef049d62f257 bf938db66e2ba9a7 3f8bef049d62f257 ', ...
%!          'bfc805e020f3d068 bf738db66e2ba9a7 bf9f6ce5310f50a1']; ...
%!     'double_exp_terms_f32', {[0.2, 1, 0.9, 2, 1, 1, 0.5], 0.8, 1.2}, ...
%!         '3d5f7824 bc9c6db6 3c5f7820 be402f00 bb9c6db3 bcfb6729'; ...
%!     'sinh_cosh_terms', {[1.5, 2], [0.7, 3], 1.2}, ...
%!         ['3fe066eceade9f18 0000000000000000 3fee7e55547d8388 ', ...
%!          '0000000000000000 0000000000000000 bfcc1b92109ea01f']; ...
%!     'sinh_cosh_terms_f32', {[1.5, 2], [0.7, 3], 1.2}, ...
%!         '3f033768 00000000 3f73f2ac 00000000 00000000 be60dc8e'
%!   };
%!endfunction

%!function text = bits(value)
%!   text = strjoin(cellstr(num2hex(value(:))).', ' ');
%!endfunction

%!function code = failure_id(name, args)
%!   code = '';
%!   try
%!       ricemath_helmholtz_call(name, args{:});
%!   catch err
%!       code = err.identifier;
%!   end
%!endfunction

%!function kind = result_class(name)
%!   kind = 'double';
%!   if numel(name) > 4 && strcmp(name(end - 3:end), '_f32')
%!       kind = 'single';
%!   end
%!endfunction

%!test
%! % One valid input per wrapper gives the Rust bits, with the class and shape of the result.
%! cases = shape_cases();
%! assert(size(cases, 1), 28);
%! for idx = 1:size(cases, 1)
%!     name = cases{idx, 1};
%!     result = ricemath.helmholtz.(name)(cases{idx, 2}{:});
%!     assert(bits(result), cases{idx, 3}, name);
%!     assert(class(result), result_class(name));
%!     assert(size(result, 2), 1);
%!     assert(size(result, 1), 1 + 5 * ~isempty(strfind(name, 'terms')));
%! end

%!test
%! % A table with more than 64 rows, or with the wrong column count, is invalid input.
%! cases = shape_cases();
%! for idx = 1:size(cases, 1)
%!     name = cases{idx, 1};
%!     args = cases{idx, 2};
%!     long = args;
%!     long{1} = repmat(args{1}(1, :), 65, 1);
%!     assert(failure_id(name, long), 'ricemath:helmholtz:invalid_input', name);
%!     narrow = args;
%!     narrow{1} = [args{1}, zeros(size(args{1}, 1), 1)];
%!     assert(failure_id(name, narrow), 'ricemath:helmholtz:invalid_input', name);
%!     scalar = args;
%!     scalar{end} = [1, 2];
%!     assert(failure_id(name, scalar), 'ricemath:helmholtz:invalid_input', name);
%! end

%!test
%! % Empty tables are allowed where Rust allows an empty slice; 64 rows is the largest table.
%! zero = '0000000000000000';
%! empty_sum = strjoin(repmat({zero}, 1, 6), ' ');
%! assert(bits(ricemath.helmholtz.power_terms(zeros(0, 5), 0.8, 1.2)), empty_sum);
%! assert(bits(ricemath.helmholtz.power_terms([], 0.8, 1.2)), empty_sum);
%! assert(bits(ricemath.helmholtz.sinh_cosh_terms([], zeros(0, 2), 1.2)), empty_sum);
%! full = repmat([0.5, 1, 0.25, 0, 0], 64, 1);
%! assert(size(ricemath.helmholtz.power_terms(full, 0.8, 1.2)), [6, 1]);
%! assert(ricemath.helmholtz.power_terms(full, 0.8, 1.2), ...
%!        64 * ricemath.helmholtz.power_terms(full(1, :), 0.8, 1.2), 1e-12);

%!test
%! % Bad element types, bad integer fields and C errors name the C error kind.
%! id = 'ricemath:helmholtz:invalid_input';
%! assert(failure_id('power_terms', {{1}, 0.8, 1.2}), id);
%! assert(failure_id('power_terms', {[0.5, 1.5, 0.25, 0, 0], 0.8, 1.2}), id);
%! assert(failure_id('power_terms', {[0.5, -1, 0.25, 0, 0], 0.8, 1.2}), id);
%! assert(failure_id('power_terms', {[0.5, 5e9, 0.25, 0, 0], 0.8, 1.2}), id);
%! assert(failure_id('power_terms', {[0.5, 1i, 0.25, 0, 0], 0.8, 1.2}), id);
%! assert(failure_id('power_terms', {sparse(1), 0.8, 1.2}), id);
%! assert(failure_id('power_terms', {zeros(0, 5), 0.8}), id);
%! assert(failure_id('power_terms', {zeros(2, 2, 2), 0.8, 1.2}), id);
%! assert(failure_id('power_terms', {zeros(0, 5), 'a', 1.2}), id);
%! assert(failure_id('ancillary_pressure', {[-7.8, 1], 300, 4e6, NaN}), id);

%!test
%! % The generator lists every wrapper and still names the unbound functions.
%! [status, skipped] = system('python3 -I tools/matlab/gen_mex.py --list-skipped');
%! assert(status, 0);
%! names = strsplit(strtrim(skipped));
%! assert(~any(strcmp(names, 'power_terms_f32')));
%! assert(~any(strcmp(names, 'ancillary_temperature')));
%! assert(any(strcmp(names, 'saturation_p_from_ancillary')));
%! assert(system('python3 -I tools/matlab/gen_mex.py --check'), 0);

%!test
%! % Given all header prototypes, generation leaves no unbound exports.
%! [status, skipped] = system('python3 -I tools/matlab/gen_mex.py --list-skipped');
%! assert(status, 0);
%! assert(skipped, '');
%! assert(exist('ricemath.helmholtz.saturation_p_from_ancillary', 'file') ~= 0);
