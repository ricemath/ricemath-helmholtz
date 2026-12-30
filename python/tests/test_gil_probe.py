"""The compiled module says gil_used = false: importing the package must not turn the lock on."""

import os
import subprocess
import sys
import sysconfig
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def agree(*, before: bool, after: bool, free_threaded: bool) -> bool:
    """Return True when the pair is right: equal, and both off on a free-threaded Python."""
    if free_threaded:
        return not before and not after
    return before == after


def probe() -> tuple[bool, bool]:
    """Run the probe in a fresh process and return the two values."""
    env = {**os.environ, "PYTHONPATH": os.pathsep.join([str(ROOT / "python"), *sys.path[1:]])}
    done = subprocess.run(
        [sys.executable, "python/tests/gil_probe.py"],
        cwd=ROOT,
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
    assert agree(
        before=before, after=after, free_threaded=bool(sysconfig.get_config_var("Py_GIL_DISABLED"))
    )


def test_compare_function_rejects_wrong_pairs() -> None:
    """Given a pair that changed, or a lock on a free-threaded Python, then agree says no."""
    assert agree(before=True, after=True, free_threaded=False)
    assert agree(before=False, after=False, free_threaded=True)
    assert not agree(before=False, after=True, free_threaded=False)
    assert not agree(before=True, after=False, free_threaded=False)
    assert not agree(before=True, after=True, free_threaded=True)
    assert not agree(before=False, after=True, free_threaded=True)
