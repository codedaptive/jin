// codechi:test rit
pub fn governor_doc_test_id() -> String {
    format!("rs:a/doc/lib::src{}governor.rs - governor::Governor (line 13)", std::path::MAIN_SEPARATOR)
}

#[path = "doc_test_id_tests.rs"]
mod tests;
