// codechi:test zut
use crate::present_roots::present_roots;
use cjin_cases::RunnerConfig;
use cjin_repo::{FileStates, Files, Repository};
use std::collections::BTreeSet;
use std::path::Path;

struct Sparse {
    tracked: BTreeSet<String>,
    left_out: BTreeSet<String>,
}

impl Repository for Sparse {
    fn files(&self, _: &Path) -> Result<Files, String> {
        Ok(Files { tracked: self.tracked.clone(), ..Files::default() })
    }

    fn left_out_files(&self, _: &Path) -> Result<BTreeSet<String>, String> {
        Ok(self.left_out.clone())
    }

    fn file_states(&self, _: &Path) -> Result<FileStates, String> { unreachable!() }
    fn file_states_at(&self, _: &Path, _: &str) -> Result<FileStates, String> { unreachable!() }
}

fn runner(name: &str, roots: &[&str]) -> RunnerConfig {
    RunnerConfig { name: name.into(), kind: "pytest".into(), roots: roots.iter().map(|r| (*r).into()).collect(), program: None }
}

#[test]
fn present_roots_keeps_what_the_folder_holds_and_names_what_it_leaves_out() {
    let set = |names: &[&str]| names.iter().map(|s| s.to_string()).collect::<BTreeSet<_>>();
    let tracked = set(&["v2/tests/a.py", "v2/tests/b.py", "half/x.py", "half/y.py", "lib/c.py"]);
    let runners = [runner("py", &["v2/tests", "half", "lib"]), runner("sh", &["v2/tests/a.py"])];
    for (label, left_out, present, named) in [
        ("one root left out", set(&["v2/tests/a.py", "v2/tests/b.py"]),
            vec![vec!["half", "lib"], vec![]], vec!["py:v2/tests", "sh:v2/tests/a.py"]),
        ("partly present root kept", set(&["half/x.py"]), vec![vec!["v2/tests", "half", "lib"], vec!["v2/tests/a.py"]], vec![]),
        ("all present", set(&[]), vec![vec!["v2/tests", "half", "lib"], vec!["v2/tests/a.py"]], vec![]),
    ] {
        let repo = Sparse { tracked: tracked.clone(), left_out };
        let (kept, left) = present_roots(&repo, Path::new("/work"), &runners).unwrap();
        let kept: Vec<(String, Vec<String>)> = kept.into_iter().map(|r| (r.name, r.roots.into_iter().map(|root| root.path).collect())).collect();
        let expected: Vec<(String, Vec<String>)> = ["py", "sh"].iter().zip(present)
            .map(|(name, roots)| (name.to_string(), roots.into_iter().map(String::from).collect())).collect();
        assert_eq!(kept, expected, "{label}");
        assert_eq!(left, named, "{label}");
    }
}
