//! Benchmark of the plain scalar calls (no harness, no dependency).
//!
//! Run: `cargo bench --bench plain_calls`. It prints the time per call of three functions.

use core::fmt::Write as _;
use core::hint::black_box;
use std::io::Write as _;
use std::time::Instant;

use ricemath_helmholtz::{AncillaryTerm, ancillary_pressure, water_conductivity, water_viscosity};

/// Best time in ns per call over five rounds.
fn time(mut f: impl FnMut() -> f64) -> f64 {
    let reps: u32 = 200_000;
    let mut best = f64::MAX;
    let mut sink = 0.0_f64;
    for _ in 0..5 {
        let start = Instant::now();
        for _ in 0..reps {
            sink += f();
        }
        best = best.min(start.elapsed().as_secs_f64() * 1e9 / f64::from(reps));
    }
    black_box(sink);
    best
}

fn main() {
    let terms = [
        AncillaryTerm {
            n: -7.0_f64,
            t: 1.0,
        },
        AncillaryTerm { n: 1.5, t: 1.5 },
    ];
    let viscosity = time(|| water_viscosity(black_box(450.0_f64), black_box(800.0)).unwrap_or(0.0));
    let conductivity =
        time(|| water_conductivity(black_box(450.0_f64), black_box(800.0)).unwrap_or(0.0));
    let pressure =
        time(|| ancillary_pressure(&terms, 250.0, 2.0e6, black_box(200.0_f64)).unwrap_or(0.0));
    let mut out = String::new();
    let _ = writeln!(out, "| function | ns per call |");
    let _ = writeln!(out, "|---|---|");
    let _ = writeln!(out, "| water_viscosity | {viscosity:.2} |");
    let _ = writeln!(out, "| water_conductivity | {conductivity:.2} |");
    let _ = writeln!(out, "| ancillary_pressure | {pressure:.2} |");
    let _ = std::io::stdout().write_all(out.as_bytes());
}
