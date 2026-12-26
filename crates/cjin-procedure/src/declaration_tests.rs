// codechi:test zut
use super::{declaration, PLACE};
use std::os::unix::net::UnixListener;

#[test]
fn declaration_names_the_misplaced_line_of_a_regular_file_and_reads_nothing_from_a_socket() {
    let top = std::env::temp_dir().join(format!("declaration-{}", std::process::id()));
    std::fs::create_dir(&top).unwrap();
    let socket = UnixListener::bind(top.join("a.rs"));
    std::fs::write(top.join("b.rs"), "fn x() {}\n// codechi:test zut\n").unwrap();
    let [special, regular] = ["a.rs", "b.rs"].map(|file| declaration(&top, file, &["zut".into()]));
    std::fs::remove_dir_all(&top).unwrap();
    socket.unwrap();
    assert_eq!(
        special,
        format!(
            "a.rs declares no level. Add this line {PLACE}: // codechi:test <level>, <level> one of zut. \
             Until then it runs at every level its place allows."
        )
    );
    assert!(regular.contains("It holds codechi:test on line 2"), "{regular}");
}
