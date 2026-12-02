use super::left_out_fix::left_out_fix;

#[test]
fn left_out_fix_names_the_folders_own_tool() {
    // jj, mortar, then the command expected.
    let rows: [(bool, bool, &str); 4] = [
        (true, false, "jj sparse set --add crates/b/src/lib.rs"),
        (true, true, "jj sparse set --add crates/b/src/lib.rs"),
        (false, true, "mr need crates/b/src/lib.rs"),
        (false, false, "git sparse-checkout add crates/b/src/lib.rs"),
    ];
    for (jj, mortar, expected) in rows {
        assert_eq!(left_out_fix("crates/b/src/lib.rs", jj, mortar), expected, "jj={jj} mortar={mortar}");
    }
}
