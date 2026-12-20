use super::{filter_arguments::filter_arguments, report_record::ReportRecord::*};
use crate::{ReadKind, Unseen, UnseenWhy};

#[test]
fn only_images_created_by_rustdoc_keep_their_reads() {
    let test = "/tmp/rdt/AB/rust_out";
    let rustdoc = "/tools/rustdoc";
    for (parent, middle, image, created, keep, named) in [
        ("/target/test", None, "/tools/python3", None, false, None),
        (rustdoc, None, test, Some("AB"), true, None),
        (rustdoc, None, test, Some("AB/rust_out"), true, None),
        (rustdoc, None, test, None, false, Some(test)),
        (rustdoc, None, test, Some("A"), false, Some(test)),
        (rustdoc, Some(("/tools/runtool", false)), test, None, false, Some(test)),
        (rustdoc, Some(("/tools/cc", true)), test, None, false, Some("/tools/cc")),
        (rustdoc, Some(("/usr/bin/cc", false)), test, None, false, None),
    ] {
        let mut caller = vec![Start { ppid: 1, exe: parent.into() }];
        if let Some(folder) = created {
            caller.push(Read { base: "/tmp/rdt".into(), path: folder.into(), kind: ReadKind::Create });
        }
        caller.push(Read { base: "/repo".into(), path: "argument".into(), kind: ReadKind::Open });
        let mut between = Vec::new();
        let (child_pid, child_ppid) = match middle {
            Some((tool, arguments_only)) => {
                caller.push(Exec { pid: 3, program: tool.into(), base: "".into() });
                between.push(Start { ppid: 2, exe: tool.into() });
                if arguments_only {
                    between.push(ArgumentsOnly);
                }
                between.push(Exec { pid: 4, program: image.into(), base: "".into() });
                (4, 3)
            }
            None => {
                caller.push(Exec { pid: 3, program: image.into(), base: "".into() });
                (3, 2)
            }
        };
        let mut child = vec![Start { ppid: child_ppid, exe: image.into() }, ArgumentsOnly];
        let mut expected = child.clone();
        child.extend([
            Read { base: "".into(), path: "/repo/one/data.txt".into(), kind: ReadKind::Open },
            Named { thread: "test".into(), base: "/repo".into(), path: "one/data.txt".into() },
            Read { base: "/tmp".into(), path: "other".into(), kind: ReadKind::Create },
        ]);
        if keep {
            expected = child.clone();
        }
        let mut reports = vec![(2, caller.clone())];
        let mut wanted = vec![(2, caller)];
        if middle.is_some() {
            reports.push((3, between.clone()));
            wanted.push((3, between));
        }
        reports.push((child_pid, child));
        wanted.push((child_pid, expected));
        let unseen = filter_arguments(&mut reports);
        assert_eq!(reports, wanted, "{middle:?} {image} {created:?}");
        let faults: Vec<Unseen> =
            named.into_iter().map(|program| Unseen { program: program.into(), why: UnseenWhy::OriginUnknown }).collect();
        assert_eq!(unseen, faults, "{middle:?} {image} {created:?}");
    }
}
