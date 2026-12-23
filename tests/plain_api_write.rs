//! Writes `tests/data/plain_api.txt` again. Run it only on purpose:
//! `cargo test --test plain_api_write -- --ignored`

mod plain_api;

#[test]
#[ignore = "writes tests/data/plain_api.txt; run on purpose"]
fn write_plain_api_data() {
    std::fs::write(plain_api::DATA, plain_api::data_text()).expect("write data");
}
