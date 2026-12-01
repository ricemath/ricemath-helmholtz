I'm implementing virial temperature derivatives and dilute-gas Joule-Thomson functions within the packet's file set.
I will add focused Rust replay and property tests, generate fixtures through the specified oracle, then run focused tests and gate.
Added tests, module methods, and spec. Reworked oracle output to project TSV schema; next run generator, then focused tests and gate.
Oracle interpreter path is absent and system Python lacks mpmath. Library clippy passes; spec check rejects required ../data fixture path. Check gate and script lint next.
Ruff, Python syntax, formatting, and library clippy pass. Focused Rust test cannot compile without generated includes; gate stops at spec path. Stop with fixture and checker blockers recorded.
