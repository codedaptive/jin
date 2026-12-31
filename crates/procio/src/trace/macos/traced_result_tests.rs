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
    ReportRecord::Read { path: Path::new(base).join(path), kind: crate::ReadKind::Open, unresolved: false }
}

fn exec(pid: u32, program: &str, base: &str) -> ReportRecord {
    ReportRecord::Exec { pid, program: Path::new(base).join(program) }
}

fn tool(pid: u32, original: &str) -> ReportRecord {
    ReportRecord::Tool { pid, original: PathBuf::from(original), copy: Ok(PathBuf::from("/t/.hardened/h/copy")) }
}

fn expected(programs: &[&str]) -> Vec<Unseen> {
    programs.iter().map(|program| Unseen {
        program: PathBuf::from(program),
        why: match *program {
            "/bin/sh" | "/usr/bin/env" | "/usr/bin/sandbox-exec" => UnseenWhy::Protected,
            _ => UnseenWhy::ReadLost,
        },
    }).collect()
}

#[test]
fn traced_result_collects_reads_and_names_each_program_not_seen() {
    let parent = 100;
    for (program, copy, reason) in [
        ("/bin/sh", Err("cannot start traced copy: Operation not permitted (os error 1)"), "cannot start traced copy: Operation not permitted (os error 1)"),
        ("/opt/tool", Err("cannot prepare traced copy: No space left on device (os error 28)"), "cannot prepare traced copy: No space left on device (os error 28)"),
        ("/opt/tool", Ok("/t/.hardened/h/copy"), "the signed copy did not load the tracer"),
    ] {
        let record = ReportRecord::Tool { pid: 201, original: program.into(), copy: copy.map(PathBuf::from).map_err(String::from) };
        let (.., unseen) = traced_result(&[(200, vec![start(parent), record])], parent, Some(Path::new("/w/tool")));
        assert_eq!(unseen, vec![Unseen { program: program.into(), why: UnseenWhy::TracerCannotStart(Some(reason.into())) }], "{program}: {reason}");
    }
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
        ("a spawn with no file", Some("/w/tool"), vec![(200, vec![start(100), exec(201, "/opt/hard", "")])], vec![], vec!["/opt/hard"]),
        (
            "a missed spawn under /usr/local is lost, not protected",
            Some("/w/tool"),
            vec![(200, vec![start(100), exec(201, "/usr/local/bin/tool", "")])],
            vec![],
            vec!["/usr/local/bin/tool"],
        ),
        ("a root under /usr/local with no start is lost", Some("/usr/local/bin/tool"), vec![(200, vec![start(7)])], vec![], vec!["/usr/local/bin/tool"]),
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
            "a remove and rename between exec and start are neither reads nor launches",
            Some("/w/tool"),
            vec![(200, vec![
                start(100), exec(200, "/w/next", ""),
                ReportRecord::Remove { path: "/w/gone".into(), unresolved: false },
                ReportRecord::Rename {
                    from: "/w/before".into(), to: "/w/after".into(), unresolved_from: false, unresolved_to: false,
                },
                start(100),
            ])],
            vec![],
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
        (
            "SwiftPM's manifests, lost inside sandbox-exec, name the sandbox once",
            Some("/w/tool"),
            vec![
                (200, vec![start(100), tool(201, "/usr/bin/sandbox-exec"), tool(202, "/usr/bin/sandbox-exec")]),
                (201, vec![start(200), exec(201, "/tmp/T1/core-manifest", "")]),
                (202, vec![start(200), exec(202, "/tmp/T2/app-manifest", "")]),
            ],
            vec![],
            vec!["/usr/bin/sandbox-exec"],
        ),
        (
            "a program lost under another tool copy is still lost",
            Some("/w/tool"),
            vec![
                (200, vec![start(100), tool(201, "/usr/bin/xcrun")]),
                (201, vec![start(200), exec(201, "/tmp/T1/core-manifest", "")]),
            ],
            vec![],
            vec!["/tmp/T1/core-manifest"],
        ),
        (
            "beside a sandbox, a program lost elsewhere is still lost",
            Some("/w/tool"),
            vec![
                (200, vec![start(100), tool(201, "/usr/bin/sandbox-exec"), exec(203, "/tmp/T3/unrelated", "")]),
                (201, vec![start(200), exec(201, "/tmp/T1/core-manifest", "")]),
                (300, vec![start(100), exec(300, "/tmp/T4/other", "")]),
            ],
            vec![],
            vec!["/tmp/T3/unrelated", "/usr/bin/sandbox-exec", "/tmp/T4/other"],
        ),
    ] {
        let read_expected: BTreeSet<PathBuf> = read_expected.into_iter().map(PathBuf::from).collect();
        let (read, kinds, unresolved, unseen) = traced_result(&reports, parent, root.map(Path::new));
        assert!(unresolved.is_empty(), "{name}");
        assert!(kinds.values().all(|k| *k == crate::ReadKind::Open), "{name}");
        assert_eq!((read, unseen), (read_expected, expected(&unseen_expected)), "{name}");
    }
}

#[test]
fn unresolved_reads_keep_the_strongest_kind_without_hiding_a_lost_launch() {
    let path = PathBuf::from("/w/loop/child");
    let reports = [
        (200, vec![start(100), ReportRecord::Read { path: path.clone(), kind: crate::ReadKind::Write, unresolved: true }]),
        (201, vec![start(100), read("/w", "loop/child"), read("/w", "safe"), exec(202, "/opt/lost", "")]),
    ];
    let (read, kinds, unresolved, unseen) = traced_result(&reports, 100, Some(Path::new("/w/tool")));
    assert_eq!(unresolved, BTreeSet::from([path.clone()]));
    assert!(unresolved.is_subset(&read));
    assert_eq!(kinds.get(&path), Some(&crate::ReadKind::Write));
    assert_eq!(unseen, expected(&["/opt/lost"]));
}
