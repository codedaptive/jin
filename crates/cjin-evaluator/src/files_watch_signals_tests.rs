use super::signals;
use cjin_rows::WatchSignal;
use notify::event::{AccessKind, CreateKind, DataChange, Flag, ModifyKind, RemoveKind, RenameMode};
use notify::{Event, EventKind};
use std::path::{Path, PathBuf};
use std::time::Instant;

#[test]
fn loss_covers_the_watch_from_start_for_errors_and_relevant_rescans() {
    let since = Instant::now();
    let roots = [PathBuf::from("/repo"), PathBuf::from("/outside")];
    let rescan = Event::new(EventKind::Other).set_flag(Flag::Rescan);
    let lost = vec![WatchSignal::Lost { since, folder: None }];
    for (event, expected) in [
        (Err(notify::Error::generic("overflow")), lost.clone()),
        (Ok(rescan.clone()), lost.clone()),
        (Ok(rescan.clone().add_path(roots[0].clone())), lost.clone()),
        (Ok(rescan.clone().add_path("/elsewhere".into()).add_path(roots[1].clone())), lost),
        (Ok(rescan.add_path("/elsewhere".into())), vec![]),
    ] {
        assert_eq!(signals(event, since, &roots, &Default::default()), expected);
    }
}

#[test]
fn paths_keep_their_order_repetitions_and_original_spelling() {
    let since = Instant::now();
    let first = Path::new("/repo/a");
    let second = Path::new("/outside/b");
    for (kind, expected) in [
        (EventKind::Access(AccessKind::Any), vec![]),
        (EventKind::Modify(ModifyKind::Data(DataChange::Any)), vec![
            WatchSignal::Written(first.into()), WatchSignal::Written(second.into()), WatchSignal::Written(first.into()),
        ]),
        (EventKind::Modify(ModifyKind::Name(RenameMode::Both)), vec![
            WatchSignal::Named(first.into()), WatchSignal::Named(second.into()), WatchSignal::Named(first.into()),
        ]),
    ] {
        let event = Event::new(kind).add_path(first.into()).add_path("/unwatched".into())
            .add_path(second.into()).add_path(first.into());
        assert_eq!(signals(Ok(event), since, &["/repo".into(), "/outside".into()], &Default::default()), expected);
    }
}

#[test]
fn a_transient_tracked_name_survives_both_sides_without_a_mark() {
    let since = Instant::now();
    let roots = [PathBuf::from("/repo")];
    let tracked = ["target/input".to_owned()].into();
    for kind in [EventKind::Create(CreateKind::Any), EventKind::Remove(RemoveKind::Any)] {
        let event = Event::new(kind).add_path("/repo/target/input".into()).add_path("/repo/target/build".into());
        assert_eq!(signals(Ok(event), since, &roots, &tracked), vec![WatchSignal::Named("/repo/target/input".into())]);
    }
}
