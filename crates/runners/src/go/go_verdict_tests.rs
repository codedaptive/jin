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
    let build = concat!(
        "the build failed: broken/b.go:3:23: cannot use \"x\" (untyped string constant) as int value ",
        "in return statement",
    );
    let go_line = "go: example.com/m/x: malformed import path \"bad path\": invalid char ' '";
    let setup = format!("{go_line}\nFAIL\texample.com/m/x [setup failed]\n");
    let setup_reason = format!("the build failed: {go_line}");
    let proxy_off = "t_test.go:4:2: example.com/dep@v1.2.0: module lookup disabled by GOPROXY=off";
    let no_download = format!("{proxy_off}\nFAIL\texample.com/m [setup failed]\n");
    let vendor_line = concat!(
        "t_test.go:4:2: cannot find module providing package example.com/dep: ",
        "import lookup disabled by -mod=vendor",
    );
    let vendor = format!("{vendor_line}\nFAIL\texample.com/m [setup failed]\n");
    let vendor_reason = format!("the build failed: {vendor_line}");
    let missing_off_line = concat!(
        "t_test.go:4:2: cannot find module providing package example.com/dep: ",
        "module lookup disabled by GOPROXY=off",
    );
    let missing_off = format!("{missing_off_line}\nFAIL\texample.com/m [setup failed]\n");
    let proxy_404_line = concat!(
        "t_test.go:4:2: cannot find module providing package example.com/dep: module example.com/dep: ",
        "reading https://proxy.golang.org/example.com/dep/@v/list: 404 Not Found",
    );
    let proxy_404 = format!(
        "{proxy_404_line}\n\tserver response: not found: example.com/dep@latest: unrecognized import path \
         \"example.com/dep\"\nFAIL\texample.com/m [setup failed]\n",
    );
    let broken_404 = ["404 Not Found".to_string()];
    let proxy_410_line = concat!(
        "t_test.go:4:2: cannot find module providing package example.com/dep: module example.com/dep: ",
        "reading https://proxy.golang.org/example.com/dep/@v/list: 410 Gone",
    );
    let proxy_410 = format!("{proxy_410_line}\n\tserver response: gone\nFAIL\texample.com/m [setup failed]\n");
    let readonly_line = concat!(
        "t_test.go:4:2: cannot find module providing package example.com/dep: ",
        "import lookup disabled by -mod=readonly",
    );
    let readonly = format!("{readonly_line}\nFAIL\texample.com/m [setup failed]\n");
    let proxy_dial_line = concat!(
        "t_test.go:4:2: module example.com/dep: Get \"https://proxy.golang.org/example.com/dep/@v/list\": ",
        "dial tcp 142.250.180.17:443: connect: connection refused",
    );
    let proxy_dial = format!("{proxy_dial_line}\nFAIL\texample.com/m [setup failed]\n");
    let proxy_latest_line = concat!(
        "t_test.go:4:2: module example.com/dep: Get \"https://proxy.golang.org/example.com/dep/@latest\": ",
        "dial tcp 142.250.180.17:443: connect: connection refused",
    );
    let proxy_latest = format!("{proxy_latest_line}\nFAIL\texample.com/m [setup failed]\n");
    let proxy_eof_line = concat!(
        "t_test.go:4:2: module example.com/dep: reading https://proxy.golang.org/example.com/dep/@v/list: ",
        "unexpected EOF",
    );
    let proxy_eof = format!("{proxy_eof_line}\nFAIL\texample.com/m [setup failed]\n");
    let go_wrapper_line = concat!(
        "go: module example.com/dep: Get \"https://proxy.golang.org/example.com/dep/@v/list\": ",
        "dial tcp 142.250.180.17:443: i/o timeout",
    );
    let go_wrapper = format!("{go_wrapper_line}\nFAIL\texample.com/m [setup failed]\n");
    let pattern_line = concat!(
        "go: example.com/dep/...: module example.com/dep: ",
        "reading https://proxy.golang.org/example.com/dep/@v/list: 503 Service Unavailable",
    );
    let pattern = format!("{pattern_line}\n");
    let chain_line = concat!(
        "example.com/dep: module example.com/dep: Get \"https://proxy.golang.org/example.com/dep/@v/list\": ",
        "dial tcp 142.250.180.17:443: i/o timeout",
    );
    let chain = format!("go: example.com/m imports\n\t{chain_line}\n");
    let proxy_timeout_line = concat!(
        "t_test.go:4:2: module example.com/dep: Get \"https://proxy.golang.org/example.com/dep/@v/list\": ",
        "dial tcp 142.250.180.17:443: i/o timeout",
    );
    let proxy_timeout = format!("{proxy_timeout_line}\nFAIL\texample.com/m [setup failed]\n");
    let proxy_503_line = concat!(
        "t_test.go:4:2: module example.com/dep: reading https://proxy.golang.org/example.com/dep/@v/list: ",
        "503 Service Unavailable",
    );
    let proxy_503 = format!("{proxy_503_line}\nFAIL\texample.com/m [setup failed]\n");
    let plain_404_line = concat!(
        "t_test.go:4:2: module example.com/dep: reading https://proxy.golang.org/example.com/dep/@v/list: ",
        "404 Not Found",
    );
    let plain_410_line = concat!(
        "t_test.go:4:2: module example.com/dep: reading https://proxy.golang.org/example.com/dep/@v/list: ",
        "410 Gone",
    );
    let plain_404 = format!("{plain_404_line}\nFAIL\texample.com/m [setup failed]\n");
    let plain_410 = format!("{plain_410_line}\nFAIL\texample.com/m [setup failed]\n");
    let direct_line = "fatal: unable to access 'https://example.com/dep/': Could not resolve host: example.com";
    let direct = format!(
        "t_test.go:4:2: module example.com/dep: git ls-remote -q --end-of-options origin in \
         /home/u/go/pkg/mod/cache/vcs/0f3a9c: exit status 128:\n\t{direct_line}\n\
         FAIL\texample.com/m [setup failed]\n",
    );
    let connect_line = concat!(
        "fatal: unable to access 'https://example.com/dep/': ",
        "Failed to connect to example.com port 443 after 3 ms: Couldn't connect to server",
    );
    let connect = format!(
        "t_test.go:4:2: module example.com/dep: git ls-remote -q --end-of-options origin in \
         /home/u/go/pkg/mod/cache/vcs/0f3a9c: exit status 128:\n\t{connect_line}\n\
         FAIL\texample.com/m [setup failed]\n",
    );
    let ssh_line = "ssh: connect to host example.com port 22: Operation timed out";
    let ssh = format!(
        "t_test.go:4:2: module example.com/dep: git ls-remote -q --end-of-options origin in \
         /home/u/go/pkg/mod/cache/vcs/0f3a9c: exit status 128:\n\t{ssh_line}\n\
         \tfatal: Could not read from remote repository.\nFAIL\texample.com/m [setup failed]\n",
    );
    let ssh_unresolved_line = concat!(
        "ssh: Could not resolve hostname example.com: ",
        "nodename nor servname provided, or not known",
    );
    let ssh_unresolved = format!(
        "t_test.go:4:2: module example.com/dep: git ls-remote -q --end-of-options origin in \
         /home/u/go/pkg/mod/cache/vcs/0f3a9c: exit status 128:\n\t{ssh_unresolved_line}\n\
         \tfatal: Could not read from remote repository.\nFAIL\texample.com/m [setup failed]\n",
    );
    let client = concat!(
        "=== RUN   TestFetch\n",
        "    client_test.go:31: Get \"http://127.0.0.1:41234/example.com/m/@latest\": dial tcp 127.0.0.1:41234: ",
        "connect: connection refused\n",
        "--- FAIL: TestFetch (0.00s)\nFAIL\nFAIL\texample.com/m\t0.012s\n",
    );
    let own_wrapper = concat!(
        "=== RUN   TestX\n",
        "    t_test.go:9: module example.com/x: Get \"http://h/\": dial tcp 10.0.0.1:80: ",
        "connect: connection refused\n",
        "--- FAIL: TestX (0.00s)\nFAIL\nFAIL\texample.com/m\t0.012s\n",
    );
    let own_column_zero = concat!(
        "=== RUN   TestX\n",
        "module example.com/x: Get \"http://h/\": dial tcp 10.0.0.1:80: connect: connection refused\n",
        "--- FAIL: TestX (0.00s)\nFAIL\nFAIL\texample.com/m\t0.012s\n",
    );
    let after_git_line = concat!(
        "t_test.go:4:2: module example.com/dep: git ls-remote -q --end-of-options origin in ",
        "/home/u/go/pkg/mod/cache/vcs/0f3a9c: exit status 128:",
    );
    let after_git = format!(
        "{after_git_line}\n\tfatal: repository 'https://example.com/dep/' not found\n\
         fixture: unable to access the cache\n\t{connect_line}\nFAIL\texample.com/m [setup failed]\n",
    );
    let not_wrapper = concat!(
        "    t_test.go:9: submodule example.com/x: Get \"http://h/\": dial tcp 10.0.0.1:80: ",
        "connect: connection refused\n",
        "--- FAIL: TestX (0.00s)\nFAIL\nFAIL\texample.com/m\t0.012s\n",
    );
    let earlier = format!("{proxy_503_line}\nNo space left on device\nFAIL\texample.com/m [setup failed]\n");
    let proxy_404_reason = format!("the build failed: {proxy_404_line}");
    let proxy_410_reason = format!("the build failed: {proxy_410_line}");
    let readonly_reason = format!("the build failed: {readonly_line}");
    let p401_line = concat!(
        "t_test.go:4:2: module example.com/dep: reading https://proxy.golang.org/example.com/dep/@v/list: ",
        "401 Unauthorized",
    );
    let p403_line = concat!(
        "t_test.go:4:2: module example.com/dep: reading https://proxy.golang.org/example.com/dep/@v/list: ",
        "403 Forbidden",
    );
    let p407_line = concat!(
        "t_test.go:4:2: module example.com/dep: reading https://proxy.golang.org/example.com/dep/@v/list: ",
        "407 Proxy Authentication Required",
    );
    let p429_line = concat!(
        "t_test.go:4:2: module example.com/dep: reading https://proxy.golang.org/example.com/dep/@v/list: ",
        "429 Too Many Requests",
    );
    let p401 = format!("{p401_line}\nFAIL\texample.com/m [setup failed]\n");
    let p403 = format!("{p403_line}\nFAIL\texample.com/m [setup failed]\n");
    let p407 = format!("{p407_line}\nFAIL\texample.com/m [setup failed]\n");
    let p429 = format!("{p429_line}\nFAIL\texample.com/m [setup failed]\n");
    let pin_dns_line = concat!(
        "t_test.go:4:2: example.com/dep@v1.2.0: Get \"https://proxy.golang.org/example.com/dep/@v/v1.2.0.info\": ",
        "dial tcp: lookup proxy.golang.org: no such host",
    );
    let pin_tls_line = concat!(
        "t_test.go:4:2: example.com/dep@v1.2.0: Get \"https://proxy.golang.org/example.com/dep/@v/v1.2.0.info\": ",
        "net/http: TLS handshake timeout",
    );
    let pin_503_line = concat!(
        "t_test.go:4:2: example.com/dep@v1.2.0: reading https://proxy.golang.org/example.com/dep/@v/v1.2.0.info: ",
        "503 Service Unavailable",
    );
    let pin_403_line = concat!(
        "t_test.go:4:2: example.com/dep@v1.2.0: reading https://proxy.golang.org/example.com/dep/@v/v1.2.0.info: ",
        "403 Forbidden",
    );
    let pin_404_line = concat!(
        "t_test.go:4:2: example.com/dep@v1.2.0: reading https://proxy.golang.org/example.com/dep/@v/v1.2.0.info: ",
        "404 Not Found",
    );
    let pin_410_line = concat!(
        "t_test.go:4:2: example.com/dep@v1.2.0: reading https://proxy.golang.org/example.com/dep/@v/v1.2.0.info: ",
        "410 Gone",
    );
    let pin_dns = format!("{pin_dns_line}\nFAIL\texample.com/m [setup failed]\n");
    let pin_tls = format!("{pin_tls_line}\nFAIL\texample.com/m [setup failed]\n");
    let pin_503 = format!("{pin_503_line}\nFAIL\texample.com/m [setup failed]\n");
    let pin_403 = format!("{pin_403_line}\nFAIL\texample.com/m [setup failed]\n");
    let pin_404 = format!("{pin_404_line}\nFAIL\texample.com/m [setup failed]\n");
    let pin_410 = format!("{pin_410_line}\nFAIL\texample.com/m [setup failed]\n");
    let pin_404_reason = format!("the build failed: {pin_404_line}");
    let pin_410_reason = format!("the build failed: {pin_410_line}");
    let go_pin_line = concat!(
        "go: example.com/dep@v1.2.0: Get \"https://proxy.golang.org/example.com/dep/@v/v1.2.0.info\": ",
        "dial tcp: lookup proxy.golang.org: no such host",
    );
    let go_pin = format!("{go_pin_line}\n");
    let pin_chain_line = concat!(
        "example.com/dep: example.com/dep@v1.2.0: ",
        "reading https://proxy.golang.org/example.com/dep/@v/v1.2.0.info: 503 Service Unavailable",
    );
    let pin_chain = format!("go: example.com/m imports\n\t{pin_chain_line}\n");
    let own_pin = concat!(
        "=== RUN   TestX\n",
        "example.com/x@v1.0.0: Get \"http://h/\": dial tcp: lookup h: no such host\n",
        "--- FAIL: TestX (0.00s)\nFAIL\nFAIL\texample.com/m\t0.012s\n",
    );
    let own_dns = concat!(
        "=== RUN   TestX\n",
        "    t_test.go:9: Get \"http://h/\": dial tcp: lookup h: no such host\n",
        "--- FAIL: TestX (0.00s)\nFAIL\nFAIL\texample.com/m\t0.012s\n",
    );
    let own_tls = concat!(
        "=== RUN   TestX\n",
        "    t_test.go:9: Get \"https://h/\": net/http: TLS handshake timeout\n",
        "--- FAIL: TestX (0.00s)\nFAIL\nFAIL\texample.com/m\t0.012s\n",
    );
    let mod_dns_line = concat!(
        "t_test.go:4:2: module example.com/dep: Get \"https://proxy.golang.org/example.com/dep/@v/list\": ",
        "dial tcp: lookup proxy.golang.org: no such host",
    );
    let mod_tls_line = concat!(
        "t_test.go:4:2: module example.com/dep: Get \"https://proxy.golang.org/example.com/dep/@v/list\": ",
        "net/http: TLS handshake timeout",
    );
    let mod_dns = format!("{mod_dns_line}\nFAIL\texample.com/m [setup failed]\n");
    let mod_tls = format!("{mod_tls_line}\nFAIL\texample.com/m [setup failed]\n");
    let git_auth_line = "fatal: could not read Username for 'https://example.com': terminal prompts disabled";
    let git_auth = format!("{after_git_line}\n\t{git_auth_line}\nFAIL\texample.com/m [setup failed]\n");
    let pin_git_line = concat!(
        "go: example.com/dep@v1.2.0: invalid version: git ls-remote -q --end-of-options origin in ",
        "/home/u/go/pkg/mod/cache/vcs/0f3a9c: exit status 128:",
    );
    let pin_git = format!("{pin_git_line}\n\t{git_auth_line}\n");
    let git_empty = format!("{after_git_line}\nFAIL\texample.com/m [setup failed]\n");
    let sum_dns_line = concat!(
        "t_test.go:4:2: example.com/dep@v1.2.0: verifying module: example.com/dep@v1.2.0: ",
        "Get \"https://sum.golang.org/lookup/example.com/dep@v1.2.0\": ",
        "dial tcp: lookup sum.golang.org: no such host",
    );
    let sum_dns = format!("{sum_dns_line}\nFAIL\texample.com/m [setup failed]\n");
    let sum_tls_line = concat!(
        "go: example.com/dep@v1.2.0: verifying go.mod: example.com/dep@v1.2.0/go.mod: ",
        "Get \"https://sum.golang.org/lookup/example.com/dep@v1.2.0\": net/http: TLS handshake timeout",
    );
    let sum_tls = format!("{sum_tls_line}\n");
    let sum_404_line = concat!(
        "t_test.go:4:2: example.com/dep@v1.2.0: verifying module: example.com/dep@v1.2.0: ",
        "reading https://sum.golang.org/lookup/example.com/dep@v1.2.0: 404 Not Found",
    );
    let sum_410_line = concat!(
        "t_test.go:4:2: example.com/dep@v1.2.0: verifying module: example.com/dep@v1.2.0: ",
        "reading https://sum.golang.org/lookup/example.com/dep@v1.2.0: 410 Gone",
    );
    let sum_reply = "server response: not found: example.com/dep@v1.2.0: invalid version: unknown revision v1.2.0";
    let sum_404 = format!("{sum_404_line}\n\t{sum_reply}\nFAIL\texample.com/m [setup failed]\n");
    let sum_410 = format!("{sum_410_line}\n\t{sum_reply}\nFAIL\texample.com/m [setup failed]\n");
    let toolchain_line = concat!(
        "go: download go1.27.4: golang.org/toolchain@v0.0.1-go1.27.4.linux-amd64.zip: ",
        "Get \"https://proxy.golang.org/golang.org/toolchain/@v/v0.0.1-go1.27.4.linux-amd64.zip\": ",
        "dial tcp: lookup proxy.golang.org: no such host",
    );
    let toolchain = format!("{toolchain_line}\n");
    let mismatch_line = "go: example.com/dep@v1.2.0: verifying module: checksum mismatch";
    let mismatch = format!("{mismatch_line}\n\tdownloaded: h1:abc=\n\tgo.sum:     h1:def=\n");
    let mismatch_reason = "the build failed: go: example.com/dep@v1.2.0: verifying module: checksum mismatch";
    let missing_sum_404_line = concat!(
        "t_test.go:4:2: cannot find module providing package example.com/dep: module example.com/dep: ",
        "verifying module: example.com/dep@v1.2.0: ",
        "reading https://sum.golang.org/lookup/example.com/dep@v1.2.0: 404 Not Found",
    );
    let missing_sum_404 = format!("{missing_sum_404_line}\nFAIL\texample.com/m [setup failed]\n");
    let sum_404_segment = concat!(
        "cannot find module providing package example.com/dep: module example.com/dep: ",
        "verifying module: example.com/dep@v1.2.0: ",
        "reading https://sum.golang.org/lookup/example.com/dep@v1.2.0: 404 Not Found",
    );
    let go_missing_sum_404_line = format!("go: {sum_404_segment}");
    let go_missing_sum_404 = format!("{go_missing_sum_404_line}\n");
    let chain_missing_sum_404_line = format!("example.com/dep: {sum_404_segment}");
    let chain_missing_sum_404 = format!("go: example.com/m imports\n\t{chain_missing_sum_404_line}\n");
    let missing_503_line = concat!(
        "t_test.go:4:2: cannot find module providing package example.com/dep: module example.com/dep: ",
        "reading https://proxy.golang.org/example.com/dep/@v/list: 503 Service Unavailable",
    );
    let missing_503 = format!("{missing_503_line}\nFAIL\texample.com/m [setup failed]\n");
    let missing_dns_line = concat!(
        "t_test.go:4:2: cannot find module providing package example.com/dep: module example.com/dep: ",
        "Get \"https://proxy.golang.org/example.com/dep/@v/list\": dial tcp: lookup proxy.golang.org: no such host",
    );
    let missing_dns = format!("{missing_dns_line}\nFAIL\texample.com/m [setup failed]\n");
    let own_missing_sum_404 = format!(
        "=== RUN   TestX\n{sum_404_segment}\n--- FAIL: TestX (0.00s)\nFAIL\nFAIL\texample.com/m\t0.012s\n",
    );
    let requirement_503_line = concat!(
        "example.com/b@v1.1.0: reading https://proxy.golang.org/example.com/b/@v/v1.1.0.mod: ",
        "503 Service Unavailable",
    );
    let requirement_503 = format!("go: example.com/a@v1.0.0 requires\n\t{requirement_503_line}\n");
    let requirement_404_line = concat!(
        "example.com/b@v1.1.0: reading https://proxy.golang.org/example.com/b/@v/v1.1.0.mod: ",
        "404 Not Found",
    );
    let requirement_404 = format!("go: example.com/a@v1.0.0 requires\n\t{requirement_404_line}\n");
    let requirement_404_reason = "the build failed: go: example.com/a@v1.0.0 requires";
    let requirement_depth_2_503_line = concat!(
        "example.com/c@v1.2.0: reading https://proxy.golang.org/example.com/c/@v/v1.2.0.mod: ",
        "503 Service Unavailable",
    );
    let requirement_depth_2_503 = format!(
        "go: example.com/a@v1.0.0 requires\n\texample.com/b@v1.1.0 requires\n\t{requirement_depth_2_503_line}\n",
    );
    let requirement_depth_2_404_line = concat!(
        "example.com/c@v1.2.0: reading https://proxy.golang.org/example.com/c/@v/v1.2.0.mod: ",
        "404 Not Found",
    );
    let requirement_depth_2_404 = format!(
        "go: example.com/a@v1.0.0 requires\n\texample.com/b@v1.1.0 requires\n\t{requirement_depth_2_404_line}\n",
    );
    let header_pin_503_line = concat!(
        "example.com/dep@v1.2.0: reading https://proxy.golang.org/example.com/dep/@v/v1.2.0.info: ",
        "503 Service Unavailable",
    );
    let header_pin_503 = format!("# example.com/m/...\n{header_pin_503_line}\nFAIL\texample.com/m [setup failed]\n");
    let header_pin_404_line = concat!(
        "example.com/dep@v1.2.0: reading https://proxy.golang.org/example.com/dep/@v/v1.2.0.info: ",
        "404 Not Found",
    );
    let header_pin_404 = format!("# example.com/m/...\n{header_pin_404_line}\nFAIL\texample.com/m [setup failed]\n");
    let header_pin_404_reason = format!("the build failed: {header_pin_404_line}");
    let header_module_503_line =
        "module example.com/dep: reading https://proxy.golang.org/example.com/dep/@v/list: 503 Service Unavailable";
    let header_module_503 =
        format!("# example.com/m/...\n{header_module_503_line}\nFAIL\texample.com/m [setup failed]\n");
    let header_module_404_line =
        "module example.com/dep: reading https://proxy.golang.org/example.com/dep/@v/list: 404 Not Found";
    let header_module_404 =
        format!("# example.com/m/...\n{header_module_404_line}\nFAIL\texample.com/m [setup failed]\n");
    let header_pattern_503_line = concat!(
        "pattern example.com/m/...: example.com/dep@v1.2.0: ",
        "reading https://proxy.golang.org/example.com/dep/@v/v1.2.0.info: 503 Service Unavailable",
    );
    let header_pattern_503 =
        format!("# example.com/m/...\n{header_pattern_503_line}\nFAIL\texample.com/m [setup failed]\n");
    let header_pattern_404_line = concat!(
        "pattern example.com/m/...: example.com/dep@v1.2.0: ",
        "reading https://proxy.golang.org/example.com/dep/@v/v1.2.0.info: 404 Not Found",
    );
    let header_pattern_404 =
        format!("# example.com/m/...\n{header_pattern_404_line}\nFAIL\texample.com/m [setup failed]\n");
    let header_pattern_404_reason = format!("the build failed: {header_pattern_404_line}");
    let header_pattern_module_404_line = concat!(
        "pattern example.com/m/...: module example.com/dep: ",
        "reading https://proxy.golang.org/example.com/dep/@v/list: 404 Not Found",
    );
    let header_pattern_module_404 =
        format!("# example.com/m/...\n{header_pattern_module_404_line}\nFAIL\texample.com/m [setup failed]\n");
    let requirement_git = format!(
        "go: example.com/a@v1.0.0 requires\n\texample.com/b@v1.1.0: invalid version: git ls-remote -q \
         --end-of-options origin in /home/u/go/pkg/mod/cache/vcs/0f3a9c: exit status 128:\n\t{git_auth_line}\n",
    );
    let own_tab_pin = concat!(
        "=== RUN   TestX\n",
        "\texample.com/x@v1.0.0: reading https://proxy.golang.org/example.com/x/@v/v1.0.0.mod: ",
        "503 Service Unavailable\n",
        "--- FAIL: TestX (0.00s)\nFAIL\nFAIL\texample.com/m\t0.012s\n",
    );
    let own_hash_pin = concat!(
        "=== RUN   TestX\n# setup notes\n",
        "example.com/x@v1.0.0: reading https://proxy.golang.org/example.com/x/@v/v1.0.0.info: ",
        "503 Service Unavailable\n",
        "--- FAIL: TestX (0.00s)\nFAIL\nFAIL\texample.com/m\t0.012s\n",
    );
    let position_pattern_line = concat!(
        "t_test.go:4:2: pattern example.com/m/...: module example.com/dep: ",
        "reading https://proxy.golang.org/example.com/dep/@v/list: 503 Service Unavailable",
    );
    let position_pattern = format!("{position_pattern_line}\nFAIL\texample.com/m [setup failed]\n");
    let position_pattern_reason = format!("the build failed: {position_pattern_line}");
    let go_pattern_pin_line = concat!(
        "go: pattern example.com/m/...: example.com/dep@v1.2.0: ",
        "reading https://proxy.golang.org/example.com/dep/@v/v1.2.0.info: 503 Service Unavailable",
    );
    let go_pattern_pin = format!("{go_pattern_pin_line}\n");
    let go_pattern_pin_404_line = concat!(
        "go: pattern example.com/m/...: example.com/dep@v1.2.0: ",
        "reading https://proxy.golang.org/example.com/dep/@v/v1.2.0.info: 404 Not Found",
    );
    let go_pattern_pin_404 = format!("{go_pattern_pin_404_line}\n");
    let go_pattern_pin_404_reason = format!("the build failed: {go_pattern_pin_404_line}");
    let own_requires_pin = concat!(
        "=== RUN   TestX\n    t_test.go:9: the plugin requires\n",
        "\texample.com/x@v1.0.0: reading https://proxy.golang.org/example.com/x/@v/v1.0.0.mod: ",
        "503 Service Unavailable\n",
        "--- FAIL: TestX (0.00s)\nFAIL\nFAIL\texample.com/m\t0.012s\n",
    );
    let replaced_503 = concat!(
        "example.com/dep@v1.2.0 (replaced by example.com/fork@v1.2.1): ",
        "reading https://proxy.golang.org/example.com/fork/@v/v1.2.1.mod: 503 Service Unavailable",
    );
    let replaced_404 = concat!(
        "example.com/dep@v1.2.0 (replaced by example.com/fork@v1.2.1): ",
        "reading https://proxy.golang.org/example.com/fork/@v/v1.2.1.mod: 404 Not Found",
    );
    let replaced_folder = concat!(
        "example.com/dep@v1.2.0 (replaced by ../dep): ",
        "reading ../dep/go.mod: open /home/dev/dep/go.mod: no such file or directory",
    );
    let go_replaced_503_line = format!("go: {replaced_503}");
    let go_replaced_404_line = format!("go: {replaced_404}");
    let go_replaced_folder_line = format!("go: {replaced_folder}");
    let go_replaced_503 = format!("{go_replaced_503_line}\n");
    let go_replaced_404 = format!("{go_replaced_404_line}\n");
    let go_replaced_folder = format!("{go_replaced_folder_line}\n");
    let go_replaced_404_reason = format!("the build failed: {go_replaced_404_line}");
    let requirement_replaced_503 = format!("go: example.com/a@v1.0.0 requires\n\t{replaced_503}\n");
    let requirement_replaced_404 = format!("go: example.com/a@v1.0.0 requires\n\t{replaced_404}\n");
    let requirement_replaced_folder = format!("go: example.com/a@v1.0.0 requires\n\t{replaced_folder}\n");
    let header_replaced_503 = format!("# example.com/m/...\n{replaced_503}\nFAIL\texample.com/m [setup failed]\n");
    let header_replaced_404 = format!("# example.com/m/...\n{replaced_404}\nFAIL\texample.com/m [setup failed]\n");
    let header_replaced_folder =
        format!("# example.com/m/...\n{replaced_folder}\nFAIL\texample.com/m [setup failed]\n");
    let header_replaced_404_reason = format!("the build failed: {replaced_404}");
    let import_replaced_503_line = format!("example.com/dep: {replaced_503}");
    let import_replaced_404_line = format!("example.com/dep: {replaced_404}");
    let import_replaced_folder_line = format!("example.com/dep: {replaced_folder}");
    let import_replaced_503 = format!("go: example.com/m imports\n\t{import_replaced_503_line}\n");
    let import_replaced_404 = format!("go: example.com/m imports\n\t{import_replaced_404_line}\n");
    let import_replaced_folder = format!("go: example.com/m imports\n\t{import_replaced_folder_line}\n");
    let toolchain_404_line = concat!(
        "go: download go1.27.4: golang.org/toolchain@v0.0.1-go1.27.4.linux-amd64.zip: ",
        "reading https://proxy.golang.org/golang.org/toolchain/@v/v0.0.1-go1.27.4.linux-amd64.zip: 404 Not Found",
    );
    let toolchain_410_line = concat!(
        "go: download go1.27.4: golang.org/toolchain@v0.0.1-go1.27.4.linux-amd64.zip: ",
        "reading https://proxy.golang.org/golang.org/toolchain/@v/v0.0.1-go1.27.4.linux-amd64.zip: 410 Gone",
    );
    let toolchain_404 = format!("{toolchain_404_line}\n");
    let toolchain_410 = format!("{toolchain_410_line}\n");
    let toolchain_absent_line = "go: download go1.27.4 for linux/amd64: toolchain not available";
    let toolchain_absent = format!("{toolchain_absent_line}\n");
    let go_pin_404_line = concat!(
        "go: example.com/dep@v1.2.0: reading https://proxy.golang.org/example.com/dep/@v/v1.2.0.info: ",
        "404 Not Found",
    );
    let go_pin_404 = format!("{go_pin_404_line}\n");
    let go_pin_404_reason = format!("the build failed: {go_pin_404_line}");
    let rows: [Row<'_>; 105] = [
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
        ("proxy 404", &proxy_404, Some(1), &[], Verdict::Failed, &proxy_404_reason),
        ("broken_when on a 404", &proxy_404, Some(1), &broken_404, Verdict::Broken, proxy_404_line),
        ("proxy 410", &proxy_410, Some(1), &[], Verdict::Failed, &proxy_410_reason),
        ("readonly lookup disabled", &readonly, Some(1), &[], Verdict::Failed, &readonly_reason),
        ("vendor lookup disabled", &vendor, Some(1), &[], Verdict::Failed, &vendor_reason),
        ("missing module proxy off", &missing_off, Some(1), &[], Verdict::Broken, missing_off_line),
        ("proxy dial refused", &proxy_dial, Some(1), &[], Verdict::Broken, proxy_dial_line),
        ("proxy latest dial refused", &proxy_latest, Some(1), &[], Verdict::Broken, proxy_latest_line),
        ("proxy read cut short", &proxy_eof, Some(1), &[], Verdict::Broken, proxy_eof_line),
        ("go: wrapper", &go_wrapper, Some(1), &[], Verdict::Broken, go_wrapper_line),
        ("go: pattern wrapper 503", &pattern, Some(1), &[], Verdict::Broken, pattern_line),
        ("import chain wrapper timeout", &chain, Some(1), &[], Verdict::Broken, chain_line),
        ("requirement chain 503", &requirement_503, Some(1), &[], Verdict::Broken, requirement_503_line),
        ("requirement chain 404", &requirement_404, Some(1), &[], Verdict::Failed, requirement_404_reason),
        (
            "requirement chain depth 2 503",
            &requirement_depth_2_503,
            Some(1),
            &[],
            Verdict::Broken,
            requirement_depth_2_503_line,
        ),
        (
            "requirement chain depth 2 404",
            &requirement_depth_2_404,
            Some(1),
            &[],
            Verdict::Failed,
            requirement_404_reason,
        ),
        ("header pinned 503", &header_pin_503, Some(1), &[], Verdict::Broken, header_pin_503_line),
        ("header pinned 404", &header_pin_404, Some(1), &[], Verdict::Failed, &header_pin_404_reason),
        ("header module 503", &header_module_503, Some(1), &[], Verdict::Broken, header_module_503_line),
        ("header module 404", &header_module_404, Some(1), &[], Verdict::Broken, header_module_404_line),
        ("header pattern pinned 503", &header_pattern_503, Some(1), &[], Verdict::Broken, header_pattern_503_line),
        ("header pattern pinned 404", &header_pattern_404, Some(1), &[], Verdict::Failed, &header_pattern_404_reason),
        (
            "header pattern module 404",
            &header_pattern_module_404,
            Some(1),
            &[],
            Verdict::Broken,
            header_pattern_module_404_line,
        ),
        ("proxy i/o timeout", &proxy_timeout, Some(1), &[], Verdict::Broken, proxy_timeout_line),
        ("proxy 503", &proxy_503, Some(1), &[], Verdict::Broken, proxy_503_line),
        ("plain module 404", &plain_404, Some(1), &[], Verdict::Broken, plain_404_line),
        ("plain module 410", &plain_410, Some(1), &[], Verdict::Broken, plain_410_line),
        ("direct mode host unresolved", &direct, Some(1), &[], Verdict::Broken, direct_line),
        ("direct mode connect failed", &connect, Some(1), &[], Verdict::Broken, connect_line),
        ("direct mode ssh timed out", &ssh, Some(1), &[], Verdict::Broken, ssh_line),
        ("direct mode ssh unresolved", &ssh_unresolved, Some(1), &[], Verdict::Broken, ssh_unresolved_line),
        ("a proxy client's own dead port", client, Some(1), &[], Verdict::Failed, ""),
        ("a test's own wrapper-shaped line", own_wrapper, Some(1), &[], Verdict::Failed, ""),
        ("a test's own column-0 wrapper line", own_column_zero, Some(1), &[], Verdict::Failed, ""),
        (
            "the first tab-led line under the git wrapper is the reason",
            &after_git,
            Some(1),
            &[],
            Verdict::Broken,
            "fatal: repository 'https://example.com/dep/' not found",
        ),
        ("not go's wrapper", not_wrapper, Some(1), &[], Verdict::Failed, ""),
        ("the earlier line is the reason", &earlier, Some(1), &[], Verdict::Broken, proxy_503_line),
        ("broken_when", &fixture, Some(0), &broken_when, Verdict::Broken, refused),
        ("signal", OK_JSON, None, &[], Verdict::Broken, "the run was killed by a signal"),
        ("proxy 401", &p401, Some(1), &[], Verdict::Broken, p401_line),
        ("proxy 403", &p403, Some(1), &[], Verdict::Broken, p403_line),
        ("proxy 407", &p407, Some(1), &[], Verdict::Broken, p407_line),
        ("proxy 429", &p429, Some(1), &[], Verdict::Broken, p429_line),
        ("pinned dns", &pin_dns, Some(1), &[], Verdict::Broken, pin_dns_line),
        ("pinned tls", &pin_tls, Some(1), &[], Verdict::Broken, pin_tls_line),
        ("pinned 503", &pin_503, Some(1), &[], Verdict::Broken, pin_503_line),
        ("pinned 403", &pin_403, Some(1), &[], Verdict::Broken, pin_403_line),
        ("pinned 404", &pin_404, Some(1), &[], Verdict::Failed, &pin_404_reason),
        ("pinned 410", &pin_410, Some(1), &[], Verdict::Failed, &pin_410_reason),
        ("go pinned dns", &go_pin, Some(1), &[], Verdict::Broken, go_pin_line),
        ("chain pinned 503", &pin_chain, Some(1), &[], Verdict::Broken, pin_chain_line),
        ("own column-0 pinned", own_pin, Some(1), &[], Verdict::Failed, ""),
        ("own dns", own_dns, Some(1), &[], Verdict::Failed, ""),
        ("own tls", own_tls, Some(1), &[], Verdict::Failed, ""),
        ("module dns", &mod_dns, Some(1), &[], Verdict::Broken, mod_dns_line),
        ("module tls", &mod_tls, Some(1), &[], Verdict::Broken, mod_tls_line),
        ("git auth", &git_auth, Some(1), &[], Verdict::Broken, git_auth_line),
        ("pinned git auth", &pin_git, Some(1), &[], Verdict::Broken, git_auth_line),
        ("git without stderr", &git_empty, Some(1), &[], Verdict::Broken, after_git_line),
        ("sumdb dns", &sum_dns, Some(1), &[], Verdict::Broken, sum_dns_line),
        ("sumdb go.mod tls", &sum_tls, Some(1), &[], Verdict::Broken, sum_tls_line),
        ("sumdb 404", &sum_404, Some(1), &[], Verdict::Broken, sum_404_line),
        ("sumdb 410", &sum_410, Some(1), &[], Verdict::Broken, sum_410_line),
        ("toolchain", &toolchain, Some(1), &[], Verdict::Broken, toolchain_line),
        ("checksum mismatch", &mismatch, Some(1), &[], Verdict::Failed, mismatch_reason),
        ("missing-package sumdb 404", &missing_sum_404, Some(1), &[], Verdict::Broken, missing_sum_404_line),
        ("missing-package 503", &missing_503, Some(1), &[], Verdict::Broken, missing_503_line),
        ("missing-package dns", &missing_dns, Some(1), &[], Verdict::Broken, missing_dns_line),
        ("own missing-package sumdb 404", &own_missing_sum_404, Some(1), &[], Verdict::Failed, ""),
        ("go missing-package sumdb 404", &go_missing_sum_404, Some(1), &[], Verdict::Broken, &go_missing_sum_404_line),
        (
            "chain missing-package sumdb 404",
            &chain_missing_sum_404,
            Some(1),
            &[],
            Verdict::Broken,
            &chain_missing_sum_404_line,
        ),
        ("requirement chain git", &requirement_git, Some(1), &[], Verdict::Broken, git_auth_line),
        ("own tab-led pinned", own_tab_pin, Some(1), &[], Verdict::Failed, ""),
        ("own # line then pinned", own_hash_pin, Some(1), &[], Verdict::Failed, ""),
        ("position then pattern", &position_pattern, Some(1), &[], Verdict::Failed, &position_pattern_reason),
        ("go: pattern pinned 503", &go_pattern_pin, Some(1), &[], Verdict::Broken, go_pattern_pin_line),
        ("go: pattern pinned 404", &go_pattern_pin_404, Some(1), &[], Verdict::Failed, &go_pattern_pin_404_reason),
        ("own requires then tab-led pinned", own_requires_pin, Some(1), &[], Verdict::Failed, ""),
        ("go: replaced 503", &go_replaced_503, Some(1), &[], Verdict::Broken, &go_replaced_503_line),
        ("go: replaced 404", &go_replaced_404, Some(1), &[], Verdict::Failed, &go_replaced_404_reason),
        ("go: replaced folder read", &go_replaced_folder, Some(1), &[], Verdict::Broken, &go_replaced_folder_line),
        ("requirement chain replaced 503", &requirement_replaced_503, Some(1), &[], Verdict::Broken, replaced_503),
        (
            "requirement chain replaced 404",
            &requirement_replaced_404,
            Some(1),
            &[],
            Verdict::Failed,
            requirement_404_reason,
        ),
        (
            "requirement chain replaced folder read",
            &requirement_replaced_folder,
            Some(1),
            &[],
            Verdict::Broken,
            replaced_folder,
        ),
        ("header replaced 503", &header_replaced_503, Some(1), &[], Verdict::Broken, replaced_503),
        ("header replaced 404", &header_replaced_404, Some(1), &[], Verdict::Failed, &header_replaced_404_reason),
        ("header replaced folder read", &header_replaced_folder, Some(1), &[], Verdict::Broken, replaced_folder),
        ("import chain replaced 503", &import_replaced_503, Some(1), &[], Verdict::Broken, &import_replaced_503_line),
        (
            "import chain replaced 404",
            &import_replaced_404,
            Some(1),
            &[],
            Verdict::Failed,
            "the build failed: go: example.com/m imports",
        ),
        (
            "import chain replaced folder read",
            &import_replaced_folder,
            Some(1),
            &[],
            Verdict::Broken,
            &import_replaced_folder_line,
        ),
        ("toolchain 404", &toolchain_404, Some(1), &[], Verdict::Broken, toolchain_404_line),
        ("toolchain 410", &toolchain_410, Some(1), &[], Verdict::Broken, toolchain_410_line),
        ("toolchain not available", &toolchain_absent, Some(1), &[], Verdict::Broken, toolchain_absent_line),
        ("go: pinned 404 guard", &go_pin_404, Some(1), &[], Verdict::Failed, &go_pin_404_reason),
    ];
    for (name, output, exit_code, broken_when, verdict, reason) in rows {
        let expected = Outcome { verdict, reason: reason.to_string(), exit_code };
        let log = RunLog::text(output);
        assert_eq!(go_verdict(&log, &read_tests(&log), exit_code, broken_when), expected, "{name}");
    }
}
