I will inspect the exception type, its tests, and the post-check context.
I will make the smallest safe change for the reported unused-variable findings.
I will run focused Python checks and the relevant gate checks without running the full gate.
Pyright passed at 100%; vulture no longer reports the class annotations, but the focused test lacked the C shared library. Building the capi target next, then rerunning the relevant Python error tests.
