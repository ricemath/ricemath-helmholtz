"""Turn the Rust fixture result stream into the case file of cobol/tests/replay.cob.

Run: python3 -I tools/cobol/make_cases.py results.tsv cases.txt
Each line: function number (2), status (5), argument count (3), result count (2), then
every double as 8 bytes in memory order, 3 decimal digits per byte.
"""

import struct
import sys
from pathlib import Path

# stream function number -> number of scalar arguments that lead the row
SCALARS = {5: 3, 6: 3, 7: 3, 16: 2, 17: 2, 18: 3, 19: 3, 20: 3, 24: 4}


def word(bits: str) -> str:
    """Decimal bytes of one stream double, in memory order."""
    return "".join(f"{byte:03d}" for byte in struct.pack("<Q", int(bits, 16)))


def main() -> None:
    """Write the case file."""
    lines = []
    with Path(sys.argv[1]).open(encoding="utf-8") as stream:
        for row in stream:
            cols = row.rstrip("\n").split("\t")
            if cols[0] != "R" or cols[1] != "53" or int(cols[2]) not in SCALARS:
                continue
            args = cols[4].split(",")
            out = [] if cols[5] == "-" else cols[5].split(",")
            values = "".join(word(v) for v in args + out)
            head = f"{int(cols[2]):02d}{int(cols[6]):05d}{len(args):03d}{len(out):02d}"
            lines.append(head + values)
    with Path(sys.argv[2]).open("w", encoding="utf-8") as handle:
        handle.write("\n".join(lines) + "\n")


main()
