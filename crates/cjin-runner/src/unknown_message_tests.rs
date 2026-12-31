// codechi:test zut
use crate::UnknownMessage;

#[test]
fn unknown_message_round_trips() {
    enum Row { RoundTrip(&'static str), BuildEmpty, ReadEmpty }
    let mut failed = Vec::new();
    for (label, check) in [
        ("empty", Row::RoundTrip("")),
        ("single character", Row::RoundTrip("x")),
        ("crlf", Row::RoundTrip("a\r\nb\r\n")),
        ("whitespace", Row::RoundTrip(" \t\n  \n")),
        ("blank line", Row::RoundTrip("first\n\nthird\n")),
        ("twenty-five lines", Row::RoundTrip("1\n2\n3\n4\n5\n6\n7\n8\n9\n10\n11\n12\n13\n14\n15\n16\n17\n18\n19\n20\n21\n22\n23\n24\n25\n")),
        ("build without output", Row::BuildEmpty),
        ("read without separator", Row::ReadEmpty),
    ] {
        let row = std::panic::catch_unwind(|| match check {
            Row::RoundTrip(output) => assert_eq!(UnknownMessage::output(&UnknownMessage::build("p:t", output)), output, "{label}"),
            Row::BuildEmpty => assert_eq!(UnknownMessage::build("p:t", ""), "unknown test p:t", "{label}"),
            Row::ReadEmpty => assert_eq!(UnknownMessage::output("unknown test p:t"), "", "{label}"),
        });
        if row.is_err() { failed.push(label); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn header_reads_the_header_of_a_built_message() {
    let mut failed = Vec::new();
    for (label, output) in [
        ("with output", "boom"),
        ("no output", ""),
        ("multi-line output", "first\nsecond\nthird\n"),
    ] {
        let row = std::panic::catch_unwind(|| {
            assert_eq!(UnknownMessage::header(&UnknownMessage::build("p:t", output)), "unknown test p:t", "{label}")
        });
        if row.is_err() { failed.push(label); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
