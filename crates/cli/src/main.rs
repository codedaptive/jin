//! tn: Tensile's command.
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    // When the working folder cannot be read, tn still answers, for ".".
    let folder = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    // An empty HOME names no folder; treated as no HOME, so nothing is read or logged relative to here.
    let home = std::env::var_os("HOME").filter(|h| !h.is_empty()).map(PathBuf::from);
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let mut stdout = std::io::stdout().lock();
    let mut stderr = std::io::stderr().lock();
    std::process::exit(i32::from(cli::run_main(
        &args,
        &cli::seam::Wired,
        &folder,
        home.as_deref(),
        now,
        &mut stdout,
        &mut stderr,
    )))
}
