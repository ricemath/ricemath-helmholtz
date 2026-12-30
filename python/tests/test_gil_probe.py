"""The compiled module says gil_used = false: importing the package must not turn the lock on."""

import os
import subprocess
import sys
import sysconfig
from pathlib import Path

HERE = Path(__file__).resolve().parent


def agree(before: bool, after: bool, free_threaded: bool) -> bool:
    """Return True when the pair is right: equal, and both off on a free-threaded Python."""
    if free_threaded:
        return not before and not after
    return before == after


def probe() -> tuple[bool, bool]:
    """Run the probe in a fresh process and return the two values."""
    env = {**os.environ, "PYTHONPATH": os.pathsep.join([str(HERE.parent), *sys.path[1:]])}
    done = subprocess.run(
        [sys.executable, str(HERE / "gil_probe.py")],
        capture_output=True,
        text=True,
        check=True,
        env=env,
    )
    first, second = done.stdout.split()
    return first == "True", second == "True"


def test_import_keeps_the_lock_state() -> None:
    """Given a fresh process, when the package is imported, then the lock state is as it was."""
    before, after = probe()
    assert agree(before, after, bool(sysconfig.get_config_var("Py_GIL_DISABLED")))


def test_compare_function_rejects_wrong_pairs() -> None:
    """Given a pair that changed, or a lock on a free-threaded Python, then agree says no."""
    assert agree(True, True, False)
    assert agree(False, False, True)
    assert not agree(False, True, False)
    assert not agree(True, False, False)
    assert not agree(True, True, True)
    assert not agree(False, True, True)
