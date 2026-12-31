// codechi:test zut
use std::collections::{BTreeMap, HashMap};

use crate::file_estimates::file_estimates;

#[test]
fn one_read_per_batch_keyed_by_source_and_file() {
    let map = |rows: &[(&str, &str)]| -> BTreeMap<String, String> {
        rows.iter()
            .map(|(id, value)| (id.to_string(), value.to_string()))
            .collect()
    };
    let key = |source: &str, file: &str| (source.to_string(), file.to_string());

    let roots = map(&[("a", "rust:."), ("b", "rust:."), ("c", "rust:sub"), ("d", "rust:.")]);
    let files = map(&[("a", "t.rs"), ("b", "t.rs"), ("c", "t.rs"), ("e", "u.rs")]);
    let times = HashMap::from([(key("rust:.", "t.rs"), 10), (key("rust:sub", "t.rs"), 20)]);
    let mut asked = Vec::new();
    let got = file_estimates(&roots, &files, |keys| {
        asked.push(keys.to_vec());
        Ok(times.clone())
    });
    assert_eq!(got, Ok(times.clone()));
    assert_eq!(asked, vec![vec![key("rust:.", "t.rs"), key("rust:sub", "t.rs")]]);

    let failed = file_estimates(&roots, &files, |_| Err("unreadable".to_string()));
    assert_eq!(failed, Err("unreadable".to_string()));

    let unjoined = file_estimates(&map(&[("d", "rust:.")]), &files, |_| {
        Err("read with no keys".to_string())
    });
    assert_eq!(unjoined, Ok(HashMap::new()));
}
