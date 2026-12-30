// codechi:test zit
mod stand_ins;
use stand_ins::{ran, Repo};

macro_rules! manifest_cases {
    ($( $name:ident: ($edit:literal, $answer:expr, $listing:literal, $picked:literal, $unusable:literal, $failed:literal) ),+ $(,)?) => {
        $(
            #[test]
            fn $name() {
                let mut repo = Repo::new();
                let test = "rs:a/unit/a::one_tests::works";
                let file = "a/Cargo.toml";
                repo.outcomes.insert(test.into(), "pass".into());
                repo.inline.insert(test.into(), "a/one_tests.rs".into());
                repo.declared.push(("a/one_tests.rs".into(), "zut".into()));
                repo.states.insert("a/one_tests.rs".into(), "1".into());
                repo.base.insert("a/one_tests.rs".into(), "1".into());
                repo.states.insert(file.into(), "1".into());
                repo.base.insert(file.into(), "1".into());
                repo.listing_rows = $listing;
                let (first, proved) = repo.prove("zut", Some("a"), false, true);
                proved.unwrap();
                assert!(ran(&first).contains(&test.to_string()), "{}", first.text());
                if $unusable {
                    repo.newest_unusable.push(test.into());
                }
                if let Some(answer) = $answer {
                    repo.answers.insert((test.into(), file.into()), Some(answer));
                }
                if $edit {
                    repo.edit(file, "2");
                }
                if $failed {
                    repo.states.insert("a/one_tests.rs".into(), "2".into());
                    repo.base.insert("a/one_tests.rs".into(), "2".into());
                    cjin_store::Inventories::save_failed_inventory(
                        &repo.store, "rs:a", "failed", &[cjin_rows::Row::new(cjin_rows::WT, file, "2")], "1:collection failed",
                    ).unwrap();
                }
                let (report, proved) = repo.prove("zut", Some("a"), false, false);
                if $failed {
                    assert!(stand_ins::failed(proved).contains("collection failed"), "{}", report.text());
                } else {
                    proved.unwrap();
                    assert_eq!(ran(&report).contains(&test.to_string()), $picked, "{}", report.text());
                }
                if $picked && !$failed {
                    let reason = match $answer {
                        Some(true) => "its stored result was recorded before its runner read a/Cargo.toml, which changed",
                        None => "Jin cannot tell whether its stored result read a/Cargo.toml, which changed",
                        Some(false) => "",
                    };
                    assert!(report.ran.iter().any(|run| run.case.id == test && run.why.iter().any(|why|
                        why == reason
                    )), "{}", report.text());
                }
            }
        )+
    };
}

manifest_cases! {
    old_result_manifest_edit_picks: (true, Some(true), true, true, false, false),
    old_result_manifest_edit_picks_when_listing_rows_absent: (true, Some(true), false, true, false, false),
    old_result_no_manifest_edit_not_picked: (false, Some(true), true, false, false, false),
    no_build_record_picks: (true, None::<bool>, true, true, false, false),
    not_built_from_not_picked: (true, Some(false), true, false, false, false),
    unusable_result_manifest_edit_picks_unknown: (true, None::<bool>, true, true, true, false),
    unusable_result_manifest_edit_picks_built: (true, Some(true), true, true, true, false),
    old_result_manifest_edit_picks_when_current_listing_failed: (true, Some(true), true, true, false, true),
}

