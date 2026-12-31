// codechi:test zut
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use crate::trace::macos::report_record::ReportRecord;
use crate::trace::macos::traced_result::traced_result;
use crate::unseen::Unseen;
use crate::unseen_why::UnseenWhy;

fn start(ppid: u32) -> ReportRecord {
    ReportRecord::Start { ppid, exe: PathBuf::from("/w/exe") }
}

fn read(base: &str, path: &str) -> ReportRecord {
    ReportRecord::Read { base: PathBuf::from(base), path: PathBuf::from(path), kind: crate::ReadKind::Open }
}

fn exec(pid: u32, program: &str, base: &str) -> ReportRecord {
    ReportRecord::Exec { pid, program: PathBuf::from(program), base: PathBuf::from(base) }
}

fn expected(programs: &[&str]) -> Vec<Unseen> {
    programs.iter().map(|program| Unseen {
        program: PathBuf::from(program),
        why: match *program {
            "/bin/sh" | "/usr/bin/env" => UnseenWhy::Protected,
            "/opt/absent" => UnseenWhy::NotInjected,
            _ => UnseenWhy::ReadLost,
        },
    }).collect()
}

#[test]
fn traced_result_collects_reads_and_names_each_program_not_seen() {
    let parent = 100;
    for (name, root, reports, read_expected, unseen_expected) in [
        (
            "reads resolved; the root seen through its start",
            Some("/w/tool"),
            vec![(200, vec![start(100), read("/w", "a.txt"), read("", "/etc/hosts"), read("/w", "./d/./b")])],
            vec!["/etc/hosts", "/w/a.txt", "/w/d/b"],
            vec![],
        ),
        ("a run that never started names nothing", None, vec![], vec![], vec![]),
        ("a protected root", Some("/bin/sh"), vec![], vec![], vec!["/bin/sh"]),
        ("a protected root with a start", Some("/bin/sh"), vec![(200, vec![start(100)])], vec![], vec!["/bin/sh"]),
        ("a root with no start from the parent", Some("/w/tool"), vec![(200, vec![start(7)])], vec![], vec!["/w/tool"]),
        ("a protected spawn", Some("/w/tool"), vec![(200, vec![start(100), exec(201, "/bin/sh", "")])], vec![], vec!["/bin/sh"]),
        (
            "a spawn whose file starts",
            Some("/w/tool"),
            vec![(200, vec![start(100), exec(201, "tool", "/w")]), (201, vec![start(200)])],
            vec![],
            vec![],
        ),
        (
            "a late child start after NoStart still contributes its reads",
            Some("/w/tool"),
            vec![
                (200, vec![start(100), exec(201, "/opt/absent", ""), ReportRecord::NoStart(201)]),
                (201, vec![start(200), read("", "/f")]),
            ],
            vec!["/f"],
            vec![],
        ),
        (
            "spawn with a missing start and no child report",
            Some("/w/tool"),
            vec![(200, vec![start(100), exec(201, "/opt/absent", ""), ReportRecord::NoStart(201)])],
            vec![],
            vec!["/opt/absent"],
        ),
        (
            "an argument read does not replace the execve start",
            Some("/w/tool"),
            vec![(200, vec![start(100), exec(200, "/opt/hard", ""), read("", "/arg")])],
            vec!["/arg"],
            vec!["/opt/hard"],
        ),
        ("a spawn with no file", Some("/w/tool"), vec![(200, vec![start(100), exec(201, "/opt/hard", "")])], vec![], vec!["/opt/hard"]),
        (
            "a relative spawn named resolved",
            Some("/w/tool"),
            vec![(200, vec![start(100), exec(201, "./bin/hard", "/w")]), (201, vec![read("", "/f")])],
            vec!["/f"],
            vec!["/w/bin/hard"],
        ),
        (
            "an execve followed by a start, reads between",
            Some("/w/tool"),
            vec![(200, vec![start(100), exec(200, "/w/next", ""), read("", "/f"), start(100)])],
            vec!["/f"],
            vec![],
        ),
        (
            "a failed execve names nothing",
            Some("/w/tool"),
            vec![(200, vec![start(100), exec(200, "/w/missing", ""), ReportRecord::ExecFailed])],
            vec![],
            vec![],
        ),
        ("an execve at the end of the file", Some("/w/tool"), vec![(200, vec![start(100), exec(200, "/opt/hard", "")])], vec![], vec!["/opt/hard"]),
        (
            "a proxy and cargo exec in place before rustdoc reads",
            Some("/w/tool"),
            vec![(200, vec![
                start(100), exec(200, "/opt/cargo", ""), start(100),
                exec(200, "/opt/rustdoc", ""), start(100), read("/w", "doc.rs"),
            ])],
            vec!["/w/doc.rs"],
            vec![],
        ),
        (
            "an execve followed by another exec",
            Some("/w/tool"),
            vec![(200, vec![start(100), exec(200, "/opt/hard", ""), exec(200, "/w/next", ""), start(100)])],
            vec![],
            vec!["/opt/hard"],
        ),
        (
            "a protected execve even when a start follows",
            Some("/w/tool"),
            vec![(200, vec![start(100), exec(200, "/bin/sh", ""), start(100)])],
            vec![],
            vec!["/bin/sh"],
        ),
        (
            "each program once, root first, in the order found",
            Some("/bin/sh"),
            vec![
                (300, vec![start(1), exec(301, "/bin/sh", ""), exec(302, "/usr/bin/env", "")]),
                (400, vec![start(1), exec(401, "/usr/bin/env", ""), exec(402, "/bin/sh", "")]),
            ],
            vec![],
            vec!["/bin/sh", "/usr/bin/env"],
        ),
    ] {
        let read_expected: BTreeSet<PathBuf> = read_expected.into_iter().map(PathBuf::from).collect();
        let (read, kinds, unseen) = traced_result(&reports, parent, root.map(Path::new));
        assert!(kinds.values().all(|k| *k == crate::ReadKind::Open), "{name}");
        assert_eq!((read, unseen), (read_expected, expected(&unseen_expected)), "{name}");
    }
}
