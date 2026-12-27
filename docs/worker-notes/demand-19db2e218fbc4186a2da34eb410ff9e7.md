I inspected the repository plan and the Python gate; pyright is already a required Python gate step.
The reported mismatch is caused by `check` accepting `object` while the exception constructor requires the C detail protocol.
I will make the dynamic ctypes boundary explicit with a cast, and replace dynamic field lookup with direct typed reads so vulture sees the protocol members are used.
Pyright reports 114/114 exported symbols typed (100%); ruff check and format pass, and full-package vulture no longer reports `_errors.py` findings.
The focused replay pytest could not collect because this checkout has no built or bundled C library; next I am recording that limitation and checking the final diff.
Final: the `_errors.py` type mismatch and reported protocol-member warnings are fixed; focused static checks pass, and the only unavailable check is runtime pytest without the native library.
