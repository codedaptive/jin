// codechi:test zut
use crate::holding_root::holding_root;
use cjin_cases::TestRoot;

#[test]
fn holding_root_stops_at_the_closest_configured_folder() {
    let rows: &[(&[&str], &str, &str)] = &[
        (&["sample/build", "sample"], "sample/build/test_b.py", "sample/build"),
        (&["sample", "sample/build"], "sample/build", "sample/build"),
        (&["sample"], "samples/helper.py", "samples/helper.py"),
        (&["."], "build/test_b.py", ""),
        (&[""], "sample/helper.py", ""),
        (&[], "sample/helper.py", "sample/helper.py"),
    ];
    for &(paths, target, expected) in rows {
        let roots: Vec<_> = paths.iter().map(|path| TestRoot { path: (*path).into(), failed: None }).collect();
        assert_eq!(holding_root(&roots, target), expected, "{paths:?}: {target}");
    }
}
