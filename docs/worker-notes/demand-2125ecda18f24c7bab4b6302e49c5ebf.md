Plan: set ada/alire.toml authors and maintainers fields exactly; leave maintainers-logins as is.
Add a Rust test under tests/ that reads ada/alire.toml at run time via CARGO_MANIFEST_DIR, skipping with a message when the folder is absent.
Run only that test. Commit, then stop.
Done: alire fields added, test passes (2/2). Committing.
