I will document the public API from its checks and specs.
I will add shared language pages and a standard-library page check.
I will preserve release facts and run the focused checks and repository gate.
The public modules contain later API additions; I will cover them as well as root exports and public methods.
The checker self-test passes; its repository check failed as expected before the canonical page existed. Release notes now use the supplied registry dates.
The new pages have the shared links and footer. I am writing individual function sections with units, domains and failure behavior from the Rust checks.
All public function sections are present, page self-tests pass, and the checker passes the repository Ruff rules. The full gate is running.
Coverage is 58 public functions and methods. Edge checks now reject empty prose and duplicate headings; the full gate has passed prerequisites and lint checks and is running Rust tests.
- 2026-12-13T23:16:50Z launcher: no commit for 60 s; 552 s elapsed. Files changed so far: CHANGELOG.md, docs/pages/functions.md, docs/pages/under-construction.md, docs/worker-notes/demand-552b9cdcb8304e8fbe2bfcf22335d504.md, tools/check_pages.py, tools/gate.sh.
Focused validation also confirms all nine language anchors and the supplied release dates. The full gate is still compiling and testing the workspace.
The full gate continues; completed checks are passing. No core implementation or reference data has changed.
The full gate continues; completed checks are passing. No core implementation or reference data has changed.
The full gate continues; completed checks are passing. No core implementation or reference data has changed.
The full gate continues; completed checks are passing. No core implementation or reference data has changed.
The gate passed Rust, C and WebAssembly checks, then Go staticcheck could not write its read-only home cache. I will rerun with XDG_CACHE_HOME in /tmp; no repository setting changes are needed.
The gate rerun continues with its tool cache in /tmp; completed checks are passing.
The gate rerun continues with its tool cache in /tmp; completed checks are passing.
The gate rerun continues with its tool cache in /tmp; completed checks are passing.
The gate rerun continues with its tool cache in /tmp; completed checks are passing.
The gate rerun continues with its tool cache in /tmp; completed checks are passing.
The gate rerun continues with its tool cache in /tmp; completed checks are passing.
The gate rerun continues with its tool cache in /tmp; completed checks are passing.
The gate rerun continues with its tool cache in /tmp; completed checks are passing.
The gate rerun continues with its tool cache in /tmp; completed checks are passing.
The gate rerun continues with its tool cache in /tmp; completed checks are passing.
The gate rerun continues with its tool cache in /tmp; completed checks are passing.
The gate rerun continues with its tool cache in /tmp; completed checks are passing.
The gate rerun continues with its tool cache in /tmp; completed checks are passing.
The gate rerun continues with its tool cache in /tmp; completed checks are passing.
The gate rerun continues with its tool cache in /tmp; completed checks are passing.
The gate rerun continues with its tool cache in /tmp; completed checks are passing.
The gate rerun continues with its tool cache in /tmp; completed checks are passing.
The gate rerun continues with its tool cache in /tmp; completed checks are passing.
All checks reached the final XLL harness. Wine could not write its runtime directory; the next run sets XDG_RUNTIME_DIR in /tmp as well as the cache directory.
The gate runs with writable cache and runtime directories; all code and documentation are complete, with final verification in progress.
The gate runs with writable cache and runtime directories; all code and documentation are complete, with final verification in progress.
The gate runs with writable cache and runtime directories; all code and documentation are complete, with final verification in progress.
About five minutes remain. Wine ignores the temporary runtime overrides and still requires the read-only /run/user/1000/wine directory. The implementation and focused checks are complete; this environment blocks the final XLL harness.
The gate runs with writable cache and runtime directories; all code and documentation are complete, with final verification in progress.
Final: all requested files and checks are written. Page self-tests, API coverage, release-date checks and lint pass. Every full-gate stage before the final Wine harness passed; Wine is blocked by the read-only runtime directory. Stopped the redundant rerun after confirming that runtime overrides cannot resolve it.
