function test_uncertain()
    % TEST_UNCERTAIN Measured scalar structs reach the plain names through the MEX gateway.
    %   TEST_UNCERTAIN() contains Octave test blocks run by RUN_TESTS.
    % Copyright (c) 2026 Kevin J. Rice
end

%!function terms = synthetic_terms()
%! % Synthetic terms of tests/uncertain.rs: not a real-fluid model.
%! terms = [-4.0, 1.5; 1.25, 2.5; 0.75, 1.75];
%!endfunction

%!function m = measured(value, spread)
%! m = struct('value', value, 'std_dev', spread);
%!endfunction

%!function r = run_row(name, t)
%! % Call a name of tests/data/uncertain_reference.tsv with one measured or plain t.
%! terms = synthetic_terms();
%! ice = find(strcmp(name, {'melting_pressure_Ih', 'melting_pressure_III', 'melting_pressure_V', ...
%!                          'melting_pressure_VI', 'melting_pressure_VII'}));
%! if ~isempty(ice)
%!     r = ricemath.helmholtz.melting_pressure(ice - 1, t);
%! elseif strcmp(name, 'sublimation_pressure')
%!     r = ricemath.helmholtz.sublimation_pressure(t);
%! elseif any(strcmp(name, {'surface_tension', 'surface_tension_dt'}))
%!     r = ricemath.helmholtz.(name)(terms, 250, t);
%! else
%!     r = ricemath.helmholtz.(name)(terms, 250, 2e6, t);
%! end
%!endfunction

%!function rows = reference_rows()
%! text = fileread(fullfile('tests', 'data', 'uncertain_reference.tsv'));
%! rows = {};
%! for line = strsplit(strtrim(text), "\n")
%!     parts = strsplit(line{1}, "\t");
%!     if any(strcmp(parts{1}, {'anc', 'wat'}))
%!         rows(end + 1, :) = {parts{2}, str2double(parts{3}), str2double(parts{4}), ...
%!                             str2double(parts{5}), str2double(parts{6})}; %#ok<AGROW>
%!     end
%! end
%!endfunction

%!test
%! % Given plain numbers, when a function runs, then the result is a plain double as before.
%! v = ricemath.helmholtz.water_viscosity(300, 900);
%! assert(class(v), 'double');
%! assert(isscalar(v));
%! assert(v, ricemath.helmholtz.water_viscosity(300, 900));

%!test
%! % Given all-exact structs, then the nominal bits match the plain call and std_dev is 0.
%! v = ricemath.helmholtz.water_viscosity(300, 900);
%! r = ricemath.helmholtz.water_viscosity(measured(300, 0), 900);
%! assert(typecast(r.value, 'uint64'), typecast(v, 'uint64'));
%! assert(r.std_dev, 0);
%! assert(r.gradient, [0; 0] + r.gradient);
%! assert(size(r.gradient), [2, 1]);

%!test
%! % Given uncertain_reference.tsv, when measured structs arrive, then results agree.
%! rows = reference_rows();
%! assert(size(rows, 1) > 0);
%! for k = 1:size(rows, 1)
%!     [name, t, spread, grad, want] = rows{k, :};
%!     r = run_row(name, measured(t, spread));
%!     assert(abs(r.std_dev - want) <= 1e-9 * abs(want), [name ' std_dev']);
%!     assert(abs(r.gradient(1) - grad) <= 1e-9 * abs(grad), [name ' gradient']);
%!     plain = run_row(name, t);
%!     assert(typecast(r.value, 'uint64'), typecast(plain, 'uint64'));
%!     zero = run_row(name, measured(t, 0));
%!     assert(zero.std_dev, 0);
%! end

%!test
%! % Given a record and plain numbers, when the call mixes them, then the other inputs are exact.
%! r = ricemath.helmholtz.water_viscosity(300, measured(900, 5));
%! assert(r.std_dev, abs(r.gradient(2)) * 5, 1e-12 * r.std_dev);
%! assert(r.gradient(1) ~= 0);

