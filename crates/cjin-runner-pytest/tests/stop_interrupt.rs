// codechi:test zit
use std::process::Command;

#[test]
fn interrupt_selects_the_platform_signal() {
    let python = if cfg!(target_os = "macos") { "/opt/homebrew/bin/python3" } else { "python3" };
    let script = format!(
        "{}\n{}\n{}",
        include_str!("../src/writer.py"),
        include_str!("../src/stop.py"),
        r#"
import sys
sys.stdout.reconfigure(newline="\r\n" if sys.argv[2] == "crlf" else None)
calls = []
pid = os.getpid()
os.kill = lambda pid, sig: calls.append(f"kill {pid} {int(sig)}")
signal.raise_signal = lambda sig: calls.append(f"raise {int(sig)}")
os.name = sys.argv[1]
interrupt()
print(pid)
print("\n".join(calls))
"#,
    );

    for newline in ["native", "crlf"] {
        for (name, expected) in [("nt", "raise 2"), ("posix", "kill {pid} 2")] {
            let output = Command::new(python).args(["-c", &script, name, newline]).output().unwrap();
            assert!(output.status.success(), "{name}/{newline}: {}", String::from_utf8_lossy(&output.stderr));
            let stdout = String::from_utf8(output.stdout).unwrap().replace("\r\n", "\n");
            let (pid, calls) = stdout.split_once('\n').unwrap();
            assert!(pid.parse::<u32>().unwrap_or_else(|error| panic!("{name}/{newline}: {error}")) > 0,
                "{name}/{newline}: invalid pid {pid}");
            assert_eq!(calls, format!("{}\n", expected.replace("{pid}", pid)), "{name}/{newline}");
        }
    }
}

#[test]
fn a_told_marker_on_nt_ends_the_run_early() {
    let python = if cfg!(target_os = "macos") { "/opt/homebrew/bin/python3" } else { "python3" };
    let script = format!(
        "{}\n{}\n{}",
        include_str!("../src/writer.py"),
        include_str!("../src/stop.py"),
        r#"
import sys, tempfile, time
sys.stdout.reconfigure(newline="\r\n" if sys.argv[1] == "crlf" else None)
directory = tempfile.TemporaryDirectory()
destination = os.path.join(directory.name, "scans")
active = None
calls = []
interrupt = lambda: calls.append("interrupt")
os.name = "nt"
open(destination + ".told", "w").close()
watch_limits("none,60")
for _ in range(400):
    if os.path.exists(destination + ".stop") and calls:
        break
    time.sleep(0.025)
print(open(destination + ".stop").read())
print(",".join(calls))
"#,
    );
    for newline in ["native", "crlf"] {
        let output = Command::new(python).args(["-c", &script, newline]).output().unwrap();
        assert!(output.status.success(), "{newline}: {}", String::from_utf8_lossy(&output.stderr));
        assert_eq!(String::from_utf8(output.stdout).unwrap().replace("\r\n", "\n"), "early\ninterrupt\n", "{newline}");
    }
}
