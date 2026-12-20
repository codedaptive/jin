use super::{filter_arguments::filter_arguments, report_record::ReportRecord::*};
use crate::{ReadKind, Unseen, UnseenWhy};

#[test]
fn only_images_created_by_rustdoc_keep_their_reads() {
    let test = "/tmp/rdt/AB/rust_out";
    let rustdoc = "/tools/rustdoc";
    for (parent, image, created, keep, unknown) in [
        ("/target/test", "/tools/python3", None, false, false),
        (rustdoc, test, Some("AB"), true, false),
        (rustdoc, test, Some("AB/rust_out"), true, false),
        (rustdoc, test, None, false, true),
        (rustdoc, test, Some("A"), false, true),
    ] {
        let mut caller = vec![Start { ppid: 1, exe: parent.into() }];
        if let Some(folder) = created {
            caller.push(Read { base: "/tmp/rdt".into(), path: folder.into(), kind: ReadKind::Create });
        }
        caller.push(Read { base: "/repo".into(), path: "argument".into(), kind: ReadKind::Open });
        caller.push(Exec { pid: 3, program: image.into(), base: "".into() });
        let mut child = vec![Start { ppid: 2, exe: image.into() }, ArgumentsOnly];
        let mut expected = child.clone();
        child.extend([
            Read { base: "".into(), path: "/repo/one/data.txt".into(), kind: ReadKind::Open },
            Named { thread: "test".into(), base: "/repo".into(), path: "one/data.txt".into() },
            Read { base: "/tmp".into(), path: "other".into(), kind: ReadKind::Create },
        ]);
        if keep {
            expected = child.clone();
        }
        let mut reports = [(2, caller.clone()), (3, child)];
        let unseen = filter_arguments(&mut reports);
        assert_eq!(reports, [(2, caller), (3, expected)], "{image} {created:?}");
        let fault = Unseen { program: test.into(), why: UnseenWhy::OriginUnknown };
        assert_eq!(unseen, if unknown { vec![fault] } else { vec![] }, "{image} {created:?}");
    }
}
