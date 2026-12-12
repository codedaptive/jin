use super::with_run_log_line::with_run_log_line;

#[test]
fn inserts_after_first_receipts_line_unless_union_is_present() {
    let binary = "validation/jin/** -diff merge=binary";
    let union = "validation/jin/**/runs.log merge=union";
    let rows = [
        (String::new(), Some(format!("{union}\n"))),
        (format!(" {binary}\nother"), Some(format!(" {binary}\nother\n{union}\n"))),
        (binary.into(), Some(format!("{binary}\n{union}\n"))),
        (format!("{union} \n"), Some(format!("{union} \n{union}\n"))),
        (format!("é\n{binary}\r\n{binary}\ntail"), Some(format!("é\n{binary}\r\n{union}\n{binary}\ntail"))),
        (format!("{binary}\nother\n{union}\r\n"), None),
        (format!("{union}\r"), None),
    ];
    for (input, expected) in rows {
        assert_eq!(with_run_log_line(&input), expected, "{input:?}");
    }
}
