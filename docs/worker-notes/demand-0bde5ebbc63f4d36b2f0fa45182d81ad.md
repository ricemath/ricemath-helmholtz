I will inspect the assigned CPAN workflow, Perl tests, and install documentation.
I will add the workflow and its repository-only regression check within the assigned file set.
I will update install guidance and preserve the existing Perl documentation checks.
I will run focused Perl checks and the project gate, then record any environment limits.
The launcher merge already supplied the Perl install docs and README entry, so I moved the prebuilt library instructions before CPAN installation.
The initial workflow and regression assertions are in place; I am tightening archive extraction and then running focused tests.
The Perl test file existed in the merged head and already checked key workflow lines; I expanded it for build and publish gating.
I found the core workflow and documentation changes already present in the merged head, so I am retaining them and validating the repository regression test.
The C library built successfully and the documentation test passed with it available.
The initial Test2 assertions exposed extended-regex whitespace handling; I am fixing assertion patterns before the next focused run.
Focused workflow and docs tests pass after fixing the regression assertions and tidying perl/t/00-dist.t.
Perltidy briefly left its temporary comparison file in perl/t; I removed that generated file and reran the tests successfully.
I am running tools/gate.sh now to check repository-wide constraints and will address any failure within the assigned paths.
