// codechi:test zut
use crate::place::Place::{CheckedOut, LeftOut, Missing};

#[test]
fn parse_tracked() {
    let bad = Err("ls-files gave an entry that cannot be read");
    for (input, expected) in [
        (vec!["H 100644 aa 0\tdir\\a b"], Ok(vec![("dir/a b", "100644", "aa", CheckedOut)])),
        (vec!["M 100755 b 1\tz", "M 100644 c 2\tz", "H 120000 d 0\ta"],
            Ok(vec![("z", "100755", "b", CheckedOut), ("a", "120000", "d", CheckedOut)])),
        (vec!["H 160000 a 0\tx", "R 100644 b 0\tx"], Ok(vec![("x", "160000", "a", Missing)])),
        (vec!["R 100644 a 0\tx", "S 100755 b 0\tx", "R 100644 c 0\tx"], Ok(vec![("x", "100644", "a", LeftOut)])),
        (vec!["H 100644 a 0\tx", "X 100644 a 0\ty"], bad.clone()),
        (vec!["H 100600 a 0\tx"], bad.clone()),
        (vec!["H 100644  0\tx"], bad.clone()),
        (vec!["H 100644 a \tx"], bad.clone()),
        (vec!["H 100644 a 0 extra\tx"], bad.clone()),
        (vec!["H 100644 a 0\t"], bad.clone()),
        (vec!["H 100644 a 0 x"], bad),
    ] {
        let records: Vec<_> = input.iter().copied().map(String::from).collect();
        let files = crate::parse_tracked::parse_tracked(&records);
        let actual = files.as_deref().map(|files| files.iter().map(|f| {
            (f.path.as_str(), f.mode.as_str(), f.id.as_str(), f.place)
        }).collect::<Vec<_>>()).map_err(String::as_str);
        assert_eq!(actual, expected, "{input:?}");
    }
}
