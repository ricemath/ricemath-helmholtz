Task: repair public function documentation lint failures.
Plan: inspect the checker and both affected functions; add the required usage, example and related API sections.
Keep runtime behavior, fixtures, dependencies and public signatures unchanged.
Validate with the existing failing check, affected Rust tests and the declared project gate.
Inspection: merged virial inversion docs already have all required sections; state_derived and StateDerived::to_array still need sections. CodeGraph reports the checkout path but has no indexed symbols; inspected the named files directly.
