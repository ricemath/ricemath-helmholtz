//! Writes `tests/data/plain_api.txt` again. Run it only on purpose:
//! `cargo test --test plain_api_write -- --ignored`

mod plain_api;

/// Header of the data file.
const HEADER: &str = concat!(
    "# Pinned plain API of ricemath-helmholtz: signatures, C functions, result bits.\n",
    "# Written by: cargo test --test plain_api_write -- --ignored\n",
    "# Read by tests/plain_api_unchanged.rs, which never writes it.\n",
    "# sig <file>::<name>#<n> <signature> | capi <name> <declaration> | res <function> <type> <point> <bits>\n",
);

/// The text of the data file.
fn data_text() -> String {
    let mut s = String::from(HEADER);
    for l in plain_api::signatures()
        .into_iter()
        .chain(plain_api::capi())
        .chain(plain_api::results())
    {
        s.push_str(&l);
        s.push('\n');
    }
    s
}

#[test]
#[ignore = "writes tests/data/plain_api.txt; run on purpose"]
fn write_plain_api_data() {
    std::fs::write(plain_api::DATA, data_text()).expect("write data");
}
