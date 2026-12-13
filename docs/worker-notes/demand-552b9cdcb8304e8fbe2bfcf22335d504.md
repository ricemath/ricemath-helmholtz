I will document the public API from its checks and specs.
I will add shared language pages and a standard-library page check.
I will preserve release facts and run the focused checks and repository gate.
The public modules contain later API additions; I will cover them as well as root exports and public methods.
The checker self-test passes; its repository check failed as expected before the canonical page existed. Release notes now use the supplied registry dates.
The new pages have the shared links and footer. I am writing individual function sections with units, domains and failure behavior from the Rust checks.
All public function sections are present, page self-tests pass, and the checker passes the repository Ruff rules. The full gate is running.
Coverage is 58 public functions and methods. Edge checks now reject empty prose and duplicate headings; the full gate has passed prerequisites and lint checks and is running Rust tests.
