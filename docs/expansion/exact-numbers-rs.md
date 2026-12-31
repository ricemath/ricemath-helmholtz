# Exact numbers in Rust

The owner rule of 2026-12-24 keeps exact numbers exact until their single rounding
to the float type. An exact number contains no measurement: it is an integer,
a fraction of integers in a formula, a number defined by a standard, or a
mathematical constant such as pi or ln 10.

These are the arithmetic rules:

- a. Write a fraction as two integers and one division in the float type:
  `1.0 / 3.0`, never `0.3333333333333333`.
- b. Combine exact factors before rounding. `(2/3) * (9/4)` becomes the single
  fraction `3/2`.
- c. Use the fewest roundings. For `1/q`, divide by the integer (`x / 3.0`);
  otherwise multiply by one constant.
- d. Use a product or `powi` for an integer exponent, `sqrt` for `1/2`, and
  `cbrt` for `1/3`. For another fixed `p/q`, use `pow` with one constant.
- e. Take mathematical constants from `core::f64::consts` or
  `core::f32::consts`, or use one constant with 17 significant digits and its
  exact formula in a comment. Write every digit of a number defined by a standard.
- f. Write a power of ten as `1eN` with nonnegative `N`. Divide instead of using
  a negative power of ten: `x / 1e7`.
- g. A measured, fitted, or chosen number is not exact. Write it as its source
  prints it, with a `cited` mark pointing to its documentation citation.

## Check and marks

Run `python3 -I tools/check_exact_numbers.py --self-test` for the in-memory
regressions and `python3 -I tools/check_exact_numbers.py` for the scope check.
The gate part `tools/gate.d/15-exact-numbers.sh` runs both commands.

The checker reads paths relative to the repository root from
`tools/exact_scope.txt`; blank lines are ignored and a missing file is an error.
It checks code before a line containing only `#[cfg(test)]` (with optional
surrounding whitespace). Comments, nested block comments, strings, raw strings,
and character literals are ignored. Lifetimes remain distinct from characters.
Integer tokens, base-prefixed integers, tuple fields, ranges, and integer method
calls are not decimal literals. Underscores and float suffixes do not change a
literal's value. A decimal passes when its exact reduced denominator is a power
of two, including denominator one; this test uses rational arithmetic, not a
conversion to binary floating point.

A line comment may exempt a literal as follows. The mark must start the comment,
after optional whitespace, and the text after the colon must not be empty:

- `// cited: <source>` permits measured, fitted, or chosen numbers on that line.
- `// cited-begin: <source>` through `// cited-end` permits those numbers in a region.
- `// exact-ok: <reason>` permits only an algorithm tolerance or limit on that line,
  never a formula number.
- `// exact-ok-begin: <reason>` through `// exact-ok-end` permits only a table of
  mathematical constants under rule e; the reason gives the formula or generator.

The checker validates mark syntax and region membership; authors and reviewers
must verify the source and whether a mark is appropriate for the number.
It does not prove algebraic simplification, rounding counts, exponent choices,
constant precision, or the purpose of an exception. Those remain review rules.
The denominator test also accepts binary-exact negative decimal exponents;
rule f still calls for division by a nonnegative power of ten.

Each unmarked inexact decimal produces
`<file>:<line>: literal <literal> is not exact; use a fraction or mark` and exit
code 1. Empty mark text also fails. A successful check prints
`check_exact_numbers: ok`.

## Initial scope and deferred sources

The initial scope contains **20 hand-written Rust files** from tracked `src/`
paths. Generated directories and files identified as tool-written by their first
comment are excluded. A task adding a source file with new functions adds its
path to the scope. Existing Rust source and its results are unchanged by this task.

The other seven hand-written source files remain outside the scope. Their
refused literal counts, measured with this checker, are:

| Source file | Refused literals |
| --- | ---: |
| `src/critical.rs` | 1 |
| `src/dual.rs` | 1 |
| `src/mixture.rs` | 1 |
| `src/uncertain.rs` | 3 |
| `src/water_conductivity.rs` | 56 |
| `src/water_melting.rs` | 46 |
| `src/water_viscosity.rs` | 55 |
| Total | 163 |

A later task can review these numbers and their sources before extending the
scope. This task changes no existing number and makes no citation claim for them.
