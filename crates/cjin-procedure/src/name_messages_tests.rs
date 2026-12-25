// codechi:test zut
use crate::name_messages::name_messages;

#[test]
fn name_messages_rows() {
    let rows: [(&str, &[&str], &[&str], &[&str], &[&str]); 5] = [
        (
            "skipped root",
            &["py:a: a cannot be listed", "py:ab: ab cannot be listed"],
            &["py:a"],
            &[],
            &["py:ab: ab cannot be listed"],
        ),
        (
            "already a finding",
            &["py:c: c cannot be listed", "py:d: d cannot be listed"],
            &[],
            &["py:c: c cannot be listed"],
            &["py:c: c cannot be listed", "py:d: d cannot be listed"],
        ),
        (
            "order kept",
            &["py:z: z", "py:m: m", "py:a: a"],
            &["py:q"],
            &[],
            &["py:z: z", "py:m: m", "py:a: a"],
        ),
        (
            "child root not skipped",
            &["py:a: x", "py:a:b: y"],
            &["py:a"],
            &[],
            &["py:a:b: y"],
        ),
        (
            "empty skip list",
            &["py:a: a", "py:a: a", "py:b: b"],
            &[],
            &[],
            &["py:a: a", "py:b: b"],
        ),
    ];
    for (name, messages, skip, before, expected) in rows {
        let skip: Vec<String> = skip.iter().map(|root| root.to_string()).collect();
        let mut findings: Vec<String> = before.iter().map(|line| line.to_string()).collect();
        name_messages(messages.iter().map(|message| message.to_string()).collect(), &skip, &mut findings);
        assert_eq!(findings, expected, "{name}");
    }
}
