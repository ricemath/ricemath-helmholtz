//! Quality flashes: independent references and thermodynamic identities.
mod common;
use ricemath_helmholtz::flash::{flash_ph, flash_pq, flash_tq};
use ricemath_helmholtz::{Error, Float, state::state};

fn replay<T: Float>(text: &str) {
    let (mut values, mut errors, mut xs) = (0, 0, 0);
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let c: Vec<_> = line.split('\t').collect();
        let n = |i: usize| c[i].parse::<f64>().unwrap();
        let data = common::fluid_data::<T>(n(1));
        let f = data.fluid();
        let a: Vec<_> = (2..=6).map(|i| T::from_f64(n(i))).collect();
        let r = if c[0] == "flash_tq" {
            flash_tq(&f, a[0], a[1], a[3], a[4])
        } else {
            flash_pq(&f, a[0], a[1], a[2], a[3], a[4])
        };
        if c[8] != "-" {
            assert!(
                matches!(r, Err(Error::InvalidInput { name, .. })
                if c[8] == format!("InvalidInput:{name}")),
                "{line}: {r:?}"
            );
            errors += 1;
            continue;
        }
        let r = r.unwrap_or_else(|e| panic!("{line}: {e}"));
        let y = [r.t, r.p, r.rho_l, r.rho_v, r.rho, r.u, r.h, r.s][common::index(n(7))].to_f64();
        let bound = n(11) * T::EPSILON.to_f64() * n(10);
        assert!((y - n(9)).abs() <= bound, "{line}: {y} bound {bound}");
        if c[12] != "-" {
            assert!((y - n(12)).abs() <= bound + (n(12) - n(9)).abs());
            xs += 1;
        }
        values += 1;
    }
    assert_eq!((values, errors, xs), (960, 28, 960));
}

/// Given generated O/S/X rows, when either flash runs, then values and named errors agree.
#[test]
fn reference_rows() {
    replay::<f64>(include_str!("data/flash_quality.tsv"));
    replay::<f32>(include_str!("data/flash_quality_f32.tsv"));
    let counts = common::replay::<f64, _>("saturation_t", |a| {
        let data = common::fluid_data::<f64>(a[0]);
        let r = ricemath_helmholtz::saturation::saturation_t(&data.fluid(), a[1], a[2], a[3])?;
        Ok([r.p, r.rho_l, r.rho_v][common::index(a[4])])
    })
    .counts();
    assert!(counts.0 > 0 && counts.1 > 0);
}

fn round_trips<T: Float>() {
    let eps = T::EPSILON.to_f64();
    for code in [1.0, 2.0] {
        let data = common::fluid_data::<T>(code);
        let f = data.fluid();
        let row = common::rows::<T>()
            .into_iter()
            .find(|r| {
                r.function == "saturation_t"
                    && r.args[0].to_bits() == code.to_bits()
                    && r.args[1] > 0.65 * f.t_crit.to_f64()
                    && r.error.is_none()
            })
            .unwrap();
        for (i, x) in [0.0, 0.25, 0.5, 0.9, 1.0].into_iter().enumerate() {
            let q = T::from_f64(x);
            let r = flash_tq(
                &f,
                T::from_f64(row.args[1]),
                q,
                T::from_f64(row.args[2]),
                T::from_f64(row.args[3]),
            )
            .unwrap();
            let close = |a: T, b: T| {
                assert!((a - b).abs().to_f64() <= 16384.0 * eps * (1.0 + b.abs().to_f64()));
            };
            let pq = flash_pq(&f, r.p, q, r.t, r.rho_l, r.rho_v).unwrap();
            close(pq.t, r.t);
            close(pq.rho, r.rho);
            let ph = flash_ph(
                &f,
                r.p,
                r.h,
                T::from_f64(0.6) * f.t_crit,
                T::from_f64(1.4) * f.t_crit,
            )
            .unwrap();
            close(ph.t, r.t);
            close(ph.quality.unwrap(), q);
            if i == 0 || i == 4 {
                let rho = if i == 0 { r.rho_l } else { r.rho_v };
                let st = state(&f, r.t, rho).unwrap();
                for (a, b) in [(r.rho, rho), (r.u, st.u), (r.h, st.h), (r.s, st.s)] {
                    close(a, b);
                }
            }
        }
    }
}

/// Given phase endpoints and interior qualities, when flashed, then state/PH/PQ round trips hold.
#[test]
fn thermodynamic_round_trips() {
    round_trips::<f64>();
    round_trips::<f32>();
}

/// Given multiple invalid arguments, when flashed, then fluid, primary input and quality win in order.
#[test]
fn validation_order() {
    let data = common::fluid_data::<f64>(1.0);
    let mut f = data.fluid();
    let name = |r| match r {
        Err(Error::InvalidInput { name, .. }) => name,
        other => panic!("expected InvalidInput: {other:?}"),
    };
    for q in [f64::NEG_INFINITY, -0.1, 1.5, f64::NAN, f64::INFINITY] {
        assert_eq!(name(flash_tq(&f, 0.0, q, 0.0, 0.0)), "t");
        assert_eq!(name(flash_pq(&f, 0.0, q, 0.0, 0.0, 0.0)), "p");
        assert_eq!(name(flash_tq(&f, f.t_crit, q, 0.0, 0.0)), "quality");
        assert_eq!(name(flash_pq(&f, f.p_crit, q, 0.0, 0.0, 0.0)), "quality");
    }
    f.t_red = 0.0;
    assert_eq!(name(flash_tq(&f, 0.0, f64::NAN, 0.0, 0.0)), "t_red");
    assert_eq!(name(flash_pq(&f, 0.0, f64::NAN, 0.0, 0.0, 0.0)), "t_red");
}
