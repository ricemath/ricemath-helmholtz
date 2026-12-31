I will inspect the named install pages and existing package-page checks.
I will update any stale registry wording with install-first instructions using names and versions from project metadata.
I will run focused check scripts and tests only, because the packet forbids the full gate in this session.
Updated Java, C#, Python and WebAssembly install guidance and the C# package author metadata; next I will make the gate reject stale registry wording and adapt the install-line test.
The first Rust focused test exposed one stale renamed helper in the docs scan; fixed it. Next: rerun Rust test and inspect remaining stale wording, then record final checks.
Final verification: page checker self-test and full page check passed; focused Rust install-lines test passed (3/3); git diff --check passed. The full gate was intentionally not run per packet. Final review complete.
