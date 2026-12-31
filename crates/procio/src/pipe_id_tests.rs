use std::os::fd::AsRawFd;

#[test]
fn pipe_id_identifies_each_pipe() {
    let (first, _writer) = std::io::pipe().unwrap();
    let (second, _other) = std::io::pipe().unwrap();
    let file = std::fs::File::open(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml")).unwrap();
    let id = crate::pipe_id(first.as_raw_fd()).unwrap();
    for (name, fd, is_pipe, same) in [
        ("second reader", second.as_raw_fd(), true, false),
        ("file", file.as_raw_fd(), false, false),
        #[cfg(target_os = "linux")]
        ("first writer", _writer.as_raw_fd(), true, true),
    ] {
        let found = crate::pipe_id(fd);
        assert_eq!((found.is_some(), found == Some(id)), (is_pipe, same), "{name}");
    }
}
