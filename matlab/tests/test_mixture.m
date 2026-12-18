function test_mixture()
    % TEST_MIXTURE Mixture and departure wrappers against the generated reference tables.
    %   TEST_MIXTURE() contains Octave test blocks run by RUN_TESTS.
    % Copyright (c) 2026 Kevin J. Rice
end

%!function rows = mix_rows(name)
%!  % Rows of tests/data/<name>.tsv as cells of tab fields; comment and header lines dropped.
%!  root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
%!  lines = strsplit(strtrim(fileread(fullfile(root, 'tests', 'data', [name, '.tsv']))), "\n");
%!  rows = {};
%!  for idx = 1:numel(lines)
%!    if isempty(lines{idx}) || lines{idx}(1) == '#' || strncmp(lines{idx}, 'function', 8)
%!      continue
%!    end
%!    rows{end + 1} = strsplit(lines{idx}, "\t", 'CollapseDelimiters', false); %#ok<AGROW>
%!  end
%!endfunction

%!function ok = mix_close(got, want, kind)
%!  % Within 64 epsilon of the reference, the rule of the Go and C layers.
%!  ok = all(abs(double(got(:)) - want(:)) <= 64 * double(eps(kind)) * max(abs(want(:)), 1));
%!endfunction

%!function want = mix_want(rows, fn, case_name, out)
%!  % Reference numbers of one output of one case, in index order.
%!  want = [];
%!  for idx = 1:numel(rows)
%!    r = rows{idx};
%!    if strcmp(r{1}, fn) && strcmp(r{2}, case_name) && strcmp(r{3}, out)
%!      want(end + 1, 1) = str2double(r{5}); %#ok<AGROW>
%!    end
%!  end
%!endfunction

%!function x = mix_x(case_name)
%!  % Compositions of the generator cases.
%!  switch case_name
%!    case 'binary'
%!      x = [0.25; 0.75];
%!    case 'ternary'
%!      x = [0.25; 0.375; 0.375];
%!    otherwise
%!      x = [1; 0];
%!  end
%!endfunction

%!function pure = mix_pure(n)
%!  % Critical temperature and density of the first N components.
%!  all = [200, 8000; 300, 5000; 400, 3000];
%!  pure = all(1:n, :);
%!endfunction

%!function parts = mix_components(n)
%!  % The first N components: one power and one Planck-Einstein ideal term, two power terms.
%!  data = [0.5, -0.25, 2.5, 0.75, -0.5, 1.5, 2, 0.5, -1.25; ...
%!          -1, 0.5, 3, -0.25, 1.5, 0.5, 1, -0.75, -0.5; ...
%!          0.25, 1, 3.5, 0.125, 2, 2, 0.5, 0.25, -1.75];
%!  pure = mix_pure(3);
%!  parts = cell(1, n);
%!  for idx = 1:n
%!    a = data(idx, :);
%!    parts{idx} = struct('critical', struct('t_c', pure(idx, 1), 'rho_c', pure(idx, 2)), ...
%!      'ideal', struct('a1', a(1), 'a2', a(2), 'c', a(3), 'power', [a(4), a(5)], ...
%!                      'planck', [a(6), a(7)]), ...
%!      'residual', struct('power', [a(8), 1, 0.5, 0, 0; a(9), 2, 1.5, 1, 1], ...
%!                         'gauss', zeros(0, 7), 'nonanalytic', zeros(0, 8)));
%!  end
%!endfunction

%!function pairs = mix_pairs(n)
%!  % Departure pairs of the generator: shared power and GERG terms with own factors.
%!  power = [0.5, 1, 0.5, 0, 0; -0.25, 2, 1.5, 1, 1; -0.125, 3, 0.75, 0, 0];
%!  gerg = [0.375, 2, 1.25, 1, 0.5, 0.75, 0.5; 0.625, 1, 2, 0.5, 0.25, 0.25, 0.75; ...
%!          -0.5, 3, 1, 1.25, 0.5, 0.5, 0.25];
%!  all = {struct('f', 0.75, 'power', power(1:2, :), 'gerg', gerg(1, :)), ...
%!         struct('f', 1.25, 'power', power(1:2, :), 'gerg', gerg(1, :)), ...
%!         struct('f', 1, 'power', power(3, :), 'gerg', gerg(2:3, :))};
%!  pairs = all(1:n * (n - 1) / 2);
%!endfunction

