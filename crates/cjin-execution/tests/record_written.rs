// codechi:test zit
use cjin_execution::{read_written, record_written};
use std::time::{Duration, SystemTime};

#[test]
fn record_written_keeps_a_settled_file_stamp() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("build-output");
    std::fs::write(&path, b"built").unwrap();
    let modified = SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000);
    std::fs::File::options().write(true).open(&path).unwrap().set_modified(modified).unwrap();
    let metadata = std::fs::metadata(&path).unwrap();
    let records = record_written([path.clone()]);
    let record = records.get(&path).expect("the build output must have a settled record");
    assert_eq!(Some(*record), read_written(&path));

    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let ctime = SystemTime::UNIX_EPOCH + Duration::new(metadata.ctime().try_into().unwrap(), metadata.ctime_nsec().try_into().unwrap());
        assert_eq!(metadata.modified().unwrap(), modified);
        assert_eq!(record.changed, ctime);
        assert_ne!(record.changed, modified);
    }
    #[cfg(not(unix))]
    {
        assert_eq!(metadata.modified().unwrap(), modified);
        assert_eq!(record.changed, modified);
        println!("the system gives no change time; the file was dated by its modified time");
    }
}

#[test]
fn a_write_after_the_record_is_seen() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("build-output");
    std::fs::write(&path, b"built").unwrap();
    std::fs::File::options().write(true).open(&path).unwrap()
        .set_modified(SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000)).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();
    }
    let record = record_written([path.clone()])[&path];
    std::fs::write(&path, b"built").unwrap();
    assert_ne!(read_written(&path), Some(record));

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let record = record_written([path.clone()])[&path];
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).unwrap();
        let current = read_written(&path).unwrap();
        assert_ne!(current.mode, record.mode);
        assert_ne!(Some(current), Some(record));
    }
}

#[test]
fn a_replaced_file_has_a_new_identity() {
    let tmp = tempfile::tempdir().unwrap();
    let a = tmp.path().join("a");
    let b = tmp.path().join("b");
    std::fs::write(&a, b"built").unwrap();
    let record = record_written([a.clone()])[&a];
    std::fs::write(&b, b"built").unwrap();
    let modified = std::fs::metadata(&a).unwrap().modified().unwrap();
    std::fs::File::options().write(true).open(&b).unwrap().set_modified(modified).unwrap();
    std::fs::rename(&b, &a).unwrap();
    assert_ne!(read_written(&a).unwrap().identity, record.identity);
    assert_ne!(read_written(&a), Some(record));
}
