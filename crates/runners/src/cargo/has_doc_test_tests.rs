use super::has_doc_test::has_doc_test;

/// (case, source, answer expected).
type Row<'a> = (&'a str, &'a str, bool);

#[test]
fn has_doc_test_finds_a_fenced_block_rustdoc_runs() {
    let rows: [Row<'_>; 32] = [
        ("path binding", "let path = \"x\";\nfn f() {}\n", false),
        ("path argument", "fn f(path: &str) -> &str { path }\n", false),
        ("doc through cfg_attr", "#[cfg_attr(feature = \"x\", doc = \"Adds.\")]\npub fn f() {}\n", true),
        ("a #[path] module", "#[path = \"../shared/a.rs\"]\nmod a;\n", true),
        ("a path through cfg_attr", "#[cfg_attr(unix, path = \"../unix/a.rs\")]\nmod a;\n", true),
        ("an include!", "include!(concat!(env!(\"OUT_DIR\"), \"/gen.rs\"));\n", true),
        ("the word include in a comment", "// include the header\nfn f() {}\n", false),
        ("doc attribute with include_str!", "#![doc = include_str!(\"../README.md\")]\n", true),
        ("doc attribute with a literal", "#[doc = \"Adds.\"]\npub fn f() {}\n", true),
        ("/** block doc comment", "/** Adds. */\npub fn f() {}\n", true),
        ("/*! block doc comment", "/*!\n The crate.\n*/\n", true),
        ("/*** plain comment", "/*** banner ***/\nfn f() {}\n", false),
        ("plain /* */ comment", "/* ```\n f();\n``` */\nfn f() {}\n", false),
        ("indented code, four spaces", "/// Adds:\n///\n///     assert!(f());\npub fn f() {}\n", true),
        ("indented code, a tab", "//! Use:\n//!\n//!\tf();\n", true),
        ("indented line inside a text block", "/// ```text\n///     x\n/// ```\n", false),
        ("three spaces of indent", "///    f();\n", false),
        ("a line of only spaces", "///      \n/// Adds.\n", false),
        ("indented //// line", "////     f();\n", false),
        ("rust block", "/// ```rust\n/// assert!(true);\n/// ```\npub fn f() {}\n", true),
        ("bare fence", "/// ```\n/// f();\n/// ```\n", true),
        ("inner doc", "//! ```\n//! f();\n//! ```\n", true),
        ("tilde fence", "/// ~~~\n/// f();\n/// ~~~\n", true),
        ("no space after the marker", "///```\n///f();\n///```\n", true),
        ("text block", "/// ```text\n/// x\n/// ```\n", false),
        ("ignore block", "/// ```ignore\n/// f();\n/// ```\n", false),
        ("rust,ignore block", "/// ```rust,ignore\n/// f();\n/// ```\n", false),
        ("no_run block", "/// ```no_run\n/// f();\n/// ```\n", true),
        ("closing fence of a text block", "/// ```text\n/// x\n/// ```\n/// Plain prose.\npub fn f() {}\n", false),
        ("fence in a plain comment", "// ```\n// f();\n// ```\n", false),
        ("fence in a //// comment", "//// ```\n//// f();\n//// ```\n", false),
        ("a later doc comment's block", "/// ```text\n/// x\npub fn f() {}\n/// ```\n/// g();\n", true),
    ];
    let wrong: Vec<String> = rows
        .into_iter()
        .filter_map(|(case, source, expected)| {
            let got = has_doc_test(source);
            (got != expected).then(|| format!("{case}: gave {got}, expected {expected}"))
        })
        .collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}
