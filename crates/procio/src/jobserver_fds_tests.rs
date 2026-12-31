// codechi:test zut
mod jobserver_fds {
    use std::ffi::{c_int, OsStr};

    use crate::jobserver_fds::jobserver_fds;

    #[test]
    fn jobserver_fds_keeps_the_open_pipe_fds_the_last_flag_names() {
        let cases: &[(&str, &[c_int], &[c_int])] = &[
            ("-j8 --jobserver-auth=3,4", &[3, 4], &[3, 4]),
            (" -j --jobserver-fds=5,6", &[5, 6], &[5, 6]),
            ("--jobserver-auth=fifo:/tmp/x", &[3, 4], &[]),
            ("--jobserver-auth=3", &[3, 4], &[]),
            ("--jobserver-auth=3,x", &[3, 4], &[]),
            ("--jobserver-auth=3,4,5", &[3, 4, 5], &[]),
            ("--jobserver-auth= 3,4", &[3, 4], &[]),
            ("--jobserver-auth=-2,-2", &[3, 4], &[]),
            ("--jobserver-auth=+3,+4", &[3, 4], &[]),
            ("--jobserver-auth=3,4 -j --jobserver-fds=7,8", &[3, 4, 7, 8], &[7, 8]),
            ("--jobserver-auth=3,4 --jobserver-auth=fifo:/tmp/x", &[3, 4], &[]),
            ("--jobserver-authx=3,4", &[3, 4], &[]),
            ("", &[3, 4], &[]),
            ("--jobserver-auth=1,2", &[1, 2], &[]),
            ("--jobserver-auth=3,4", &[3], &[3]),
            ("--jobserver-auth=3,4", &[], &[]),
        ];
        for &(flags, open, expected) in cases {
            assert_eq!(jobserver_fds(OsStr::new(flags), |fd| open.contains(&fd)), expected, "flags={flags:?} open={open:?}");
        }
    }
}
