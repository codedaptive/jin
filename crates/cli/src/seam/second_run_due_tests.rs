use super::second_run_due::second_run_due;
use procio::{Unseen, UnseenWhy};
use receipts::Verdict as R;

const COMPILED: &str = "   Compiling core v0.1.0 (/tmp/x)\n    Finished `test` profile\n";

// (case, runner, log, verdict, unseen, expected)
type Row<'a> = (&'a str, Option<&'a str>, &'a str, R, Vec<Unseen>, bool);

fn unseen(program: &str, why: UnseenWhy) -> Vec<Unseen> {
    vec![Unseen { program: program.into(), why }]
}

#[test]
fn second_run_due_needs_cargo_a_compile_an_ended_run_and_a_protected_program() {
    let cc = || unseen("/usr/bin/cc", UnseenWhy::Protected);
    let cryptex = unseen("/System/Cryptexes/App/usr/bin/cc", UnseenWhy::Protected);
    let rows: [Row; 13] = [
        ("all true", Some("cargo"), COMPILED, R::Proven, cc(), true),
        ("failed tests still due", Some("cargo"), COMPILED, R::Failed, cc(), true),
        ("cryptex cc", Some("cargo"), COMPILED, R::Proven, cryptex, true),
        ("runner pytest", Some("pytest"), COMPILED, R::Proven, cc(), false),
        ("no runner", None, COMPILED, R::Proven, cc(), false),
        ("no compile line", Some("cargo"), "    Fresh core v0.1.0\n", R::Proven, cc(), false),
        ("hung", Some("cargo"), COMPILED, R::Hung, cc(), false),
        ("broken", Some("cargo"), COMPILED, R::Broken, cc(), false),
        ("not available", Some("cargo"), COMPILED, R::NotAvailable, cc(), false),
        ("nothing unseen", Some("cargo"), COMPILED, R::Proven, vec![], false),
        ("hardened elsewhere", Some("cargo"), COMPILED, R::Proven, unseen("/opt/tool", UnseenWhy::Protected), false),
        ("not protected", Some("cargo"), COMPILED, R::Proven, unseen("/usr/bin/cc", UnseenWhy::TraceForbidden), false),
        ("binx not protected", Some("cargo"), COMPILED, R::Proven, unseen("/binx/cc", UnseenWhy::Protected), false),
    ];
    for (case, runner, log, verdict, unseen, expected) in rows {
        assert_eq!(second_run_due(runner, log, verdict, &unseen), expected, "{case}");
    }
}
