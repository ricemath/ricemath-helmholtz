Implement the authorized C release workflow and archive documentation.
Read repository rules and current workflow conventions before edits.
Add Rust regression tests first, including unsafe publication and missing pin cases.
Run focused checks and the declared gate without network access.
Read gate and workflow conventions; gate requires macos-15-intel/macOS-15 instead of retired macos-14. Existing C cargo tests cover the new check without gate changes.
