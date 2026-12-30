pub(crate) fn saved_work(listings_saved: usize, ran: &[cjin_report::Ran]) -> bool {
    listings_saved > 0 || ran.iter().any(|run| {
        run.staged_run.is_none() && !run.result_id.is_empty() && run.outcome != "skipped"
    })
}
