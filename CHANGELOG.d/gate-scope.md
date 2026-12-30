
- Gate: a review (`SKYBUILD_REVIEW_BASE` set to the base commit) runs only the gate steps of the languages that the change touches (`tools/gate_scope.py`); a failing step of that shorter gate makes the whole gate run. The merge gate is unchanged.
