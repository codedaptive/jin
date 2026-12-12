use super::choose_targets;
use crate::args::InstallArgs;
use crate::install::Harness;

const BOTH: [Harness; 2] = [Harness::Claude, Harness::Grok];

fn never(_: &[Harness]) -> Vec<Harness> {
    panic!("the picker must not be asked")
}

#[test]
fn targets_yes_and_no_terminal_without_the_picker() {
    let named = InstallArgs {
        targets: Some(vec![Harness::Grok, Harness::Codex, Harness::Claude, Harness::Grok]),
        ..Default::default()
    };
    let yes = InstallArgs { yes: true, ..Default::default() };
    type Row<'a> = (&'a InstallArgs, &'a [Harness], bool, Vec<Harness>, Vec<&'a str>);
    let rows: [Row; 4] = [
        (
            &named,
            &BOTH,
            true,
            vec![Harness::Grok, Harness::Claude],
            vec!["codex not found (no .codex folder in HOME); not wired"],
        ),
        (&yes, &BOTH, true, BOTH.to_vec(), vec![]),
        (
            &InstallArgs::default(),
            &BOTH,
            false,
            vec![],
            vec!["no terminal to ask which harnesses to wire, so none was; to wire them, run ccjin install \
                  --target claude,grok -y"],
        ),
        (
            &InstallArgs::default(),
            &[],
            true,
            vec![],
            vec!["no harness found (looked for .claude, .codex, .grok in HOME); no skill wired"],
        ),
    ];
    for (args, detected, interactive, chosen, notes) in rows {
        let notes: Vec<String> = notes.into_iter().map(String::from).collect();
        assert_eq!(choose_targets(args, detected, interactive, &mut never), (chosen, notes), "{args:?}");
    }
}

#[test]
fn at_a_terminal_the_picker_gets_the_detected_list_and_its_answer_is_used() {
    let mut asked = Vec::new();
    let mut pick = |choices: &[Harness]| {
        asked.push(choices.to_vec());
        vec![Harness::Grok]
    };
    assert_eq!(choose_targets(&InstallArgs::default(), &BOTH, true, &mut pick), (vec![Harness::Grok], vec![]));
    assert_eq!(asked, vec![BOTH.to_vec()]);
}
