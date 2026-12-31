use super::*;

#[test]
fn console_failure_reports() {
    let ids = ["Core.A/bad()", "Core.B/bad()"].map(String::from);
    for (count, output, expected) in [
        (1, "Test bad() failed after 0.1 seconds.", vec![true]),
        (2, "Test bad() failed after 0.1 seconds.", vec![false, false]),
        (1, "Test other() failed after 0.1 seconds.", vec![false]),
    ] {
        let mut ended = Ended::new();
        said_failed(&mut ended, &ids[..count], "Core", output);
        assert_eq!(ended.values().map(|end| end.reported).collect::<Vec<_>>(), expected, "{count} {output}");
    }
}
