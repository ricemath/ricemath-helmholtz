"""Calls from eight threads give the bits and errors of the serial run."""

import struct
from concurrent.futures import ThreadPoolExecutor

import ricemath_helmholtz as helm
from test_part1 import decode
from test_part2 import flatten
from test_replay import FUNCTIONS, Row, arguments, read_rows

# The C library keeps no state, each call makes its own detail struct and
# output, and ctypes releases the interpreter lock during a foreign call, so
# calls from threads may overlap and must equal the serial results.
THREADS = 8
REPEATS = 4


def outcome(row: Row) -> tuple:
    """Call once; return the bits, or the error class, status and field name."""
    name, *_ = FUNCTIONS[row.number]
    function = getattr(helm, name + ("_f32" if row.precision == "24" else ""))
    try:
        result = function(*arguments(row.number, decode(row.args)))
        if name == "flash_trho":
            result = (
                (result.phase, result.state)
                if result.phase == 0
                else (result.phase, result.quality, result.flash)
            )
        return ("ok", tuple(struct.pack(">d", value).hex() for value in flatten(result)))
    except helm.HelmholtzError as error:
        return ("error", type(error), error.status, error.name)


def test_threads_equal_serial_bits() -> None:
    """Given 8 threads running every row 4 times, then each outcome equals the serial one."""
    rows = read_rows()
    serial = [outcome(row) for row in rows]
    assert any(item[0] == "error" for item in serial)
    assert any(item[0] == "ok" for item in serial)
    jobs = [index for _ in range(REPEATS) for index in range(len(rows))]
    with ThreadPoolExecutor(max_workers=THREADS) as pool:
        results = list(pool.map(lambda index: outcome(rows[index]), jobs))
    for index, result in zip(jobs, results, strict=True):
        assert result == serial[index], rows[index].label
