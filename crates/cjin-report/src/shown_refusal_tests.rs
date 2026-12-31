// codechi:test zut
use crate::Report;

macro_rules! shown_refusal_rows {
    ($($name:ident: ($endings:expr, $refusal:expr, $expected:expr)),+ $(,)?) => {
        $(#[test]
        fn $name() {
            let endings: &[(Option<&str>, &str)] = &$endings;
            let report = Report {
                refusal_endings: endings.iter().map(|(body, line)| (body.map(String::from), line.to_string())).collect(),
                refusal: Option::<&str>::map($refusal, String::from),
                ..Report::default()
            };
            assert_eq!(report.shown_refusal().as_deref(), $expected);
        })+
    };
}

shown_refusal_rows! {
    nothing_refused: ([], None, None),
    a_body_alone: ([], Some("body\nsecond"), Some("body\nsecond")),
    a_line_alone: ([(None, "the bound passed. cut")], None, Some("the bound passed. cut")),
    parts_keep_their_order_and_newlines: (
        [(Some("earlier\n"), "the bound passed. cut"), (None, "Jin was told to stop; cut")],
        Some("last\nbody"),
        Some("earlier\n\nthe bound passed. cut\nJin was told to stop; cut\nlast\nbody")
    ),
}

#[test]
fn text_and_json_show_the_held_refusal_lines_before_the_body() {
    let report = Report {
        exit: 4,
        refusal_endings: vec![(Some("earlier body".into()), "the bound passed. cut".into())],
        refusal: Some("last body".into()),
        ..Report::default()
    };
    let text = report.text();
    assert!(text.contains("refused: earlier body\nthe bound passed. cut\nlast body"), "{text}");
    let json: serde_json::Value = serde_json::from_str(&report.json()).unwrap();
    assert_eq!(json["refusal"], "earlier body\nthe bound passed. cut\nlast body");
}
