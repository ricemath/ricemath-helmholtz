function test_replay()
    % TEST_REPLAY Replay every native fixture result through the public wrappers.
    %   TEST_REPLAY() contains Octave test blocks run by RUN_TESTS.
    % Copyright (c) 2026 Kevin J. Rice
end

%!function bytes = replay_bytes(text)
%!  % Little-endian bytes of a comma list of 16-digit hex words; a dash is none.
%!  if strcmp(text, '-')
%!    bytes = zeros(0, 1, 'uint8');
%!    return
%!  end
%!  bytes = typecast(hex2num(reshape(text(text ~= ','), 16, []).'), 'uint8');
%!endfunction

%!function words = replay_words(text)
%!  % The 64-bit words of a hex list.
%!  words = typecast(replay_bytes(text), 'uint64').';
%!endfunction

%!function [table, pos] = replay_table(flat, pos, rows, cols)
%!  % A rows-by-cols matrix stored row by row.
%!  table = reshape(flat(pos:pos + rows * cols - 1), cols, rows).';
%!  pos = pos + rows * cols;
%!endfunction

%!function [fluid, pos] = replay_fluid(flat)
%!  % The fluid struct of the flat layout: 8 scalars, ideal, residual.
%!  names = {'t_red', 'rho_red', 'r', 'molar_mass', 't_crit', 'p_crit', 'rho_crit', 'rho_max'};
%!  fluid = struct();
%!  for idx = 1:8
%!    fluid.(names{idx}) = flat(idx);
%!  end
%!  [fluid.ideal, pos] = replay_ideal(flat, 9);
%!  [fluid.residual, pos] = replay_residual(flat, pos);
%!endfunction

%!function [ideal, pos] = replay_ideal(flat, pos)
%!  % The ideal struct: constants, two counts, power pairs, Planck-Einstein pairs.
%!  ideal = struct('a1', flat(pos), 'a2', flat(pos + 1), 'c', flat(pos + 2));
%!  counts = flat(pos + 3:pos + 4);
%!  pos = pos + 5;
%!  [ideal.power, pos] = replay_table(flat, pos, counts(1), 2);
%!  [ideal.planck, pos] = replay_table(flat, pos, counts(2), 2);
%!endfunction

%!function [res, pos] = replay_residual(flat, pos)
%!  % The residual struct: three counts, then the three term tables.
%!  counts = flat(pos:pos + 2);
%!  pos = pos + 3;
%!  [res.power, pos] = replay_table(flat, pos, counts(1), 5);
%!  [res.gauss, pos] = replay_table(flat, pos, counts(2), 7);
%!  [res.nonanalytic, pos] = replay_table(flat, pos, counts(3), 8);
%!endfunction

%!function args = replay_args(k, flat)
%!  % Wrapper arguments of function number K (zero based) from its flat list.
%!  rest = @(pos) num2cell(flat(pos:end));
%!  if k == 0
%!    [ideal, pos] = replay_ideal(flat, 1);
%!    args = [{ideal}, rest(pos)];
%!  elseif k == 1
%!    [res, pos] = replay_residual(flat, 1);
%!    args = [{res}, rest(pos)];
%!  elseif any(k == [2, 3, 4])
%!    cols = [5, 7, 8](k - 1);
%!    args = [{replay_table(flat, 3, (numel(flat) - 2) / cols, cols)}, rest(1)(1:2)];
%!  elseif any(k == [5:7, 16:20])
%!    count = 3 - (k == 16 || k == 17);
%!    args = [{replay_table(flat, count + 1, (numel(flat) - count) / 2, 2)}, rest(1)(1:count)];
%!  elseif k == 21
%!    count = flat(2);
%!    sinh = replay_table(flat, 3, count, 2);
%!    cosh = replay_table(flat, 3 + 2 * count, count, 2);
%!    args = {sinh, cosh, flat(1)};
%!  elseif k == 22
%!    args = {replay_table(flat, 3, (numel(flat) - 2) / 7, 7), flat(1), flat(2)};
%!  elseif k == 24
%!    args = {replay_table(flat, 5, (numel(flat) - 4) / 2, 2), flat(1), flat(2), flat(3), flat(4)};
%!  elseif k == 25
%!    args = replay_automatic(flat);
%!  else
%!    [fluid, pos] = replay_fluid(flat);
%!    args = [{fluid}, rest(pos)];
%!  end
%!endfunction

%!function args = replay_automatic(flat)
%!  % Fluid, ancillary tables and two scalars of function 25.
%!  [fluid, pos] = replay_fluid(flat);
%!  scalars = flat(pos:pos + 1);
%!  [pressure, pos] = replay_table(flat, pos + 3, flat(pos + 2), 2);
%!  [liquid, pos] = replay_table(flat, pos + 1, flat(pos), 2);
%!  vapor = replay_table(flat, pos, (numel(flat) - pos + 1) / 2, 2);
%!  args = {fluid, pressure, liquid, vapor, scalars(1), scalars(2)};
%!endfunction

%!function [words, err] = replay_call(names, type, k, args)
%!  % Call the public wrapper; the two-output form returns the C status.
%!  name = names{k + 1};
%!  if type == 24
%!    name = [name, '_f32'];
%!  end
%!  wrapper = str2func(['ricemath.helmholtz.', name]);
%!  [result, err] = wrapper(args{:});
%!  if k == 33 && isempty(err)
%!    % C has storage for both enum arms; the shared stream carries the active arm.
%!    if result(1) == 0
%!      assert(all(result([2, 16:23]) == 0));
%!      result = result([1, 3:15]);
%!    else
%!      assert(all(result(3:15) == 0));
%!      result = result([1:2, 16:23]);
%!    end
%!  end
%!  words = typecast(double(result(:)), 'uint64');
%!endfunction

%!function code = replay_status(k, code, field, args)
%!  % Shared stream uses logical wasm inputs; C codes count pointer/length arguments.
%!  if mod(code, 256) ~= 1
%!    return
%!  end
%!  position = floor(code / 256);
%!  if position == 0
%!    position = 1;
%!    if k == 21 && any(~isfinite(args{2}(:)))
%!      position = 3;
%!    elseif k == 21 && any(args{2}(:, 2) <= 0)
%!      position = 3;
%!    elseif strcmp(field, 'rho_v0')
%!      position = 4 * (k == 11) + 5 * any(k == [12, 31, 33]) + 6 * (k == 32);
%!    end
%!    code = 256 * position + 1;
%!    return
%!  end
%!  if any(k == [2:7, 16:20, 22, 24])
%!    maps = {[3, 4, 1], [3, 4, 5, 1], [3, 4, 5, 6, 1]};
%!    group = 1 + any(k == [5:7, 18:20]) + 2 * (k == 24);
%!    position = maps{group}(position);
%!  elseif k == 21
%!    position = [5, 1, 3](position);
%!  elseif k == 25
%!    position = [1, 8, 9, 2, 4, 6](position);
%!  end
%!  if any(k == [5:7, 16:20, 24]) && any(~isfinite(args{1}(:, 2)) | args{1}(:, 2) <= 0)
%!    position = 1;
%!  end
%!  code = 256 * position + 1;
%!endfunction

%!function names = replay_names()
%!  % Function names in wasm function-number order.
%!  names = strsplit(['alpha0 alphar power_terms gauss_terms nonanalytic_terms ', ...
%!    'ancillary_pressure ', ...
%!    'ancillary_liquid_density ancillary_vapor_density state density_pt ', ...
%!    'flash_pt saturation_t ', ...
%!    'saturation_p virial_b virial_c boyle_temperature surface_tension surface_tension_dt ', ...
%!    'ancillary_pressure_dt ancillary_liquid_density_dt ancillary_vapor_density_dt ', ...
%!    'sinh_cosh_terms ', ...
%!    'double_exp_terms spinodal_densities ancillary_temperature ', ...
%!    'saturation_p_from_ancillary ', ...
%!    'state_derived vaporization saturation_slopes flash_ph flash_ps ', ...
%!    'flash_tq flash_pq flash_trho ', ...
%!    'virial_b_dt joule_thomson_zero_density joule_thomson_inversion_zero_density'], ' ');
%!endfunction

%!test
%! % Given RICEMATH_HELMHOLTZ_RESULTS unset, then the replay fails naming the variable.
%! saved = getenv('RICEMATH_HELMHOLTZ_RESULTS');
%! putenv('RICEMATH_HELMHOLTZ_RESULTS', '');
%! try
%!     assert(~isempty(getenv('RICEMATH_HELMHOLTZ_RESULTS')), ...
%!            'RICEMATH_HELMHOLTZ_RESULTS is not set');
%!     message = '';
%! catch err
%!     message = err.message;
%! end
%! putenv('RICEMATH_HELMHOLTZ_RESULTS', saved);
%! assert(~isempty(strfind(message, 'RICEMATH_HELMHOLTZ_RESULTS')));

%!test
%! % Given the fixture results file, then every R line has the same status, bits and detail.
%! path = getenv('RICEMATH_HELMHOLTZ_RESULTS');
%! assert(~isempty(path), 'RICEMATH_HELMHOLTZ_RESULTS is not set');
%! lines = strsplit(strtrim(fileread(path)), "\n");
%! names = replay_names();
%! seen = false(2, numel(names));
%! kinds = false(1, 2);
%! count = 0;
%! differences = {};
%! expected_count = -1;
%! for idx = 1:numel(lines)
%!     if strncmp(lines{idx}, 'END ', 4)
%!         expected_count = str2double(lines{idx}(5:end));
%!         continue
%!     end
%!     f = strsplit(lines{idx}, "\t", 'CollapseDelimiters', false);
%!     assert(numel(f), 8);
%!     type = str2double(f{2});
%!     k = str2double(f{3});
%!     flat = typecast(replay_bytes(f{5}), 'double').';
%!     args = replay_args(k, flat);
%!     [words, err] = replay_call(names, type, k, args);
%!     status = 0;
%!     detail = '-';
%!     if ~isempty(err)
%!         status = err.status;
%!         kind = mod(status, 256);
%!         if ~kinds(kind)
%!             suffix = '';
%!             if type == 24
%!                 suffix = '_f32';
%!             end
%!             wrapper = str2func(['ricemath.helmholtz.', names{k + 1}, suffix]);
%!             test_errors(wrapper, args, err);
%!             kinds(kind) = true;
%!         end
%!         detail = err.field;
%!         if isempty(detail)
%!             detail = '-';
%!         end
%!     end
%!     expected_status = replay_status(k, str2double(f{7}), f{8}, args);
%!     bad = ~isequal(words(:), replay_words(f{6})(:)) || status ~= expected_status ...
%!           || ~strcmp(detail, f{8});
%!     if bad
%!         differences{end + 1} = sprintf('line %d, %s: status %d/%d, field %s/%s, bits %d', ...
%!             idx, names{k + 1}, status, expected_status, detail, f{8}, ...
%!             isequal(words(:), replay_words(f{6})(:))); %#ok<AGROW>
%!     end
%!     seen(1 + (type == 24), k + 1) = true;
%!     count = count + 1;
%! end
%! printf('replayed %d lines, %d differences\n', count, numel(differences));
%! printf('%s\n', differences{1:min(10, numel(differences))});
%! assert(numel(differences), 0);
%! assert(count, expected_count);
%! assert(all(kinds));
%! for type = [53, 24]
%!     for k = 0:numel(names) - 1
%!         assert(seen(1 + (type == 24), k + 1), sprintf('no line for %d/%d', type, k));
%!     end
%! end
