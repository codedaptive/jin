//! A Rust test module in a file of its own (ruling 77).

/// Whether `file` is a Rust file that by its name holds a test module alone: `tests.rs` or `<name>_tests.rs`, mounted
/// from product code by `mod` or `#[path]`. Such a file holds only tests, so it is a test file: it declares its level
/// like any test file. A test module in a file of any other name (`#[cfg(test)] mod checks;`, or `#[path]` naming a
/// file as its author liked) is not known by its name: the Cargo runner knows it by what compiled it
/// (`cjin_runner_cargo::Cargo::is_test_module`, which answers for both).
pub fn is_test_module_file(file: &str) -> bool {
    let name = file.rsplit('/').next().unwrap_or(file);
    name == "tests.rs" || name.strip_suffix("_tests.rs").is_some_and(|stem| !stem.is_empty())
}
