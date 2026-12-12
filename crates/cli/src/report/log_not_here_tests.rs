use super::log_not_here;

#[test]
fn log_not_here_names_the_receipt_and_where_the_log_stays() {
    assert_eq!(
        log_not_here("5c0e7a91d2b34f68"),
        "the log of receipt 5c0e7a91d2b34f68 is not on this machine: a log stays in the store of the machine that ran the check"
    );
}
