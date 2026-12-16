# cjin-runner-swift

Implementation. The shared suite in `cjin-runner-contract/tests/` covers it beside `cjin-runner-cargo`,
`cjin-runner-pytest` and `runner-fake`.

| Public operation | Condition | Test |
|---|---|---|
| `Runner::list, run` | A package's XCTest class (one test in an extension), Swift Testing function and parameterised function are listed (`swift test list --skip-build`) and run by exact id (`swift test --skip-build --filter`), untraced, as SwiftPM normally runs (ruling 59: no `--disable-sandbox`); an unknown id is unknown; a listing of one file names only its tests; a result's group holds the files the test target is built from; one argument failing fails the parameterised test; a file changed after the build leaves the run unrecorded; build output goes under Jin's state folder (`--scratch-path`), never the checkout's `.build`; `prepare`'s jobs reach `swift build --build-tests --jobs`; the untraced run is said once (`notes`). | `cjin-runner-contract: swift_lists_and_runs_xctest_and_swift_testing_untraced_by_exact_id` |
| `Runner::run_file` | A run of two tests keeps each verdict and only its own diagnostics, and both results cover the same group (`grouped::check_group`). | `cjin-runner-contract: swift_lists_and_runs_xctest_and_swift_testing_untraced_by_exact_id` |
| `Runner::list` | A listed test Ting cannot place refuses the listing, naming it (ruling 58). | `cjin-runner-contract: a_listed_test_ting_cannot_place_refuses_the_listing_naming_it` |
| `place`, `owner_and_name` | Ting places a test in the one file of its target that declares it (an extension's method in the extension's file); none or several is refused. | `ting_places_a_listed_test_in_the_one_file_of_its_target_that_declares_it` |
| `Package::from_describe, closure, sources, products_of` | From `swift package describe --type json`: each target's real module (c99name), folder, dependencies, products of other packages, and the files SwiftPM resolves it from (a new file git can see included, an ignored one not, resources too); `Package.resolved` is not among them. | `a_package_description_gives_each_target_its_module_and_what_it_is_built_from` |
| `xctest` | XCTest console lines give each test its end and only its own lines; a Linux id without its module is the listed id. | `xctest_lines_give_each_test_its_end_and_only_its_own_diagnostics` |
| `testing` | Swift Testing's xUnit file gives each test its end; a parameterised test's rows are one test that fails when one row failed. | `the_swift_testing_xunit_file_gives_each_test_its_end_and_a_parameterised_test_stays_one` |
| `Runner::list` | A listed id whose module is no test target's of the package refuses the listing. | `cjin-runner-contract: a_listed_id_no_test_target_explains_refuses_the_listing` |
| `Swift::new`, `scratch` | The jobs reach the build before the listing; each invocation holds a build folder of its own, so two at once never build into one. | `cjin-runner-contract: swift_lists_and_runs_xctest_and_swift_testing_untraced_by_exact_id` |
| `Runner::run` (`covered`) | A resource folder covers every file in it; a product is taken from the package its dependency names by identity; a declared `Package.resolved` is covered; a file of an outside package counts where it is declared | `cjin-runner-contract: what_a_swift_target_is_built_from_follows_swiftpm` |
| `Runner::run_file` | Ruling 73: a run that ends before every test ends keeps the failures XCTest reported | `cjin-runner-contract: swift_keeps_a_reported_failure_when_the_run_ends_early` |
| `Runner::list` | Ting is asked where the listed tests are declared once per test target, not once per test (ruling 70) | `cjin-runner-contract: swift_lists_and_runs_xctest_and_swift_testing_untraced_by_exact_id` |
| `places`, `units` | A target's sources follow its manifest's exclusions and listed sources (new-test); a local product dependency is a dependency of the unit (init) | `cjin: a_swift_test_file_is_never_placed_where_its_target_excludes_it` |
