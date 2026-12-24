//! The Ada user page: plain usage first, optional uncertainty later.

// Given the Ada page, when read, then plain usage comes first without the uncertainty words and
// a later section shows both calls, the note access and the statement that plain calls stay.
#[test]
fn ada_page_documents_optional_uncertainty() {
    let page = include_str!("../docs/ada.md");
    let plain = page.find("## Plain usage").expect("plain section");
    let split = page.find("## Optional uncertainty").expect("section");
    assert!(plain < split);
    let first = page[..split].to_lowercase();
    for word in [
        "uncertain",
        "std_dev",
        "standard deviation",
        "measured",
        "gradient",
    ] {
        assert!(!first.contains(word), "{word}");
    }
    let rest = &page[split..];
    assert!(rest.contains("A.Ancillary_Pressure (Terms, 250.0, 2.0e6, 200.0)"));
    assert!(rest.contains("A.Ancillary_Pressure (Terms, 250.0, 2.0e6, M)"));
    assert!(rest.contains("Meas.Image"));
    assert!(rest.contains("Plain calls do not change"));
}