macro_rules! manifest_without_result_cases {
    ($( $name:ident: ($answer:expr, $saved:literal) ),+ $(,)?) => {
        $(
            #[test]
            fn $name() {
                let mut repo = Repo::new();
                let test = "rs:a/unit/a::one_tests::works";
                let file = "a/Cargo.toml";
                repo.outcomes.insert(test.into(), "pass".into());
                repo.inline.insert(test.into(), "a/one_tests.rs".into());
                repo.declared.push(("a/one_tests.rs".into(), "zut".into()));
                repo.states.insert("a/one_tests.rs".into(), "1".into());
                repo.base.insert("a/one_tests.rs".into(), "1".into());
                repo.states.insert(file.into(), "1".into());
                repo.base.insert(file.into(), "1".into());
                repo.listing_rows = true;
                cjin_store::Inventories::save_inventory_needing(&repo.store, "rs:a", "listed", &[],
                    &[test.into()], &[], None, &[(test.into(), repo.inline[test].clone())]).unwrap();
                if $saved {
                    cjin_store::Observations::save_runs(&repo.store, &[cjin_store::SavedRun {
                        test, key: "old-key", rows: &[], duration_ms: Some(1), platform: "",
                        outcome: "pass", reason: None, output: "", caller: "", group: None,
                    }], &[]).unwrap();
                }
                repo.answers.insert((test.into(), file.into()), $answer);
                repo.edit(file, "2");
                let (report, proved) = repo.prove("zut", Some("a"), false, false);
                proved.unwrap();
                assert!(!report.ran.iter().any(|run| run.why.iter().any(|why|
                    why.contains("recorded before its runner read")
                        || why.contains("Jin cannot tell whether its stored result read")
                )), "{}", report.text());
            }
        )+
    };
}

manifest_without_result_cases! {
    no_stored_result_manifest_edit_with_no_build_answer: (None::<bool>, false),
    no_stored_result_manifest_edit_with_build_answer: (Some(true), false),
    non_evidence_result_manifest_edit_not_picked: (None::<bool>, true),
}

macro_rules! listing_members_cases {
    ($( $name:ident: ($real:literal, $file:literal, $answer:expr, $picked:literal, $reason:literal) ),+ $(,)?) => {
        $(
            #[test]
            fn $name() {
                let mut repo = Repo::new();
                let test = "rs:a/unit/a::one_tests::works";
                repo.outcomes.insert(test.into(), "pass".into());
                repo.inline.insert(test.into(), "a/one_tests.rs".into());
                repo.declared.push(("a/one_tests.rs".into(), "zut".into()));
                repo.states.insert("a/one_tests.rs".into(), "1".into());
                repo.base.insert("a/one_tests.rs".into(), "1".into());
                repo.listing_rows = true;
                if $real {
                    repo.states.insert("a".into(), "before".into());
                    repo.base.insert("a".into(), "before".into());
                    repo.built_lists.insert(test.into(), vec!["a".into()]);
                    let (first, proved) = repo.prove("zut", Some("a"), false, true);
                    proved.unwrap();
                    assert!(ran(&first).contains(&test.to_string()), "{}", first.text());
                    repo.states.remove("a");
                    repo.base.remove("a");
                } else {
                    cjin_store::Inventories::save_inventory_needing(&repo.store, "rs:a", "listed", &[],
                        &[test.into()], &[], None, &[(test.into(), repo.inline[test].clone())]).unwrap();
                    let members = [cjin_rows::Row::new(cjin_rows::LIST, "a", "before")];
                    let group = cjin_rows::group_row(&format!("build:{test}"), &members);
                    cjin_store::Observations::save_runs(&repo.store, &[cjin_store::SavedRun {
                        test, key: "old-key", rows: std::slice::from_ref(&group), duration_ms: Some(1), platform: "",
                        outcome: "pass", reason: None, output: "", caller: "", group: Some((&group.name, &group.hash, &members)),
                    }], &[]).unwrap();
                }
                repo.answers.insert((test.into(), $file.into()), $answer);
                repo.edit($file, "1");
                let (report, proved) = repo.prove("zut", Some("a"), false, false);
                proved.unwrap();
                assert_eq!(ran(&report).contains(&test.to_string()), $picked, "{}", report.text());
                assert_eq!(report.ran.iter().any(|run| run.case.id == test && run.why.iter().any(|why|
                    if $picked { why == $reason } else { why.starts_with("it is built from the files of ") }
                )), $picked, "{}", report.text());
            }
        )+
    };
}