%!test
%! % Given the generator cases, when reducing_gerg and reducing_lj run,
%! % then results match tests/data/mixture.tsv.
%! rows = mix_rows('mixture');
%! gerg = [1.25, 0.875, 0.75, 1.125; 0.875, 1.25, 1.5, 0.75; 1.0625, 0.9375, 0.9375, 1.0625];
%! lj = [-12.5, 2^-16; 8, -2^-17; 4, 2^-18];
%! for name = {'binary', 'ternary', 'pure'}
%!     x = mix_x(name{1});
%!     n = numel(x);
%!     np = n * (n - 1) / 2;
%!     for fn = {'reducing_gerg', 'reducing_lj'}
%!         table = gerg;
%!         if strcmp(fn{1}, 'reducing_lj')
%!             table = lj;
%!         end
%!         wrapper = str2func(['ricemath.helmholtz.', fn{1}]);
%!         r = wrapper(x, mix_pure(n), table(1:np, :));
%!         assert(mix_close(r.out, [mix_want(rows, fn{1}, name{1}, 't_r'); ...
%!                                  mix_want(rows, fn{1}, name{1}, 'rho_r')], 'double'));
%!         assert(mix_close(r.dt_dx, mix_want(rows, fn{1}, name{1}, 'dt_r'), 'double'));
%!         assert(mix_close(r.drho_dx, mix_want(rows, fn{1}, name{1}, 'drho_r'), 'double'));
%!     end
%! end

%!test
%! % Given the generator cases, when mixture_alpha runs,
%! % then ideal, residual and derivatives match the table.
%! rows = mix_rows('mixture');
%! reducing = struct('t_r', 320, 'rho_r', 5120);
%! for name = {'binary', 'ternary', 'pure'}
%!     x = mix_x(name{1});
%!     r = ricemath.helmholtz.mixture_alpha(x, mix_components(numel(x)), reducing, 0.5, 1.25);
%!     assert(mix_close(r.out(1:6), mix_want(rows, 'mixture_alpha', name{1}, 'ideal'), 'double'));
%!     want = mix_want(rows, 'mixture_alpha', name{1}, 'residual');
%!     assert(mix_close(r.out(7:12), want, 'double'));
%!     want_da0 = mix_want(rows, 'mixture_alpha', name{1}, 'da0');
%!     assert(mix_close(r.ideal_dx(x > 0), want_da0, 'double'));
%!     assert(all(r.ideal_dx(x == 0) == -inf));
%!     assert(mix_close(r.residual_dx, mix_want(rows, 'mixture_alpha', name{1}, 'dar'), 'double'));
%! end

%!test
%! % Given the generator cases, when departure and mixture_alpha_departure run,
%! % then results match tests/data/departure.tsv.
%! rows = mix_rows('departure');
%! reducing = struct('t_r', 320, 'rho_r', 5120);
%! for name = {'binary', 'ternary', 'pure'}
%!     x = mix_x(name{1});
%!     n = numel(x);
%!     for fn = {'departure', 'mixture_alpha_departure'}
%!         want = [];
%!         for idx = 1:numel(rows)
%!             if strcmp(rows{idx}{1}, fn{1}) && strcmp(rows{idx}{2}, name{1})
%!                 want = str2double(rows{idx}(3:end)).';
%!             end
%!         end
%!         assert(numel(want), 6 + n);
%!         if strcmp(fn{1}, 'departure')
%!             r = ricemath.helmholtz.departure(x, mix_pairs(n), 1.25, 0.875);
%!             got = [r.out; r.dx];
%!         else
%!             r = ricemath.helmholtz.mixture_alpha_departure(x, mix_components(n), ...
%!                 reducing, 0.5, 1.25, mix_pairs(n));
%!             got = [r.out(7:12); r.residual_dx];
%!         end
%!         assert(mix_close(got, want, 'double'));
%!     end
%! end

%!test
%! % Given a single precision wrapper, when it runs, then it agrees within 64 single epsilon.
%! rows = mix_rows('mixture');
%! r = ricemath.helmholtz.reducing_gerg_f32(mix_x('binary'), mix_pure(2), ...
%!     [1.25, 0.875, 0.75, 1.125]);
%! assert(class(r.out), 'single');
%! assert(mix_close(r.out, [mix_want(rows, 'reducing_gerg', 'binary', 't_r'); ...
%!                          mix_want(rows, 'reducing_gerg', 'binary', 'rho_r')], 'single'));

%!test
%! % Given bad compositions or pairs, when departure runs, then the error names the field.
%! [~, err] = ricemath.helmholtz.departure([0.5; 0.25], mix_pairs(2), 1.25, 0.875);
%! assert(mod(err.status, 256), 1);
%! assert(err.field, 'x');
%! [~, err] = ricemath.helmholtz.departure([0.5; 0.5], mix_pairs(2), -1, 0.875);
%! assert(err.field, 'delta');
%! caught = false;
%! try
%!     ricemath.helmholtz.departure([0.5; 0.5], 1, 1.25, 0.875);
%! catch e
%!     caught = strcmp(e.identifier, 'ricemath:helmholtz:invalid_input');
%! end
%! assert(caught);
