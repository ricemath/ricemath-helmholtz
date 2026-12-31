I will verify the retained Excel ESLint gate finding against the declared base.
I will restore the required gate command without weakening other checks.
I will run focused lint and regression tests; the full gate is reserved for factory validation.
Confirmed that Excel ESLint runs in tools/lint.sh but its explicit gate command is absent; added a regression test before restoring that command.