listing_members_cases! {
    non_evidence_listing_unknown_not_picked: (false, "a/added.rs", None, false, "it is built from the files of a, and 1 changed file lies under it"),
    evidence_listing_unknown_picked: (true, "a/added.rs", None, true, "it is built from the files of a, and 1 changed file lies under it"),
    new_nested_manifest_built_picked: (true, "a/sub/Cargo.toml", Some(true), true, "it is built from the files of a, and 1 changed file lies under it"),
}

#[test]
fn current_chain_manifest_result_holds() {
    let mut repo = Repo::new();
    let test = "rs:a/unit/a::one_tests::works";
    let file = "a/Cargo.toml";
    repo.outcomes.insert(test.into(), "pass".into());
    repo.inline.insert(test.into(), "a/one_tests.rs".into());
    repo.declared.push(("a/one_tests.rs".into(), "zut".into()));
    for path in ["a/one_tests.rs", file] {
        repo.states.insert(path.into(), "1".into());
        repo.base.insert(path.into(), "1".into());
    }
    repo.listing_rows = true;
    let (first, proved) = repo.prove("zut", Some("a"), false, true);
    proved.unwrap();
    assert!(ran(&first).contains(&test.to_string()), "{}", first.text());
    repo.answers.insert((test.into(), file.into()), Some(true));
    repo.edit(file, "2");
    repo.refuse = Some("held".into());
    let (second, _) = repo.prove("zut", Some("a"), false, false);
    assert!(second.ran.iter().any(|run| run.case.id == test && run.why.iter().any(|why|
        why == "its stored result was recorded before its runner read a/Cargo.toml, which changed"
    )), "{}", second.text());
    repo.refuse = None;
    let (third, proved) = repo.prove("zut", Some("a"), false, false);
    proved.unwrap();
    assert!(!ran(&third).contains(&test.to_string()), "{}", third.text());
    assert!(third.answered.iter().any(|(case, answer)| case.id == test && answer.outcome == "pass"), "{}", third.text());
}

macro_rules! manifest_chain_cases {
    ($( $name:ident: ($level:literal, $zone:expr, [$($file:literal),+], $answer:expr, $picked:literal) ),+ $(,)?) => {
        $(
            #[test]
            fn $name() {
                let mut repo = Repo::new();
                let test = "rs:a/unit/a::one_tests::works";
                repo.outcomes.insert(test.into(), "pass".into());
                repo.inline.insert(test.into(), "a/one_tests.rs".into());
                repo.declared.push(("a/one_tests.rs".into(), $level.into()));
                repo.states.insert("a/one_tests.rs".into(), "1".into());
                repo.base.insert("a/one_tests.rs".into(), "1".into());
                $(repo.states.insert($file.into(), "1".into());
                  repo.base.insert($file.into(), "1".into());)+
                repo.listing_rows = true;
                let (first, proved) = repo.prove($level, $zone, false, true);
                proved.unwrap();
                assert!(ran(&first).contains(&test.to_string()), "{}", first.text());
                $(repo.answers.insert((test.into(), $file.into()), $answer);
                  repo.edit($file, "2");)+
                let (report, proved) = repo.prove($level, $zone, false, false);
                proved.unwrap();
                assert_eq!(ran(&report).contains(&test.to_string()), $picked, "{}", report.text());
                if $picked {
                    $(assert!(report.ran.iter().any(|run| run.case.id == test && run.why.iter().any(|why|
                        why == &format!("its stored result was recorded before its runner read {}, which changed", $file)
                    )), "{}", report.text());)+
                }
            }
        )+
    };
}

