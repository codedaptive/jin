# Tensile workspace targets: test-one, test-group, check, test, accept and script-test (mortar's, 2026-11-20). A make
# file named in MAKEFILES may add its own targets beside them.
CARGO ?= cargo
.PHONY: test-one test-group check test accept script-test

# Three test groups: GROUP=unit (default), integration or validation; scripts/test_one.sh says what each runs.
GROUP ?= unit
test-one:
	@CARGO="$(CARGO)" CARGO_TEST_ARGS="$(CARGO_TEST_ARGS)" sh "$(CURDIR)/scripts/test_one.sh" "$(DIR)" "$(GROUP)"

test-group:
	@rc=0; for d in crates/*/; do [ -f "$$d/Cargo.toml" ] || continue; \
	  CARGO="$(CARGO)" sh "$(CURDIR)/scripts/test_one.sh" "$${d%/}" "$(GROUP)" || rc=1; \
	done; exit $$rc

check:
	$(CARGO) check --workspace --all-targets

# Checks test_one.sh's path handling (scripts/test_one_tests.sh); calls no cargo and runs no test.
script-test:
	@sh "$(CURDIR)/scripts/test_one_tests.sh"

test:
	@$(MAKE) --no-print-directory test-group GROUP=$(GROUP)

# The acceptance drive (mission, Done), on throwaway repositories: builds ccjin, runs the cli package's ignored tests in
# the test target accept (crates/cli/tests/accept) one at a time, and prints the report at $(ACCEPT_REPORT). Exits
# with cargo test's status, or 1 when the Windows item fails. Its last item, "Windows run green at the commit", is
# scripts/windows_run.sh at the checkout's HEAD (PLAN-finish-jin step 1); it adds its line to the report. make accept
# is the orchestrator's (S-76: Done).
ACCEPT_REPORT ?= $(CURDIR)/target/accept/report.txt
accept:
	$(CARGO) build -p cli --bins
	@mkdir -p "$(dir $(ACCEPT_REPORT))"; rm -f "$(ACCEPT_REPORT)"
	@rc=0; ACCEPT_REPORT="$(ACCEPT_REPORT)" $(CARGO) test -p cli --test accept -- --ignored --test-threads=1 || rc=$$?; \
	  head=$$(git rev-parse HEAD); wrc=0; sh "$(CURDIR)/scripts/windows_run.sh" "$$head" || wrc=$$?; \
	  if [ $$wrc = 0 ]; then verdict=PASS; else verdict=FAIL; [ $$rc != 0 ] || rc=1; fi; \
	  echo "windows: Windows run green at the commit $$head: $$verdict" >> "$(ACCEPT_REPORT)"; \
	  if [ -f "$(ACCEPT_REPORT)" ]; then cat "$(ACCEPT_REPORT)"; else echo "accept: no report at $(ACCEPT_REPORT)"; fi; \
	  exit $$rc

ifeq ($(GROUP),unit)
ZONE_TEST = $(CARGO) test --workspace --lib -- --skip integration::
else
ZONE_TEST = $(MAKE) --no-print-directory test-group GROUP=$(GROUP)
endif
