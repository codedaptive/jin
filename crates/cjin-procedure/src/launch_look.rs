pub(crate) fn launch_look(
    permit: &dyn cjin_runner::Permit,
    launch: &cjin_launch::Launch,
    to_run: &[(cjin_cases::TestCase, Vec<String>)],
) -> bool {
    if permit.first_granted().is_none() {
        permit.fits(&[])
    } else {
        launch.file_runs(to_run).iter().any(|run| permit.fits(run))
    }
}
