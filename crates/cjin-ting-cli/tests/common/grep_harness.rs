use cjin_ting::{Declaration, NotReady, Ting, TingError};
use cjin_ting_cli::CliTing;
use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::time::Duration;

pub enum Expected {
    Mentions(&'static [&'static str]),
    Declarations(&'static [&'static str]),
    Placed(&'static [&'static str], &'static [(&'static str, Result<&'static [&'static str], &'static str>)]),
    Silent,
    NothingIndexed(&'static str),
}

pub struct Case {
    pub name: &'static str,
    pub tree: &'static [&'static str],
    pub under: &'static str,
    pub body: &'static str,
    pub expected: Expected,
}

pub fn run_cases(cases: impl IntoIterator<Item = Case>, bound: Duration) {
    let mut failures = Vec::new();
    for case in cases {
        let result = std::panic::catch_unwind(|| {
            let temp = tempfile::tempdir().unwrap();
            let names: Vec<String> = match case.expected {
                Expected::Placed(names, _) => names.iter().map(|name| name.to_string()).collect(),
                _ => vec!["overlay".to_string()],
            };
            let (repo, program) = setup(
                temp.path(), case.tree, case.body, matches!(case.expected, Expected::Declarations(_)), names.len() > 1,
            );
            let ting = CliTing::new(&program, &repo).with_question_bound(bound);
            let end = std::time::Instant::now() + Duration::from_secs(3600);
            match case.expected {
                Expected::Mentions(paths) => {
                    let expected = BTreeMap::from([("overlay".to_string(), Ok(paths.iter().map(|p| p.to_string()).collect()))]);
                    assert_eq!(ting.mentioned_all(&names, case.under, end), Ok(expected));
                }
                Expected::Declarations(paths) => {
                    let expected = BTreeMap::from([("overlay".to_string(), Ok(paths.iter().map(|p| Declaration {
                        path: p.to_string(), qualified: "overlay".to_string(),
                    }).collect()))]);
                    assert_eq!(ting.declared_all(&names, case.under, end), Ok(expected));
                }
                Expected::Placed(_, entries) => {
                    let expected: BTreeMap<_, _> = entries.iter().map(|(name, value)| {
                        ((*name).to_string(), match value {
                            Ok(paths) => Ok(paths.iter().map(|path| (*path).to_string()).collect::<Vec<_>>()),
                            Err(text) => Err(NotReady::CutShort((*text).to_string())),
                        })
                    }).collect();
                    assert_eq!(ting.mentioned_all(&names, case.under, end), Ok(expected), "{}", case.name);
                }
                Expected::NothingIndexed(folder) => {
                    assert_eq!(ting.mentioned_all(&names, case.under, end), Err(TingError::NothingIndexedUnder(folder.to_string())), "{}", case.name);
                }
                Expected::Silent => {
                    assert_eq!(ting.mentioned_all(&names, case.under, end), Err(TingError::NotReady(NotReady::Silent(bound.as_secs()))));
                }
            }
        });
        if result.is_err() {
            failures.push(case.name);
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}

pub fn setup(temp: &Path, tree: &[&str], body: &str, declarations: bool, multiple_names: bool) -> (std::path::PathBuf, std::path::PathBuf) {
    let repo = temp.join("repo");
    fs::create_dir(&repo).unwrap();
    for path in tree {
        let full = repo.join(path);
        if path.ends_with('/') {
            fs::create_dir_all(full).unwrap();
        } else {
            fs::create_dir_all(full.parent().unwrap()).unwrap();
            fs::write(full, "").unwrap();
        }
    }
    let program = temp.join("ccting");
    let (pattern, text) = if declarations {
        (r"\b(fn|func)\s+(overlay)\b", "fn overlay() {}")
    } else {
        (r"\b(overlay)\b", "let overlay = underlay;")
    };
    let pattern_check = if multiple_names { "true".to_string() } else { format!("[ \"$3\" = '{pattern}' ]") };
    let script = format!(r##"#!/bin/sh
TOP={repo:?}
[ "$1" = grep ] && [ "$2" = --json ] && {pattern_check} || exit 9
if [ "$#" = 5 ] && [ "$4" = -p ] && [ "$5" = "$TOP" ]; then
    scope=root
elif [ "$#" = 7 ] && [ "$4" = --in ] && [ "$6" = -p ] && [ "$7" = "$TOP" ]; then
    scope=$5
else
    exit 9
fi
capped() {{ echo '{{"pattern":"overlay","filesSearched":1,"totalHits":1,"groups":[],"truncated":{{"files":0,"hits":1}}}}'; }}
unreadable() {{ echo '{{"pattern":"overlay","filesSearched":1,"totalHits":0,"groups":[],"truncated":{{"files":1,"hits":0}}}}'; }}
whole() {{ printf '%s\n' '{{"pattern":"overlay","filesSearched":1,"totalHits":1,"groups":[{{"symbol":null,"path":"'"$1"'","hits":[{{"line":1,"text":"{text}"}}]}}],"truncated":{{"files":0,"hits":0}}}}'; }}
{body}
"##);
    fs::write(&program, script).unwrap();
    fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).unwrap();
    (repo, program)
}
