//! Benchmark of the batch functions (no harness, no dependency).
//!
//! Run: `cargo bench --features simd --bench batch`. It prints one table row per case.

use core::hint::black_box;
use std::io::Write;
use std::time::Instant;

use ricemath_helmholtz::ancillary::surface_tension;
use ricemath_helmholtz::batch::{
    ancillary_liquid_density_batch, batch_kernel, surface_tension_batch,
};
use ricemath_helmholtz::{AncillaryTerm, Error, ancillary_liquid_density};

type Lane = Result<f64, Error>;

const SIZES: [usize; 3] = [64, 1_000, 100_000];

fn force_scalar(force: bool) {
    #[cfg(feature = "simd")]
    ricemath_helmholtz::batch::force_scalar_kernel(force);
    #[cfg(not(feature = "simd"))]
    let _ = force;
}

/// Best time in ns per element over several rounds.
fn time(n: usize, mut f: impl FnMut()) -> f64 {
    let reps = (2_000_000 / n).max(1);
    let mut best = f64::MAX;
    for _ in 0..5 {
        let start = Instant::now();
        for _ in 0..reps {
            f();
        }
        let count = f64::from(u32::try_from(reps * n).unwrap_or(u32::MAX));
        let ns = start.elapsed().as_secs_f64() * 1e9 / count;
        best = best.min(ns);
    }
    best
}

fn measure(
    name: &str,
    t: &[f64],
    scalar: &dyn Fn(f64) -> Lane,
    batch: &dyn Fn(&[f64], &mut [Lane]),
) {
    let n = t.len();
    let mut out: Vec<Lane> = vec![Ok(0.0); n];
    let a = time(n, || {
        for (o, &x) in out.iter_mut().zip(black_box(t)) {
            *o = scalar(x);
        }
        black_box(&out);
    });
    force_scalar(true);
    let b = time(n, || {
        batch(black_box(t), &mut out);
        black_box(&out);
    });
    force_scalar(false);
    let c = time(n, || {
        batch(black_box(t), &mut out);
        black_box(&out);
    });
    say(&format!(
        "| {name} | {n} | {a:.2} | {b:.2} | {c:.2} | {:.2} |",
        a / c
    ));
}

/// Print one line; stop the program when stdout is closed.
fn say(line: &str) {
    if writeln!(std::io::stdout(), "{line}").is_err() {
        std::process::exit(1);
    }
}

fn main() {
    let terms = [
        AncillaryTerm { n: 1.9, t: 0.35 },
        AncillaryTerm { n: 0.6, t: 0.9 },
        AncillaryTerm { n: -0.3, t: 2.5 },
    ];
    let (t_crit, rho_crit) = (400.0_f64, 300.0_f64);
    say(&format!("kernel: {}", batch_kernel()));
    say("| function | elements | loop ns | batch scalar ns | batch simd ns | gain |");
    say("|---|---|---|---|---|---|");
    for n in SIZES {
        let span = f64::from(u32::try_from(n).unwrap_or(1));
        let t: Vec<f64> = (0..n)
            .map(|i| 200.0 + 190.0 * f64::from(u32::try_from(i).unwrap_or(0)) / span)
            .collect();
        measure(
            "ancillary_liquid_density",
            &t,
            &|x| ancillary_liquid_density(&terms, t_crit, rho_crit, x),
            &|t, o| {
                ancillary_liquid_density_batch(&terms, t_crit, rho_crit, t, o).ok();
            },
        );
        measure(
            "surface_tension",
            &t,
            &|x| surface_tension(&terms, t_crit, x),
            &|t, o| {
                surface_tension_batch(&terms, t_crit, t, o).ok();
            },
        );
    }
}
