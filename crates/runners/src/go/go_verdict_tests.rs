use receipts::{Outcome, Verdict};

use super::build_errors_tests::{ALL_PLAIN, BROKEN_JSON, BROKEN_PLAIN};
use super::go_verdict::go_verdict;
use super::json_entries_tests::TABLE_JSON;
use super::read_tests::read_tests;
use super::ran_no_tests_tests::{NORUN_PLAIN, OK_JSON, SKIPPED_JSON};
use crate::text::RunLog;

/// (name, output, exit code, broken_when, verdict, reason).
type Row<'a> = (&'a str, &'a str, Option<i32>, &'a [String], Verdict, &'a str);

#[test]
fn go_verdict_takes_the_first_rule_that_applies() {
    let go_sum = "t_test.go:4:2: missing go.sum entry for module providing package example.com/dep; to add:";
    let missing_sum = format!("{go_sum}\n\tgo mod download example.com/dep\nFAIL\texample.com/m [setup failed]\n");
    let refused = "fixture: database refused the connection";
    let fixture = format!("{refused}\nok  \texample.com/m/ok\t0.065s\n");
    let broken_when = vec!["refused the connection".to_string()];
    let build = "the build failed: broken/b.go:3:23: cannot use \"x\" (untyped string constant) as int value in return statement";
    let go_line = "go: example.com/m/x: malformed import path \"bad path\": invalid char ' '";
    let setup = format!("{go_line}\nFAIL\texample.com/m/x [setup failed]\n");
    let setup_reason = format!("the build failed: {go_line}");
    let proxy_off = "t_test.go:4:2: example.com/dep@v1.2.0: module lookup disabled by GOPROXY=off";
    let no_download = format!("{proxy_off}\nFAIL\texample.com/m [setup failed]\n");
    let vendor_line = "t_test.go:4:2: cannot find module providing package example.com/dep: import lookup disabled by -mod=vendor";
    let vendor = format!("{vendor_line}\nFAIL\texample.com/m [setup failed]\n");
    let vendor_reason = "the build failed: FAIL\texample.com/m [setup failed]";
    let missing_off_line = "t_test.go:4:2: cannot find module providing package example.com/dep: module lookup disabled by GOPROXY=off";
    let missing_off = format!("{missing_off_line}\nFAIL\texample.com/m [setup failed]\n");
    let proxy_404_line = "t_test.go:4:2: cannot find module providing package example.com/dep: module example.com/dep: reading https://proxy.golang.org/example.com/dep/@v/list: 404 Not Found";
    let proxy_404 = format!("{proxy_404_line}\n\tserver response: not found: example.com/dep@latest: unrecognized import path \"example.com/dep\"\nFAIL\texample.com/m [setup failed]\n");
    let broken_404 = ["404 Not Found".to_string()];
    let proxy_410 = "t_test.go:4:2: cannot find module providing package example.com/dep: module example.com/dep: reading https://proxy.golang.org/example.com/dep/@v/list: 410 Gone\n\tserver response: gone\nFAIL\texample.com/m [setup failed]\n";
    let readonly = "t_test.go:4:2: cannot find module providing package example.com/dep: import lookup disabled by -mod=readonly\nFAIL\texample.com/m [setup failed]\n";
    let proxy_dial_line = "t_test.go:4:2: module example.com/dep: Get \"https://proxy.golang.org/example.com/dep/@v/list\": dial tcp 142.250.180.17:443: connect: connection refused";
    let proxy_dial = format!("{proxy_dial_line}\nFAIL\texample.com/m [setup failed]\n");
    let proxy_latest_line = "t_test.go:4:2: module example.com/dep: Get \"https://proxy.golang.org/example.com/dep/@latest\": dial tcp 142.250.180.17:443: connect: connection refused";
    let proxy_latest = format!("{proxy_latest_line}\nFAIL\texample.com/m [setup failed]\n");
    let proxy_eof_line = "t_test.go:4:2: module example.com/dep: reading https://proxy.golang.org/example.com/dep/@v/list: unexpected EOF";
    let proxy_eof = format!("{proxy_eof_line}\nFAIL\texample.com/m [setup failed]\n");
    let go_wrapper_line = "go: module example.com/dep: Get \"https://proxy.golang.org/example.com/dep/@v/list\": dial tcp 142.250.180.17:443: i/o timeout";
    let go_wrapper = format!("{go_wrapper_line}\nFAIL\texample.com/m [setup failed]\n");
    let pattern_line = "go: example.com/dep/...: module example.com/dep: reading https://proxy.golang.org/example.com/dep/@v/list: 503 Service Unavailable";
    let pattern = format!("{pattern_line}\n");
    let chain_line = "example.com/dep: module example.com/dep: Get \"https://proxy.golang.org/example.com/dep/@v/list\": dial tcp 142.250.180.17:443: i/o timeout";
    let chain = format!("go: example.com/m imports\n\t{chain_line}\n");
    let proxy_timeout_line = "t_test.go:4:2: module example.com/dep: Get \"https://proxy.golang.org/example.com/dep/@v/list\": dial tcp 142.250.180.17:443: i/o timeout";
    let proxy_timeout = format!("{proxy_timeout_line}\nFAIL\texample.com/m [setup failed]\n");
    let proxy_503_line = "t_test.go:4:2: module example.com/dep: reading https://proxy.golang.org/example.com/dep/@v/list: 503 Service Unavailable";
    let proxy_503 = format!("{proxy_503_line}\nFAIL\texample.com/m [setup failed]\n");
    let direct_line = "fatal: unable to access 'https://example.com/dep/': Could not resolve host: example.com";
    let direct = format!("t_test.go:4:2: module example.com/dep: git ls-remote -q --end-of-options origin in /home/u/go/pkg/mod/cache/vcs/0f3a9c: exit status 128:\n\t{direct_line}\nFAIL\texample.com/m [setup failed]\n");
    let connect_line = "fatal: unable to access 'https://example.com/dep/': Failed to connect to example.com port 443 after 3 ms: Couldn't connect to server";
    let connect = format!("t_test.go:4:2: module example.com/dep: git ls-remote -q --end-of-options origin in /home/u/go/pkg/mod/cache/vcs/0f3a9c: exit status 128:\n\t{connect_line}\nFAIL\texample.com/m [setup failed]\n");
    let ssh_line = "ssh: connect to host example.com port 22: Operation timed out";
    let ssh = format!("t_test.go:4:2: module example.com/dep: git ls-remote -q --end-of-options origin in /home/u/go/pkg/mod/cache/vcs/0f3a9c: exit status 128:\n\t{ssh_line}\n\tfatal: Could not read from remote repository.\nFAIL\texample.com/m [setup failed]\n");
    let ssh_unresolved_line = "ssh: Could not resolve hostname example.com: nodename nor servname provided, or not known";
    let ssh_unresolved = format!("t_test.go:4:2: module example.com/dep: git ls-remote -q --end-of-options origin in /home/u/go/pkg/mod/cache/vcs/0f3a9c: exit status 128:\n\t{ssh_unresolved_line}\n\tfatal: Could not read from remote repository.\nFAIL\texample.com/m [setup failed]\n");
    let client = "=== RUN   TestFetch\n    client_test.go:31: Get \"http://127.0.0.1:41234/example.com/m/@latest\": dial tcp 127.0.0.1:41234: connect: connection refused\n--- FAIL: TestFetch (0.00s)\nFAIL\nFAIL\texample.com/m\t0.012s\n";
    let own_wrapper = "=== RUN   TestX\n    t_test.go:9: module example.com/x: Get \"http://h/\": dial tcp 10.0.0.1:80: connect: connection refused\n--- FAIL: TestX (0.00s)\nFAIL\nFAIL\texample.com/m\t0.012s\n";
    let own_column_zero = "=== RUN   TestX\nmodule example.com/x: Get \"http://h/\": dial tcp 10.0.0.1:80: connect: connection refused\n--- FAIL: TestX (0.00s)\nFAIL\nFAIL\texample.com/m\t0.012s\n";
    let after_git = format!("t_test.go:4:2: module example.com/dep: git ls-remote -q --end-of-options origin in /home/u/go/pkg/mod/cache/vcs/0f3a9c: exit status 128:\n\tfatal: repository 'https://example.com/dep/' not found\nfixture: unable to access the cache\n\t{connect_line}\nFAIL\texample.com/m [setup failed]\n");
    let not_wrapper = "    t_test.go:9: submodule example.com/x: Get \"http://h/\": dial tcp 10.0.0.1:80: connect: connection refused\n--- FAIL: TestX (0.00s)\nFAIL\nFAIL\texample.com/m\t0.012s\n";
    let earlier = format!("{proxy_503_line}\nNo space left on device\nFAIL\texample.com/m [setup failed]\n");
    let rows: [Row<'_>; 37] = [
        ("table-json", TABLE_JSON, Some(1), &[], Verdict::Failed, ""),
        ("broken-plain", BROKEN_PLAIN, Some(1), &[], Verdict::Failed, build),
        ("broken-json", BROKEN_JSON, Some(1), &[], Verdict::Failed, build),
        ("all-plain: a failed build and a panicking test", ALL_PLAIN, Some(1), &[], Verdict::Failed, build),
        ("setup failed", &setup, Some(1), &[], Verdict::Failed, &setup_reason),
        ("skipped-json", SKIPPED_JSON, Some(0), &[], Verdict::NoTests, ""),
        ("norun-plain", NORUN_PLAIN, Some(0), &[], Verdict::NoTests, ""),
        ("all-pass json", OK_JSON, Some(0), &[], Verdict::Proven, ""),
        ("ok lines, exit 1", "ok  \texample.com/m/ok\t0.065s\n", Some(1), &[], Verdict::Failed, ""),
        ("go.sum missing", &missing_sum, Some(1), &[], Verdict::Broken, go_sum),
        ("module download forbidden", &no_download, Some(1), &[], Verdict::Broken, proxy_off),
        ("proxy 404", &proxy_404, Some(1), &[], Verdict::Failed, vendor_reason),
        ("broken_when on a 404", &proxy_404, Some(1), &broken_404, Verdict::Broken, proxy_404_line),
        ("proxy 410", proxy_410, Some(1), &[], Verdict::Failed, vendor_reason),
        ("readonly lookup disabled", readonly, Some(1), &[], Verdict::Failed, vendor_reason),
        ("vendor lookup disabled", &vendor, Some(1), &[], Verdict::Failed, vendor_reason),
        ("missing module proxy off", &missing_off, Some(1), &[], Verdict::Broken, missing_off_line),
        ("proxy dial refused", &proxy_dial, Some(1), &[], Verdict::Broken, proxy_dial_line),
        ("proxy latest dial refused", &proxy_latest, Some(1), &[], Verdict::Broken, proxy_latest_line),
        ("proxy read cut short", &proxy_eof, Some(1), &[], Verdict::Broken, proxy_eof_line),
        ("go: wrapper", &go_wrapper, Some(1), &[], Verdict::Broken, go_wrapper_line),
        ("go: pattern wrapper 503", &pattern, Some(1), &[], Verdict::Broken, pattern_line),
        ("import chain wrapper timeout", &chain, Some(1), &[], Verdict::Broken, chain_line),
        ("proxy i/o timeout", &proxy_timeout, Some(1), &[], Verdict::Broken, proxy_timeout_line),
        ("proxy 503", &proxy_503, Some(1), &[], Verdict::Broken, proxy_503_line),
        ("direct mode host unresolved", &direct, Some(1), &[], Verdict::Broken, direct_line),
        ("direct mode connect failed", &connect, Some(1), &[], Verdict::Broken, connect_line),
        ("direct mode ssh timed out", &ssh, Some(1), &[], Verdict::Broken, ssh_line),
        ("direct mode ssh unresolved", &ssh_unresolved, Some(1), &[], Verdict::Broken, ssh_unresolved_line),
        ("a proxy client's own dead port", client, Some(1), &[], Verdict::Failed, ""),
        ("a test's own wrapper-shaped line", own_wrapper, Some(1), &[], Verdict::Failed, ""),
        ("a test's own column-0 wrapper line", own_column_zero, Some(1), &[], Verdict::Failed, ""),
        ("unable to access after the git block", &after_git, Some(1), &[], Verdict::Failed, vendor_reason),
        ("not go's wrapper", not_wrapper, Some(1), &[], Verdict::Failed, ""),
        ("the earlier line is the reason", &earlier, Some(1), &[], Verdict::Broken, proxy_503_line),
        ("broken_when", &fixture, Some(0), &broken_when, Verdict::Broken, refused),
        ("signal", OK_JSON, None, &[], Verdict::Broken, "the run was killed by a signal"),
    ];
    for (name, output, exit_code, broken_when, verdict, reason) in rows {
        let expected = Outcome { verdict, reason: reason.to_string(), exit_code };
        let log = RunLog::text(output);
        assert_eq!(go_verdict(&log, &read_tests(&log), exit_code, broken_when), expected, "{name}");
    }
}
