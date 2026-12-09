use std::ffi::OsString;

use procio::Cmd;

use super::tool_form::tool_form;

#[test]
fn tool_form_gives_go_its_version_form_and_other_tools_none() {
    let (probe, _) = tool_form("go").expect("go has a row");
    let asked: Option<(OsString, Vec<OsString>)> = Some(("go".into(), vec!["version".into()]));
    assert_eq!(probe("go", &Cmd::new("cargo"), &|_| None), asked);
    for tool in ["docker", "gofmt"] {
        assert!(tool_form(tool).is_none(), "{tool} has no row");
    }
}
