use std::io;

pub(super) fn traced_by(status: io::Result<(String, Vec<u8>)>) -> Option<bool> {
    let (tid, bytes) = status.ok()?;
    Some(
        String::from_utf8_lossy(&bytes)
            .lines()
            .find_map(|line| line.strip_prefix("TracerPid:"))
            .is_some_and(|tracer| tracer.trim() == tid),
    )
}
