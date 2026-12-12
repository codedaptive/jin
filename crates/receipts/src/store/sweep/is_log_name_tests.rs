use super::is_log_name;

#[test]
fn is_log_name_takes_only_a_receipt_id_dot_log() {
    let rows: [(&str, bool); 10] = [
        ("0123456789abcdef.log", true),
        ("0123456789ABCDEF.log", false),
        ("0123456789abcde.log", false),
        ("0123456789abcdef0.log", false),
        ("0123456789abcdef.LOG", false),
        ("0123456789abcdef.log.tmp", false),
        ("0123456789abcdef", false),
        ("stray.log", false),
        ("notes.txt", false),
        (".log", false),
    ];
    for (name, expected) in rows {
        assert_eq!(is_log_name(name), expected, "{name:?}");
    }
}
