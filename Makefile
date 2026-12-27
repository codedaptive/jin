CARGO ?= cargo
.PHONY: test-one test-group check test accept script-test clean tingclean

# Three test groups: GROUP=unit (default), integration or validation; scripts/test_one.sh says what each runs.
GROUP ?= unit
ifeq ($(CODETEAM_LANDING),1)
TIER ?= rit
export TIER
endif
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

accept:
	$(CARGO) build --release -p cjin
	@mkdir -p "$(CURDIR)/crates/cjin-acceptance/target/fixtures"
	@CJIN_BIN="$${CARGO_TARGET_DIR:-$(CURDIR)/target}/release/cjin" $(MAKE) --no-print-directory test-one DIR=crates/cjin-acceptance GROUP=validation

clean:
	@c="$$(cd "$(CURDIR)" && pwd -P)" || exit 2; \
	w="$$(dirname "$$(dirname "$$c")")"; \
	req=0; case "$$(basename "$$w")|$$(basename "$$(dirname "$$w")")" in "wo|team-"*) req=1;; esac; \
	t="$${CARGO_TARGET_DIR:-$(CURDIR)/target}"; \
	case "$$t" in \
	  [A-Za-z]:[/\\]*) t="$$(printf '%s' "$$t" | tr '\\' /)"; \
	    case "$(CURDIR)" in /*) if command -v cygpath >/dev/null 2>&1; then t="$$(cygpath -u "$$t")"; fi;; esac;; \
	  /*) ;; \
	  *) t="$(CURDIR)/$$t";; \
	esac; \
	case "$$t" in "$(CURDIR)/cargo-target"|"$(CURDIR)/cargo-target/"*) tr=cargo-target;; *) tr=target;; esac; \
	set -- "$$t|$$tr" "$(CURDIR)/crates/cjin-acceptance/target|crates/cjin-acceptance/target"; \
	if [ "$$req" = 1 ] && [ "$$tr" = target ]; then set -- "$$@" "$(CURDIR)/cargo-target|cargo-target"; fi; \
	for pair in "$$@"; do \
	  f="$${pair%%|*}"; r="$${pair#*|}"; \
	  case "$$f" in *"/./"*|*"/."|*"/../"*|*"/..") echo "make clean: $$f is not a plain path; nothing removed" >&2; exit 2;; esac; \
	  case "$$f" in "$(CURDIR)/$$r"|"$(CURDIR)/$$r/"*) ;; *) echo "make clean: $$f is not this checkout's $$r folder; nothing removed" >&2; exit 2;; esac; \
	  if [ "$$r" = cargo-target ] && [ "$$req" != 1 ]; then echo "make clean: $$f is a shared cargo-target, not a request folder's; nothing removed" >&2; exit 2; fi; \
	  if [ -L "$$f" ]; then echo "make clean: $$f is a symlink; nothing removed" >&2; exit 2; fi; \
	  [ -d "$$f" ] || continue; \
	  p="$$(cd "$$f" && pwd -P)" || exit 2; \
	  case "$$p" in "$$c/$$r"|"$$c/$$r/"*) ;; *) echo "make clean: $$f resolves to $$p, not this checkout's $$r folder; nothing removed" >&2; exit 2;; esac; \
	done; \
	for pair in "$$@"; do \
	  f="$${pair%%|*}"; \
	  [ -d "$$f" ] || continue; \
	  $(CARGO) clean --manifest-path "$(CURDIR)/Cargo.toml" --target-dir "$$f" || exit 1; \
	done

tingclean:
	@c="$$(cd "$(CURDIR)" && pwd -P)" || exit 2; \
	w="$$(dirname "$$(dirname "$$c")")"; \
	case "$$(basename "$$w")|$$(basename "$$(dirname "$$w")")" in "wo|team-"*) ;; *) echo "make tingclean: $$c is not a request folder; nothing removed" >&2; exit 2;; esac; \
	i="$$c/.ccting"; \
	if [ -L "$$i" ]; then echo "make tingclean: $$i is a symlink; nothing removed" >&2; exit 2; fi; \
	ccting project remove "$$c" >/dev/null 2>&1 || true; \
	[ -d "$$i" ] || exit 0; \
	rm -r "$$i"

ifeq ($(GROUP),unit)
ZONE_TEST = $(CARGO) test --workspace --lib -- --skip integration::
else
ZONE_TEST = $(MAKE) --no-print-directory test-group GROUP=$(GROUP)
endif
