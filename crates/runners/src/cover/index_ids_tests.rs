use std::collections::BTreeMap;

use super::index_ids::index_ids;

const A: &str = "8baef1b4abc478178b004d62031cf7fe6db6f903";
const B: &str = "e69de29bb2d1d6434b8f29ae775ad8c2e48c5391";
const C: &str = "3b18e512dba79e4c8300dd08aeb37f8e728b8dad";

/// A row: its name, the listing, and the map wanted, or a word the error must hold.
type Row = (&'static str, Vec<u8>, Result<Vec<(&'static str, &'static str)>, &'static str>);

#[test]
fn index_ids_maps_each_path_to_its_first_records_id() {
    let rows: [Row; 7] = [
        ("a plain record", format!("100644 {A} 0\tplain.txt\0").into_bytes(), Ok(vec![("plain.txt", A)])),
        (
            "two paths",
            format!("100755 {A} 0\trun.sh\0120000 {B} 0\tsub/link\0").into_bytes(),
            Ok(vec![("run.sh", A), ("sub/link", B)]),
        ),
        ("a path holding a newline", format!("100644 {B} 0\tline\nbreak\0").into_bytes(), Ok(vec![("line\nbreak", B)])),
        (
            "an unmerged path keeps stage 1",
            format!("100644 {A} 1\tboth.txt\0100644 {B} 2\tboth.txt\0100644 {C} 3\tboth.txt\0").into_bytes(),
            Ok(vec![("both.txt", A)]),
        ),
        ("empty input", Vec::new(), Ok(Vec::new())),
        ("a record without a TAB", format!("100644 {A} 0 plain.txt\0").into_bytes(), Err("TAB")),
        (
            "a path that is not UTF-8",
            [format!("100644 {A} 0\t").into_bytes(), b"bad\xff\0".to_vec()].concat(),
            Err("not UTF-8"),
        ),
    ];
    let failures: Vec<String> = rows
        .into_iter()
        .filter_map(|(name, listing, want)| {
            let got = index_ids(&listing);
            let fine = match (&got, &want) {
                (Ok(map), Ok(pairs)) => {
                    let wanted: BTreeMap<String, String> =
                        pairs.iter().map(|(path, id)| ((*path).to_owned(), (*id).to_owned())).collect();
                    *map == wanted
                }
                (Err(message), Err(word)) => message.contains(word),
                _ => false,
            };
            (!fine).then(|| format!("{name}: got {got:?}, want {want:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}
