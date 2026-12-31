// codechi:test zit
use cjin_evaluator::Evaluator;
use cjin_rows::{RowSource, WT};
use std::collections::BTreeSet;
use std::path::Path;

#[test]
fn rows_from_reads_names_a_read_under_a_non_canonical_top_relative_to_it() {
    let cases = [
        ("dotted top, read in its form", "dotted", "given"),
        #[cfg(windows)]
        ("plain top, verbatim read", "plain", "verbatim"),
        #[cfg(windows)]
        ("verbatim top, plain read", "verbatim", "plain"),
    ];
    for (case, top_form, read_form) in cases {
        let tmp = tempfile::tempdir().unwrap();
        let plain = tmp.path().join("w");
        std::fs::create_dir(&plain).unwrap();
        let top = match top_form {
            "dotted" => plain.join("..").join("w"),
            "plain" => plain.clone(),
            "verbatim" => plain.canonicalize().unwrap(),
            _ => unreachable!(),
        };
        std::fs::write(top.join("a.rs"), "one").unwrap();
        let tracked: BTreeSet<String> = ["a.rs".to_string()].into();
        let read = match read_form {
            "given" => top.join("a.rs"),
            "verbatim" => top.canonicalize().unwrap().join("a.rs"),
            "plain" => plain.join("a.rs"),
            _ => unreachable!(),
        };
        let reads = [read].into();
        let eval = Evaluator::new(&top);
        let result = eval.rows_from_reads(&reads, &Default::default(), &Default::default(), &tracked, &Default::default());
        assert_eq!(result.rows.iter().map(|r| (r.kind.as_str(), r.name.as_str())).collect::<Vec<_>>(), vec![(WT, "a.rs")], "{case}");
        assert!(result.untracked.is_empty(), "{case}");
        assert_eq!(eval.top(), Path::new(if top_form == "verbatim" { &plain } else { &top }), "{case}");
    }
}
