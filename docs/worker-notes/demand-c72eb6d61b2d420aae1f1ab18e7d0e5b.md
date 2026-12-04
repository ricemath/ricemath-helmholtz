Plan: write excel/examples/example.ts, docs/excel.md, excel/tests/docs.test.ts, one README bullet.
The function table of the document is generated once from excel/generated/functions.json and src/ names (scratch script in target/).
The test compares the example output with the text block after the marker, and the ts block with the source.
Then run tools/gate.sh and commit.
