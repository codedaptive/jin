pub(crate) fn this_machine(host: &str) -> String {
    receipts::machine_label(None, host)
}
