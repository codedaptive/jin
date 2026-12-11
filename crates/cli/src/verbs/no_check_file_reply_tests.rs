use super::no_check_file_reply::no_check_file_reply;
use crate::json::JsonValue;

#[test]
fn no_check_file_reply_names_the_untracked_files() {
    let s = |t: &str| JsonValue::Str(t.to_string());
    let not_tracked = |paths: &[&str]| {
        vec![
            ("error".to_string(), s("not tracked")),
            ("paths".to_string(), JsonValue::Arr(paths.iter().map(|p| s(p)).collect())),
        ]
    };
    type Row<'a> = (&'a str, Vec<String>, &'a str, &'a str, &'a str, Vec<(String, JsonValue)>);
    let rows: Vec<Row> = vec![
        (
            "none on disk",
            vec![],
            "",
            "no jin.toml here",
            "add a jin.toml, or run one command: ccjin run -- <command>",
            vec![("error".to_string(), s("no jin.toml here"))],
        ),
        (
            "one, at the top",
            vec!["jin.toml".to_string()],
            "",
            "jin.toml is not tracked, so ccjin does not read it",
            "git add jin.toml, then: ccjin checks",
            not_tracked(&["jin.toml"]),
        ),
        (
            "several, at the top",
            vec!["jin.toml".to_string(), "sub/jin.toml".to_string()],
            "",
            "jin.toml, sub/jin.toml are not tracked, so ccjin does not read them",
            "git add jin.toml sub/jin.toml, then: ccjin checks",
            not_tracked(&["jin.toml", "sub/jin.toml"]),
        ),
        (
            "one at the top, from sub",
            vec!["jin.toml".to_string()],
            "sub",
            "jin.toml is not tracked, so ccjin does not read it",
            "git add ../jin.toml, then: ccjin checks",
            not_tracked(&["jin.toml"]),
        ),
        (
            "one in sub, from sub",
            vec!["sub/jin.toml".to_string()],
            "sub",
            "sub/jin.toml is not tracked, so ccjin does not read it",
            "git add jin.toml, then: ccjin checks",
            not_tracked(&["sub/jin.toml"]),
        ),
        (
            "a space and a quote, at the top",
            vec!["it's here/jin.toml".to_string()],
            "",
            "it's here/jin.toml is not tracked, so ccjin does not read it",
            r"git add 'it'\''s here/jin.toml', then: ccjin checks",
            not_tracked(&["it's here/jin.toml"]),
        ),
        (
            "dash-led, at the top",
            vec!["-x/jin.toml".to_string()],
            "",
            "-x/jin.toml is not tracked, so ccjin does not read it",
            "git add ./-x/jin.toml, then: ccjin checks",
            not_tracked(&["-x/jin.toml"]),
        ),
    ];
    let mut failures = Vec::new();
    for (name, untracked, ran_in, what, next, error) in rows {
        let got = no_check_file_reply(&untracked, ran_in);
        if got != (what.to_string(), next.to_string(), error.clone()) {
            failures.push(format!("{name}: got {got:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
