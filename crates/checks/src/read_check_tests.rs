use std::collections::BTreeMap;

use toml::de::DeTable;

use crate::line_index::LineIndex;
use crate::read_check::read_check;
use crate::value_error::ValueError;
use crate::{Check, CheckFile, Cover, Kind};

/// Reads the first `[[check]]` table of `text`, as the file `path`.
pub(crate) fn read(path: &str, text: &str, in_repo: &dyn Fn(&str) -> bool) -> Result<Check, Vec<ValueError>> {
    let file = CheckFile { path: path.to_string(), text: text.to_string() };
    let doc = DeTable::parse(text).unwrap();
    let item = &doc.get_ref().get("check").unwrap().get_ref().as_array().unwrap()[0];
    read_check(item.get_ref().as_table().unwrap(), item.span().start, &file, &LineIndex::new(text), in_repo)
}

pub(crate) fn never(_: &str) -> bool {
    false
}

pub(crate) fn always(_: &str) -> bool {
    true
}

pub(crate) fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

/// The check `[[check]] id = "a" run = "cargo test"` gives in `jin.toml`, with every default.
pub(crate) fn minimal() -> Check {
    Check {
        line: 2,
        col: 6,
        runner: Some("cargo".to_string()),
        ..Check::new(
            "a".to_string(),
            "jin.toml".to_string(),
            strings(&["cargo", "test"]),
            Kind::Test,
            Cover::Repository,
        )
    }
}

pub(crate) const MINIMAL: &str = "[[check]]\nid = \"a\"\nrun = \"cargo test\"\n";

#[test]
fn a_minimal_check_takes_every_default_and_an_empty_ignore() {
    assert_eq!(read("jin.toml", MINIMAL, &never), Ok(minimal()));
}

#[test]
fn the_spec_example_in_a_nested_file_resolves_its_paths_from_that_folder() {
    let text = "[[check]]\n\
        id        = \"notes-integration\"\n\
        run       = \"scripts/itest.sh\"\n\
        runner    = \"junit\"\n\
        results   = \"out/itest.xml\"\n\
        tools     = [\"docker\"]\n\
        platforms = [\"macos-arm64\", \"linux-x86_64\"]\n\
        level     = \"integration\"\n";
    let in_repo = |p: &str| p == "notes/scripts/itest.sh";
    let expected = Check {
        id: "notes-integration".to_string(),
        file: "notes/jin.toml".to_string(),
        line: 2,
        col: 13,
        run: strings(&["scripts/itest.sh"]),
        runner: Some("junit".to_string()),
        starts: Some("notes/scripts/itest.sh".to_string()),
        results: Some("notes/out/itest.xml".to_string()),
        tools: strings(&["docker"]),
        platforms: strings(&["macos-arm64", "linux-x86_64"]),
        level: Some("integration".to_string()),
        ..minimal()
    };
    assert_eq!(read("notes/jin.toml", text, &in_repo), Ok(expected));
}

#[test]
fn every_field_is_read_and_kept() {
    let text = "[[check]]\n\
        id = \"search-unit\"\n\
        run = [\"pytest\", \"search/tests\"]\n\
        kind = \"command\"\n\
        runner = \"pytest\"\n\
        covers = [\"search/\", \"store/schema/\"]\n\
        also = [\"fixtures/queries/\"]\n\
        outside = [\"../sibling\", \"/opt/sdk\"]\n\
        ignore = [\"Cargo.lock\"]\n\
        env = { SEARCH_BACKEND = \"sqlite\", A = \"1\" }\n\
        caller_env = [\"MODEL_DIR\", \"CACHE\"]\n\
        tools = [\"python3\"]\n\
        platforms = [\"linux-x86_64\"]\n\
        level = \"unit\"\n\
        fresh = true\n\
        flaky_ok = true\n\
        limit = \"10m\"\n\
        idle = \"90s\"\n\
        parallel = true\n\
        results = \"out/r.xml\"\n\
        broken_when = [\"connection refused\"]\n";
    let expected = Check {
        id: "search-unit".to_string(),
        run: strings(&["pytest", "search/tests"]),
        kind: Kind::Command,
        runner: Some("pytest".to_string()),
        cover: Cover::Paths(strings(&["search", "store/schema"])),
        also: strings(&["fixtures/queries"]),
        outside: strings(&["../sibling", "/opt/sdk"]),
        ignore: strings(&["Cargo.lock"]),
        env: BTreeMap::from([
            ("A".to_string(), "1".to_string()),
            ("SEARCH_BACKEND".to_string(), "sqlite".to_string()),
        ]),
        caller_env: strings(&["MODEL_DIR", "CACHE"]),
        tools: strings(&["python3"]),
        platforms: strings(&["linux-x86_64"]),
        level: Some("unit".to_string()),
        fresh: Some(true),
        flaky_ok: true,
        limit_secs: Some(600),
        idle_secs: 90,
        parallel: true,
        results: Some("out/r.xml".to_string()),
        broken_when: strings(&["connection refused"]),
        ..minimal()
    };
    assert_eq!(read("jin.toml", text, &always), Ok(expected));
}
