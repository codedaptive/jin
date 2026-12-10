use super::go_event::GoEvent;
use super::parse_event::parse_event;

fn event(action: &str, package: Option<&str>, test: Option<&str>, output: Option<&str>) -> Option<GoEvent> {
    Some(GoEvent {
        action: action.to_string(),
        package: package.map(str::to_string),
        test: test.map(str::to_string),
        output: output.map(str::to_string),
    })
}

#[test]
fn parse_event_reads_test2json_lines_and_nothing_else() {
    let rows = [
        (
            concat!(
                r#"{"Time":"2026-11-21T14:21:46.239335-06:00","Action":"run","#,
                r#""Package":"example.com/m/table","Test":"TestPass"}"#,
            ),
            event("run", Some("example.com/m/table"), Some("TestPass"), None),
        ),
        (
            concat!(
                r#"{"Time":"2026-11-21T14:21:46-06:00","Action":"output","#,
                r#""Package":"p","Test":"TestQ","Output":"\tsaid \"hi\"\n"}"#,
            ),
            event("output", Some("p"), Some("TestQ"), Some("\tsaid \"hi\"\n")),
        ),
        (
            concat!(
                r#"{"Time":"2026-11-21T14:21:46.241246-06:00","Action":"fail","#,
                r#""Package":"example.com/m/table","Test":"TestFail","Elapsed":0}"#,
            ),
            event("fail", Some("example.com/m/table"), Some("TestFail"), None),
        ),
        (
            concat!(
                r#"{"Action":"fail","Package":"example.com/m/broken","Elapsed":0.081,"#,
                r#""FailedBuild":"example.com/m/broken [example.com/m/broken.test]"}"#,
            ),
            event("fail", Some("example.com/m/broken"), None, None),
        ),
        (
            concat!(
                r#"{"ImportPath":"example.com/m/broken [example.com/m/broken.test]","Action":"build-output","#,
                r##""Output":"# example.com/m/broken [example.com/m/broken.test]\n"}"##,
            ),
            event("build-output", None, None, Some("# example.com/m/broken [example.com/m/broken.test]\n")),
        ),
        (
            r#"  { "Action" : "output", "Output":"é\u001b\/\b\f\r 😀", "OutputType":null, "x":true, "y":-1.5e3 }  "#,
            event("output", None, None, Some("\u{e9}\u{1b}/\u{8}\u{c}\r \u{1F600}")),
        ),
        ("ok  \texample.com/m\t0.1s", None),
        ("{}", None),
        (r#"{"Action":1}"#, None),
        (r#"{"Action":"run","Package":"example.com/m/ta"#, None),
        (r#"{"Action":"run","Extra":{"a":"b"}}"#, None),
        (r#"{"Action":"run","Extra":["a"]}"#, None),
        (r#"{"Action":"output","Output":"\ud83d"}"#, None),
        (r#"{"Action":"run"} trailing"#, None),
    ];
    for (line, expected) in rows {
        assert_eq!(parse_event(line), expected, "line: {line}");
    }
}
