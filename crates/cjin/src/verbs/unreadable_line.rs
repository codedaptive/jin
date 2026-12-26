pub(crate) fn unreadable_line(file: &str) -> String {
    format!("{file} is unreadable (a FIFO, a socket or a device, a folder, or a file Jin may not read), so Jin cannot tell \
        whether it declares a level, and it runs as an undeclared test file.")
}