%!test
%! % Given a struct array, then the error names the scalar-struct requirement.
%! caught = '';
%! try
%!     ricemath.helmholtz.water_viscosity([measured(300, 1); measured(301, 1)], 900);
%! catch err
%!     caught = err.message;
%! end
%! assert(~isempty(strfind(caught, 'scalar struct')));

%!test
%! % Given a bad std_dev, when MATLAB evaluates, then the error names std_dev.
%! for bad = [-1, Inf, NaN]
%!     caught = '';
%!     try
%!         ricemath.helmholtz.water_viscosity(measured(300, bad), 900);
%!     catch err
%!         caught = err.message;
%!     end
%!     assert(~isempty(strfind(caught, 'std_dev')));
%! end

%!test
%! % Given an out-of-range nominal value, when MATLAB evaluates, then the core reason is raised.
%! caught = '';
%! try
%!     ricemath.helmholtz.sublimation_pressure(measured(10, 0.1));
%! catch err
%!     caught = err.identifier;
%! end
%! assert(caught, 'ricemath:helmholtz:invalid_input');

%!test
%! % Given a nominal in range but two deviations outside, then full result and near_limit.
%! lastwarn('');
%! r = ricemath.helmholtz.sublimation_pressure(measured(50.2, 0.5));
%! [~, id] = lastwarn();
%! assert(isfinite(r.value) && isfinite(r.std_dev));
%! assert(id, 'ricemath:helmholtz:near_limit');

%!test
%! % Given a seam within two deviations and a small step, then near_limit and the scaled gradient.
%! lastwarn('');
%! r = ricemath.helmholtz.melting_pressure(0, measured(251.165, 0.5));
%! [msg, id] = lastwarn();
%! assert(id, 'ricemath:helmholtz:near_limit');
%! assert(r.std_dev > 0);
%! assert(abs(r.gradient) * 0.5 >= r.std_dev * (1 - 1e-9));
%! exact = ricemath.helmholtz.melting_pressure(0, measured(251.165, 0));
%! assert(exact.std_dev, 0);
%! assert(isfinite(exact.gradient) && exact.gradient ~= 0);

%!test
%! % Given a seam jump (step above 0.01 u), then the single output raises unavailable.
%! % The seam is the change of the conductivity formula, as in tests/uncertain_water.rs.
%! chi = 0.06 * (1.2e-7 * 0.40 / 0.13)^(1.239 / 0.630);
%! rho = 900;
%! dp = chi / (rho / 322 * (22.064e6 / 322));
%! crit = struct('cp', 4200, 'cv', 3800, 'viscosity', 2.5e-4, ...
%!               'drho_dp', measured(dp, dp * 1e-2), 'drho_dp_ref', 0);
%! caught = '';
%! try
%!     ricemath.helmholtz.water_conductivity_enhanced(400, rho, crit);
%! catch err
%!     caught = err.identifier;
%! end
%! assert(caught, 'ricemath:helmholtz:unavailable');
%! lastwarn('');
%! r = ricemath.helmholtz.water_conductivity_enhanced(measured(400, 50), rho, crit);
%! [~, id] = lastwarn();
%! assert(id, 'ricemath:helmholtz:near_limit');
%! assert(isfinite(r.value) && r.std_dev > 0);

%!test
%! % Given the page docs/matlab.md, then plain use comes first and the uncertainty section follows.
%! text = fileread(fullfile('docs', 'matlab.md'));
%! quick = strfind(text, '## Quick start');
%! unc = strfind(text, '## Measured inputs');
%! assert(~isempty(quick) && ~isempty(unc) && quick(1) < unc(1));
%! assert(isempty(strfind(lower(text(1:unc(1))), 'uncertain')));
%! section = text(unc(1):end);
%! for needle = {'independent', 'gradient', 'std_dev', 'handle', 'encoded as a `double`'}
%!     assert(~isempty(strfind(section, needle{1})), needle{1});
%! end
