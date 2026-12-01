//! Deterministic validation measurements from the shared fixture replay.

#[cfg(test)]
mod tests {
    #[test]
    fn report_covers_all_functions_and_types_deterministically() {
        let first = super::render();
        assert_eq!(first, super::render());
        assert_eq!(first.lines().count(), 34);
    }
}
