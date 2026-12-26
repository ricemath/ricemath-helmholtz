//! Repository test: the x56 expansion record names the mixture functions (it reads docs/, so it is not packed).

#[test]
fn x56_record_lists_functions_and_marks_synthetic_tests() {
    let record = include_str!("../docs/expansion/x56-mixtures-and-departure-funct.md");
    #[rustfmt::skip]
    let needed = ["mixture::departure(", "mixture::mixture_alpha_departure(", "synthetic", "Later work",
        "departure_matches_synthetic_mpmath", "alpha_with_departure_matches_synthetic_mpmath"];
    for text in needed {
        assert!(record.contains(text), "{text}");
    }
    assert!(!record.contains("| to build |"));
}
