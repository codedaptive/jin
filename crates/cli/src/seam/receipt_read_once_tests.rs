use std::cell::Cell;
use std::path::Path;

use receipts::{FullReceipt, ReceiptFileError};

use super::receipt_read_once::receipt_read_once;

#[test]
fn receipt_read_once_keeps_the_last_whole_answer() {
    let rows: &[(&[&str], usize, bool)] = &[
        (&["a", "a"], 1, false),
        (&["a", "b"], 2, false),
        (&["a", "b", "a"], 3, false),
        (&["a", "a"], 1, true),
    ];
    for (paths, expected_calls, fails) in rows {
        let asks = Cell::new(0);
        let read = |path: &Path| {
            asks.set(asks.get() + 1);
            if *fails {
                Err(ReceiptFileError::Io { path: path.into(), error: "unreadable".into() })
            } else {
                Ok(FullReceipt { replaces: vec![path.to_str().unwrap().into()], ..FullReceipt::default() })
            }
        };
        let cached = receipt_read_once(&read);
        for path in *paths {
            let expected = if *fails {
                Err(ReceiptFileError::Io { path: (*path).into(), error: "unreadable".into() })
            } else {
                Ok(FullReceipt { replaces: vec![(*path).into()], ..FullReceipt::default() })
            };
            assert_eq!(cached(Path::new(path)), expected, "{paths:?}");
        }
        assert_eq!(asks.get(), *expected_calls, "{paths:?}");
    }
}
