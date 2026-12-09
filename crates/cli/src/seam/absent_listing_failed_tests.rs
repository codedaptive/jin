use super::absent_listing_failed::absent_listing_failed;

#[test]
fn absent_listing_failed_tells_the_listing_from_other_read_errors() {
    let rows: [(&str, &str, bool); 5] = [
        (
            "the absent-path listing's error",
            "could not tell which paths are absent from the folder: could not read the jj workspace's sparse patterns: \
             jj could not run: jj: not found",
            true,
        ),
        ("listing the files", "could not list the folder's files: git failed", false),
        ("listing the submodules", "could not list the folder's submodules: git failed", false),
        ("reading the index", "could not read the folder's index: git failed", false),
        ("empty", "", false),
    ];
    for (name, why, expected) in rows {
        assert_eq!(absent_listing_failed(why), expected, "{name}");
    }
}
