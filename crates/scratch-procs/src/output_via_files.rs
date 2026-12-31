use std::io::{self, Read, Seek};
use std::process::{Command, Output, Stdio};

pub fn output_via_files(command: &mut Command) -> io::Result<Output> {
    let mut out = tempfile::tempfile()?;
    let mut err = tempfile::tempfile()?;
    let status = command
        .stdin(Stdio::null())
        .stdout(out.try_clone()?)
        .stderr(err.try_clone()?)
        .spawn()?
        .wait()?;
    let [mut stdout, mut stderr] = [Vec::new(), Vec::new()];
    for (file, bytes) in [(&mut out, &mut stdout), (&mut err, &mut stderr)] {
        file.rewind()?;
        file.read_to_end(bytes)?;
    }
    Ok(Output { status, stdout, stderr })
}
