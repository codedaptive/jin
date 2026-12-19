pub(crate) fn git_fault(args: &[&str], reason: &str) -> String {
    format!("4:git {}: {reason}; tool fault: git; slower path: the same command once git answers", args.join(" "))
}
