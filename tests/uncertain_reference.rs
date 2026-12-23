//! Replays `tests/data/uncertain_reference.tsv` (mpmath, 50 digits) through `propagate`.
use ricemath_helmholtz::uncertain::propagate;

#[test]
fn propagate_matches_mpmath() {
    let text = include_str!("data/uncertain_reference.tsv");
    let mut rows = 0;
    // The rows `anc` are replayed by tests/uncertain.rs, the rows `wat` by tests/uncertain_water.rs.
    for line in text
        .lines()
        .filter(|l| !l.starts_with("anc\t") && !l.starts_with("wat\t"))
    {
        let v: Vec<f64> = line
            .split('\t')
            .skip(1)
            .map(|s| s.parse().expect("number"))
            .collect();
        assert_eq!(v.len(), 10, "{line}");
        let g = [v[0], v[1], v[2]];
        let u = [v[3], v[4], v[5]];
        let r = [[1.0, v[6], v[7]], [v[6], 1.0, v[8]], [v[7], v[8], 1.0]];
        let s = propagate(&g, &u, Some(&r)).expect("valid table");
        let want = v[9];
        assert!(
            (s - want).abs() <= 1e-9 * want.abs() + 1e-300,
            "{line}: {s} vs {want}"
        );
        rows += 1;
    }
    assert!(rows > 20);
}
