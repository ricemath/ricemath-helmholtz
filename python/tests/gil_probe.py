"""Print the state of the interpreter lock before and after the import of the package.

Run it in a fresh process: ``python gil_probe.py`` prints ``before after`` as two words.
"""

import sys


def state() -> bool:
    """Return True when the lock is on; a Python without the call always has it."""
    check = getattr(sys, "_is_gil_enabled", None)
    return True if check is None else bool(check())


def main() -> None:
    """Read the state, import the package, read the state again."""
    before = state()
    __import__("pyrmathhelmholtz")

    print(before, state())


if __name__ == "__main__":
    main()
