use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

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
        (r"\b(overlay)\b", "let overlay = 1;")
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
