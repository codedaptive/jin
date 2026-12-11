use super::no_check_file_at_reply::no_check_file_at_reply;

#[test]
fn no_check_file_at_reply_suggests_at_head() {
    let rows = [
        (
            "plain",
            false,
            "ccjin: commit abc123 has no jin.toml: nothing to prove\nnext: ccjin reproduce r-7 --at HEAD\n",
        ),
        (
            "json",
            true,
            concat!(
                "{\"verb\":\"reproduce\",\"error\":\"no check file\",\"exit\":6,",
                "\"next\":\"ccjin reproduce r-7 --at HEAD\"}\n"
            ),
        ),
    ];
    let mut failures = Vec::new();
    for (name, json, stdout) in rows {
        let got = no_check_file_at_reply("abc123", "r-7", json);
        if got.stdout != stdout || got.code != 6 {
            failures.push(format!("{name}: got code {} stdout {:?}", got.code, got.stdout));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