manifest_chain_cases! {
    zone_config_edit_picks: ("zut", Some("a"), ["a/.cargo/config.toml"], Some(true), true),
    root_config_edit_picks: ("rit", None, [".cargo/config.toml"], Some(true), true),
    root_manifest_edit_picks: ("rit", None, ["Cargo.toml"], Some(true), true),
    unrelated_and_nested_manifests_do_not_pick: ("rit", None, ["b/Cargo.toml", "a/sub/Cargo.toml"], Some(true), false),
    unrelated_and_nested_manifests_without_build_answer_do_not_pick: ("rit", None, ["b/Cargo.toml", "a/sub/Cargo.toml"], None, false),
}

#[test]
fn manifest_answers_are_per_target_not_per_file() {
    let mut repo = Repo::new();
    let not_built = "rs:a/test/other::one_tests::aa_not_built";
    let built = "rs:a/unit/a::one_tests::works";
    let file = "a/Cargo.toml";
    for test in [not_built, built] {
        repo.outcomes.insert(test.into(), "pass".into());
        repo.inline.insert(test.into(), "a/one_tests.rs".into());
    }
    repo.declared.push(("a/one_tests.rs".into(), "zut".into()));
    for path in ["a/one_tests.rs", file] {
        repo.states.insert(path.into(), "1".into());
        repo.base.insert(path.into(), "1".into());
    }
    repo.listing_rows = true;
    let (first, proved) = repo.prove("zut", Some("a"), false, true);
    proved.unwrap();
    assert!(ran(&first).contains(&not_built.to_string()), "{}", first.text());
    assert!(ran(&first).contains(&built.to_string()), "{}", first.text());
    repo.answers.insert((not_built.into(), file.into()), Some(false));
    repo.answers.insert((built.into(), file.into()), Some(true));
    repo.edit(file, "2");
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    proved.unwrap();
    assert!(!ran(&report).contains(&not_built.to_string()), "{}", report.text());
    assert!(ran(&report).contains(&built.to_string()), "{}", report.text());
    assert!(report.ran.iter().any(|run| run.case.id == built && run.why.iter().any(|why|
        why == "its stored result was recorded before its runner read a/Cargo.toml, which changed"
    )), "{}", report.text());
}

macro_rules! unplaced_manifest_cases {
    ($( $name:ident: $answer:expr ),+ $(,)?) => {
        $(
            #[test]
            fn $name() {
                let mut repo = Repo::new();
                let test = "rs:a/unit/a::one_tests::works";
                let trigger = "rs:a/test/trigger::works";
                for (id, file) in [(test, "a/"), (trigger, "a/trigger_tests.rs")] {
                    repo.outcomes.insert(id.into(), "pass".into());
                    repo.inline.insert(id.into(), file.into());
                }
                for file in ["a/one_tests.rs", "a/trigger_tests.rs"] {
                    repo.declared.push((file.into(), "zut".into()));
                    repo.states.insert(file.into(), "1".into());
                    repo.base.insert(file.into(), "1".into());
                }
                repo.states.insert("a/Cargo.toml".into(), "1".into());
                repo.base.insert("a/Cargo.toml".into(), "1".into());
                let (first, proved) = repo.prove("zut", Some("a"), false, true);
                proved.unwrap();
                assert!(ran(&first).contains(&test.to_string()), "{}", first.text());
                repo.answers.insert((trigger.into(), "a/Cargo.toml".into()), Some(true));
                repo.answers.insert((test.into(), "a/Cargo.toml".into()), $answer);
                repo.edit("a/Cargo.toml", "2");
                repo.edit("a/one_tests.rs", "2");
                let (report, proved) = repo.prove("zut", Some("a"), false, false);
                proved.unwrap();
                assert!(report.ran.iter().any(|run| run.case.id == test && run.why.iter().any(|why|
                    why == "a file of its test target a changed or was reached; Ting could not place it in a file"
                )), "{}", report.text());
                assert!(!report.findings.iter().any(|line| line.contains("a/one_tests.rs declares level zut, but the runner lists no test in it")), "{}", report.text());
            }
        )+
    };
}

unplaced_manifest_cases! {
    unplaced_with_build_answer: Some(true),
    unplaced_without_build_answer: None,
}
