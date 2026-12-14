function test_docs()
    % TEST_DOCS docs/matlab.md keeps its example, its output and its function list true.
    %   TEST_DOCS() contains Octave test blocks run by RUN_TESTS.
    % Copyright (c) 2026 Kevin J. Rice
end

%!function lines = doc_lines(root)
%!   lines = strsplit(fileread(fullfile(root, 'docs', 'matlab.md')), "\n", ...
%!                    'CollapseDelimiters', false);
%!endfunction
%!function block = fenced(lines, start, lang)
%!   % Return the lines of the first fenced block of language LANG at or after line START.
%!   first = start + find(strcmp(lines(start:end), ['```', lang]), 1);
%!   last = first - 1 + find(strcmp(lines(first:end), '```'), 1) - 1;
%!   block = lines(first:last);
%!endfunction
%!function compare_output(actual, expected)
%!   for idx = 1:max(numel(actual), numel(expected))
%!       if idx > numel(actual) || idx > numel(expected) || !strcmp(actual{idx}, expected{idx})
%!           error('test_docs:output', 'docs/matlab.md output line %d differs from the example', ...
%!                 idx);
%!       end
%!   end
%!endfunction
%!test
%! % Given the example script, when it runs, then each output line equals the document line.
%! root = fileparts(fileparts(fileparts(which('test_docs'))));
%! lines = doc_lines(root);
%! marker = find(strcmp(lines, '<!-- expected output of matlab/examples/example.m -->'));
%! assert(numel(marker), 1);
%! expected = fenced(lines, marker, 'text');
%! script = fileread(fullfile(root, 'matlab', 'examples', 'example.m'));
%! original_path = path();
%! original_dir = pwd();
%! output = evalc('eval(script)');
%! assert(path(), original_path);
%! assert(pwd(), original_dir);
%! actual = strsplit(strtrim(output), "\n", 'CollapseDelimiters', false);
%! compare_output(actual, expected);
%! % Given one changed output line, when compared, then the error names that line.
%! expected{2} = [expected{2}, ' changed'];
%! caught = false;
%! try
%!     compare_output(actual, expected);
%! catch err
%!     assert(err.identifier, 'test_docs:output');
%!     assert(~isempty(strfind(err.message, 'output line 2')));
%!     caught = true;
%! end
%! assert(caught);
%!test
%! % Given the Quick start section, when its matlab block is read, then it equals example.m.
%! root = fileparts(fileparts(fileparts(which('test_docs'))));
%! lines = doc_lines(root);
%! heading = find(strcmp(lines, '## Quick start'));
%! assert(numel(heading), 1);
%! block = fenced(lines, heading, 'matlab');
%! script = strsplit(strtrim(fileread(fullfile(root, 'matlab', 'examples', 'example.m'))), ...
%!                   "\n", 'CollapseDelimiters', false);
%! assert(block(:), script(:));
%!test
%! % Given the list of gateway functions, when the document is read, then it names each one.
%! root = fileparts(fileparts(fileparts(which('test_docs'))));
%! text = fileread(fullfile(root, 'docs', 'matlab.md'));
%! [status, listed] = system(['python3 -I ', fullfile(root, 'tools', 'matlab', 'gen_mex.py'), ...
%!                            ' --list']);
%! assert(status, 0);
%! names = strsplit(strtrim(listed));
%! for idx = 1:numel(names)
%!     assert(!isempty(strfind(text, ['`', names{idx}, '`'])), names{idx});
%! end
%!test
%! % Given the function sections, when an Example line shows a result,
%! % then the Quick start output holds it.
%! root = fileparts(fileparts(fileparts(which('test_docs'))));
%! lines = doc_lines(root);
%! marker = find(strcmp(lines, '<!-- expected output of matlab/examples/example.m -->'));
%! expected = fenced(lines, marker, 'text');
%! shown = 0;
%! for idx = 1:numel(lines)
%!     pat = '^- \*\*Example:\*\*.* prints `(.*)` \(a test runs it\)\.$';
%!     hit = regexp(lines{idx}, pat, 'tokens');
%!     if !isempty(hit)
%!         shown = shown + 1;
%!         assert(any(strcmp(expected, hit{1}{1})), hit{1}{1});
%!     end
%! end
%! assert(shown >= 4);
