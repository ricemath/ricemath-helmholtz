function failures = run_tests()
    % RUN_TESTS Run every Octave test file and return the failure count.
    %   FAILURES = RUN_TESTS() discovers test_*.m beside this function.
    % Copyright (c) 2026 Kevin J. Rice

    files = dir(fullfile(fileparts(mfilename('fullpath')), 'test_*.m'));
    failures = double(isempty(files));
    failed_files = {};
    for idx = 1:numel(files)
        [passed, total] = test(fullfile(files(idx).folder, files(idx).name), 'verbose');
        failures = failures + (total - passed);
        if total == 0
            failures = failures + 1;
        end
        if passed ~= total || total == 0
            failed_files{end + 1} = sprintf('%s: %d/%d passed', files(idx).name, passed, total);
        end
    end
    for idx = 1:numel(failed_files)
        fprintf(2, 'FAILED %s\n', failed_files{idx});
    end
    fprintf('MATLAB/Octave: %d files, %d failures\n', numel(files), failures);
end
