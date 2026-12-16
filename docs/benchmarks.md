# Benchmarks of the batch functions

This page shows the cost of the batch functions with the cargo feature `simd`.
Results have the same bits with and without the feature.

## Command

```sh
cargo bench --features simd --bench batch
```

The program has no dependency. It prints the table below.
Each number is the best of five rounds, in ns per element.

## Setup

- Processor family: Intel Xeon E5 v4 (Broadwell), with AVX2. The kernel was `avx2`.
- Compiler: rustc 1.100.1, `bench` profile.

## Table

| function | elements | loop ns | batch scalar ns | batch simd ns | gain |
|---|---|---|---|---|---|
| ancillary_liquid_density | 64 | 232.39 | 222.79 | 258.75 | 0.90 |
| surface_tension | 64 | 253.58 | 225.16 | 260.57 | 0.97 |
| ancillary_liquid_density | 1000 | 256.51 | 235.40 | 263.96 | 0.97 |
| surface_tension | 1000 | 253.14 | 223.64 | 264.92 | 0.96 |
| ancillary_liquid_density | 100000 | 256.29 | 231.08 | 264.50 | 0.97 |
| surface_tension | 100000 | 254.09 | 224.80 | 267.55 | 0.95 |

"loop ns" is a loop over the scalar function. "batch scalar ns" is the batch with the scalar kernel.
"batch simd ns" is the batch with the SIMD kernel. "gain" is loop ns divided by batch simd ns.

## Result

The SIMD kernel gave no gain on this processor. The gain is less than 1 for each case.
Measure on your own processor before you use the feature.
