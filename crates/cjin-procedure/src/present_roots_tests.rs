// codechi:test zut
use crate::present_roots::present_roots;
use cjin_cases::RunnerConfig;
use cjin_repo::{CommitAnswer, FileStates, Files, Repository};
use cjin_runner::RunFault;
use std::collections::BTreeSet;
use std::path::Path;

struct Sparse {
    tracked: BTreeSet<String>,
    left_out: Result<BTreeSet<String>, RunFault>,
}

impl Repository for Sparse {
    fn head(&self, _: &Path) -> Result<Option<String>, RunFault> {
        Ok(None)
    }

    fn files(&self, _: &Path) -> Result<Files, RunFault> {
        Ok(Files { tracked: self.tracked.clone(), ..Files::default() })
    }

    fn left_out_files(&self, _: &Path) -> Result<BTreeSet<String>, RunFault> {
        self.left_out.clone()
    }

    fn file_states(&self, _: &Path) -> Result<FileStates, RunFault> { unreachable!() }
    fn file_states_at(&self, _: &Path, _: &str) -> Result<FileStates, RunFault> { unreachable!() }
    fn commit_of(&self, _: &Path, _: &str) -> CommitAnswer { unreachable!() }
}

fn runner(name: &str, roots: &[&str]) -> RunnerConfig {
    RunnerConfig { name: name.into(), kind: "pytest".into(), roots: roots.iter().map(|r| (*r).into()).collect(), program: None }
}

#[test]
fn present_roots_keeps_what_the_folder_holds_and_names_what_it_leaves_out() {
    let set = |names: &[&str]| names.iter().map(|s| s.to_string()).collect::<BTreeSet<_>>();
    let tracked = set(&["v2/tests/a.py", "v2/tests/b.py", "half/x.py", "half/y.py", "lib/c.py"]);
    let runners = [runner("py", &["v2/tests", "half", "lib"]), runner("sh", &["v2/tests/a.py"])];
    for (label, left_out, wanted) in [
        ("one root left out", Ok(set(&["v2/tests/a.py", "v2/tests/b.py"])),
            Ok((vec![vec!["half", "lib"], vec![]], vec!["py:v2/tests", "sh:v2/tests/a.py"]))),
        ("partly present root kept", Ok(set(&["half/x.py"])), Ok((vec![vec!["v2/tests", "half", "lib"], vec!["v2/tests/a.py"]], vec![]))),
        ("all present", Ok(set(&[])), Ok((vec![vec!["v2/tests", "half", "lib"], vec!["v2/tests/a.py"]], vec![]))),
        ("left-out read fails", Err(RunFault::Failed("git sparse-checkout failed".into())), Err("4:git sparse-checkout failed")),
    ] {
        let repo = Sparse { tracked: tracked.clone(), left_out };
        let got = present_roots(&repo, Path::new("/work"), &runners).map(|(kept, left)| {
            let kept: Vec<(String, Vec<String>)> = kept.into_iter().map(|r| (r.name, r.roots.into_iter().map(|root| root.path).collect())).collect();
            (kept, left)
        });
        let expected = wanted.map(|(present, named): (Vec<Vec<&str>>, Vec<&str>)| {
            let kept: Vec<(String, Vec<String>)> = ["py", "sh"].iter().zip(present)
                .map(|(name, roots)| (name.to_string(), roots.into_iter().map(String::from).collect())).collect();
            (kept, named.into_iter().map(String::from).collect::<Vec<String>>())
        }).map_err(|text: &str| RunFault::Failed(text.into()));
        assert_eq!(got, expected, "{label}");
    }
}
