start: read AGENTS.md, php/, java layout; plan gen_php.py + php pkg + tests + README
plan: generic FFI marshaller in php/src (reflection on structs), gen_php.py emits declarations.h, Functions.php wrappers + result classes + README table; replay via META table
- 2026-12-28T01:56:25Z launcher: no commit for 60 s; 122 s elapsed. Files changed so far: docs/worker-notes/demand-fca9487aea0246c283d2deb2534feba7.md.
done: tools/gen_php.py generates declarations/Results/Meta/Helmholtz; next: runtime Call/Library/exception, tests, gate.sh, README
runtime works (alpha0, uncertain, propagate OK); next: ruff, tests, gate.sh, README
page, gate.sh written; running php/gate.sh, lints
- 2026-12-28T02:04:24Z launcher: no commit for 62 s; 600 s elapsed. Files changed so far: docs/worker-notes/demand-fca9487aea0246c283d2deb2534feba7.md, php/README.md, php/composer.json, php/gate.sh, php/lib/.gitkeep, php/not-in-this-package.tsv, php/src/Call.php, php/src/ErrorKind.php, php/src/Helmholtz.php, php/src/HelmholtzException.php, php/src/Library.php, php/src/Measured.php.
final: gate.sh green, check_pages ok, lint ok, ruff ok
