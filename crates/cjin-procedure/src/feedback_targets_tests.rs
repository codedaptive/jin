mod feedback_targets {
    use crate::feedback_targets::feedback_targets;
    use cjin_cases::RunnerConfig;
    use std::collections::{BTreeMap, BTreeSet};

    #[test]
    fn runner_targets() {
        let runners = [
            RunnerConfig { name: "py".into(), kind: "pytest".into(), roots: vec!["top".into()], program: None },
            RunnerConfig { name: "rs".into(), kind: "cargo".into(), roots: vec!["top".into(), "top/pkg".into(), "a".into()], program: None },
        ];
        for (file, left_out, folders, expected) in [
            ("top/x.py", vec![], vec![], BTreeMap::from([("py".into(), BTreeSet::from(["top/x.py".into()]))])),
            ("top/pkg/x.rs", vec![], vec![], BTreeMap::from([("rs".into(), BTreeSet::from(["top".into(), "top/pkg".into()]))])),
            ("top/pkg/x.rs", vec![], vec!["top/pkg"], BTreeMap::from([("rs".into(), BTreeSet::from(["top".into()]))])),
            ("top/x.rs", vec![], vec!["top"], BTreeMap::new()),
            ("top/x.py", vec!["top/x.py"], vec![], BTreeMap::new()),
            ("top/x.txt", vec![], vec![], BTreeMap::new()),
        ] {
            let got = feedback_targets(&runners, &BTreeSet::from([file.into()]),
                &left_out.into_iter().map(String::from).collect(), &folders.into_iter().map(String::from).collect());
            assert_eq!(got, expected, "{file}");
        }
    }
}
