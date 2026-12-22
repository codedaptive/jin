// codechi:test zut
#[test]
fn pipe_inode_reads_only_pipe_links() {
    for (link, expected) in [
        ("pipe:[123]", Some(123)),
        ("socket:[5]", None),
        ("/dev/null", None),
        ("pipe:[]", None),
        ("pipe:[x]", None),
    ] {
        assert_eq!(super::pipe_inode::pipe_inode(link), expected, "{link}");
    }
}
