# Bibliography register

Every public function shows its sources and its method. The statement must be true, so a gap stays
visible until it is closed.

## Files

- `works.toml`: one table for each work, `[brent1973]` (first author and year). Keys: `kind` (paper, book,
  standard, report, dataset, web, code), `authors` (list), `title`, `year`, and when they exist `container`,
  `volume`, `issue`, `pages`, `publisher`, `edition`, `doi`, `url`; `checked` = where the publication data
  were checked and the date, or "no". `checked` proves the data, not that the work was read.
- `functions.toml`: a top-level `modules` list (the modules of `src/` that the register covers) and one
  table for each public function, `["name"]` or `["Type::method"]`; `["Type::*"]` covers the plain accessors
  of a type. Keys: `kind`; `method` = `docs/methods/<module>.md#<heading>`; `refs` = list of
  `{work, locator, read, via, role}`; `note`; `of` (same-as only).
  - `read`: `direct`, `via` (then `via` = the key of the work that was read) or `none`.
  - `role`: `formula`, `algorithm`, `constants`, `range` or `see-also`.
  - `kind`: `published` (a correlation or standard), `textbook`, `derived` (this repository derives it),
    `definition` (a definition or simple helper), `algorithm`, `constants`, `same-as` (a bulk, `_u`, `_into`
    or typed form; `of` = the plain function; no refs).
- `docs/methods/<module>.md`: a section for each function that is not same-as: what it calculates, the
  equation with symbols and units, the steps that the code does, the valid range and errors, and the
  derivation or the source.
- `docs/missing-citations.txt`: `name<TAB>reason`, one line for each function that is not complete.
  `first-gaps.txt`: the names at the start; it only gets shorter.
- Written by `tools/bibliography.py --write`: `works.bib`, `docs/pages/bibliography.md`, the `# References`
  part of the rustdoc of each covered function and the bibliography block of `README.md`.

## When a function is complete

It is `definition` or `derived`, with the definition or a full derivation from stated starting equations in
its section; or another kind with one ref that has a locator and `read` direct or via; or `same-as` a complete
function. Fitted coefficients cannot be derived. A work that nobody read has `read: none` and
`locator: "missing"`; its function stays in the gap list unless a full derivation makes it `derived` (then the
work is `see-also`).

## The check

`python3 -I tools/bibliography.py --check` fails, with the name and what to write, when: a public function
has no entry and is not in the gap list; a complete function is in the gap list; a gap name is not in
`first-gaps.txt`; a name does not exist in `src/`; a ref names no work; `via` or a heading is missing; a direct
or via ref has no locator; a spec citation with `work:` names no work or says more than the register about
the read state; a written file differs from what `--write` gives. The tests are in `tests/bibliography/`.
`tools/gate.sh` runs the check.
