use std::io;
use std::process::Child;

pub(crate) enum TracedStart {
    Traced(Child),
    Forbidden(Child),
    Unread(Child, io::Error),
}
