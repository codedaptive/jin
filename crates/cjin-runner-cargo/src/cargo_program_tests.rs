// codechi:test zut
use super::cargo_program::cargo_program;
use std::cell::RefCell;
use std::ffi::OsString;

type Row = (bool, Option<OsString>, &'static str, &'static str, Option<&'static str>, bool, OsString);

#[test]
fn cargo_override_then_home_then_path() {
    let unix = "/u/bob/.cargo/bin/cargo";
    let custom = "/opt/cargo/bin/cargo";
    let profile = r"C:\Users\bob\.cargo\bin\cargo.exe";
    let mut rows: Vec<Row> = vec![
        (false, Some("/custom".into()), "HOME", "/u/bob", None, true, "/custom".into()),
        (true, Some(r"D:\custom.exe".into()), "USERPROFILE", r"C:\Users\bob", None, true, r"D:\custom.exe".into()),
        (false, None, "HOME", "/u/bob", Some(unix), true, unix.into()),
        (false, None, "CARGO_HOME", "/opt/cargo", Some(custom), true, custom.into()),
        (true, None, "USERPROFILE", r"C:\Users\bob", Some(profile), true, profile.into()),
        (true, None, "HOME", r"D:\wrong", Some(r"\.cargo\bin\cargo.exe"), false, "cargo".into()),
        (false, None, "HOME", "/u/bob", Some(unix), false, "cargo".into()),
    ];
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStringExt;
        rows.push((false, Some(OsString::from_vec(b"/opt/\xffbin/cargo".to_vec())), "HOME", "/u/bob", None, true, OsString::from_vec(b"/opt/\xffbin/cargo".to_vec())));
    }
    for (windows, cargo, key, value, candidate, exists, expected) in rows {
        let checked = RefCell::new(Vec::new());
        let actual = cargo_program(windows, cargo.clone(), |k| (k == key).then(|| value.to_owned()), |path| {
            checked.borrow_mut().push(path.to_str().unwrap().to_owned());
            exists
        });
        assert_eq!(checked.into_inner(), candidate.into_iter().collect::<Vec<_>>(), "{cargo:?} {key}={value}");
        assert_eq!(actual, expected, "{cargo:?} {key}={value}");
    }
}
