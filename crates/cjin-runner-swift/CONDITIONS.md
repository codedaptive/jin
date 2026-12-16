# cjin-runner-swift

Implementation. The shared suite in `cjin-runner-contract/tests/` covers it beside `cjin-runner-cargo`,
`cjin-runner-pytest` and `runner-fake`.

| Public operation | Condition | Test |
|---|---|---|
| `Runner::list, run` | A package's XCTest class and Swift Testing function are listed (`swift test list --test-product`, one test target built) and run by exact id (`swift test --test-product --filter`); an unknown id is rejected; a listing of one file names only its tests; a result's group holds the files the test target is built from. | `cjin-runner-contract: swift_lists_and_runs_xctest_and_swift_testing_by_exact_id` |
| `Runner::run` | An unseen reader refuses; a lost record is a tracer fault; a tracer that cannot start stops the run. | `cjin-runner-contract: swift_lists_and_runs_xctest_and_swift_testing_by_exact_id` |
| `file_of`, `filter` | A listed test's file is the one declaring its type or function; filters are exact. | `cjin-runner-contract: a_listed_test_is_found_in_the_file_that_declares_it` |
| `Package::from_dump, closure, sources` | Targets, folders, dependencies within the package, the files a test target is built from. | `a_package_description_gives_each_target_its_folder_and_dependencies` |
| `xctest`, `testing` | XCTest console lines and Swift Testing's xUnit file give each test its end. | `xctest_lines_and_the_swift_testing_xunit_file_give_each_test_its_end` |
