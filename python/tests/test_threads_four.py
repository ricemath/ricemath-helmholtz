"""Four threads run the replay rows with the serial bits; the import keeps the GIL off."""

import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

from test_replay import read_rows
from test_threads import outcome

THREADS = 4


def test_four_threads_equal_serial_bits() -> None:
    """Given 4 threads running every replay row, then each outcome equals the serial one."""
    rows = read_rows()
    serial = [outcome(row) for row in rows]
    assert any(item[0] == "ok" for item in serial)
    with ThreadPoolExecutor(max_workers=THREADS) as pool:
        results = list(pool.map(outcome, rows))
    for row, result, expected in zip(rows, results, serial, strict=True):
        assert result == expected, row.label


def test_import_keeps_the_gil_off() -> None:
    """Given a fresh process whose GIL is off, when the package is imported, then it stays off."""
    done = subprocess.run(
        [
            sys.executable,
            "-c",
            (
                "import sys; c = getattr(sys, '_is_gil_enabled', None); b = c() if c else True;"
                " import pyrmathhelmholtz; assert b or not c(), 'the import turned the GIL on'"
            ),
        ],
        capture_output=True,
        text=True,
        check=False,
    )
    assert done.returncode == 0, done.stderr
