use std::path::Path;

use super::ps_quote::ps_quote;

#[test]
fn ps_quote_rows() {
    let rows = [
        (r"C:\plain\inner", r"'C:\plain\inner'"),
        (r"C:\it's\inner", r"'C:\it''s\inner'"),
        ("C:\\a\u{2018}b\u{2019}c", "'C:\\a\u{2018}\u{2018}b\u{2019}\u{2019}c'"),
        ("C:\\a\u{201A}b\u{201B}c", "'C:\\a\u{201A}\u{201A}b\u{201B}\u{201B}c'"),
        (r"C:\$dollar\`tick", r"'C:\$dollar\`tick'"),
    ];
    for (path, expected) in rows {
        assert_eq!(ps_quote(Path::new(path)).as_deref(), Ok(expected), "{path}");
    }
}
