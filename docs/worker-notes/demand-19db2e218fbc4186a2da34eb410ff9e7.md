I inspected the repository plan and the Python gate; pyright is already a required Python gate step.
The reported mismatch is caused by `check` accepting `object` while the exception constructor requires the C detail protocol.
I will make the dynamic ctypes boundary explicit with a cast, and replace dynamic field lookup with direct typed reads so vulture sees the protocol members are used.
