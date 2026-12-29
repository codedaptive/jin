// codechi:test zut
use crate::Evaluator;
use cjin_rows::{RowSource, OUT, UNREADABLE};
use std::os::unix::net::UnixListener;

#[test]
fn rows_from_reads_records_declared_outside_sockets_and_files() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let top = root.join("top");
    std::fs::create_dir(&top).unwrap();
    let socket = root.join("socket");
    let _listener = UnixListener::bind(&socket).unwrap();
    let file = root.join("file");
    std::fs::write(&file, "x").unwrap();
    let missing = root.join("missing");
    let eval = Evaluator::new(&top).with_outside(&[
        socket.to_str().unwrap().into(), file.to_str().unwrap().into(), missing.to_str().unwrap().into(),
    ], None);

    for (path, unreadable) in [(socket, true), (file, false), (missing, false)] {
        let name = path.to_str().unwrap();
        let rows = eval.rows_from_reads(&[path.clone()].into(), &Default::default(), &Default::default(), &Default::default()).rows;
        assert_eq!(rows.len(), 1, "{name}");
        assert_eq!(rows[0].kind, OUT, "{name}");
        assert_eq!(rows[0].name, name);
        assert_eq!(rows[0].hash.starts_with(UNREADABLE), unreadable, "{name}");
    }
}
