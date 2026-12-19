"""Keep case diagnostics separate from the complete process trace."""
reports = {}
skipped_collectors = {}
subtests_failed = {}
active = None
case_reads = {}


def case_input(event, args):
    """Attribute local reads for feedback only. Selection uses the unfiltered trace."""
    if active is None or event not in ("open", "os.listdir", "os.scandir") or not args:
        return
    if not isinstance(args[0], (bytes, str)):
        return
    path = os.path.abspath(os.fsdecode(args[0]))
    if path.startswith(top):
        case_reads[active].add(path[len(top):].replace(os.sep, "/"))


class CaseReports:
    def pytest_collectreport(self, report):
        if report.skipped:
            skipped_collectors[report.nodeid] = report.longreprtext

    def pytest_sessionfinish(self, session, exitstatus):
        if exitstatus == pytest.ExitCode.NO_TESTS_COLLECTED and selected_nodes and collection_skips().keys() == selected_nodes:
            session.exitstatus = pytest.ExitCode.OK

    def pytest_runtest_logstart(self, nodeid, location):
        global active
        active = nodeid
        started_at[nodeid] = clock()
        case_reads[nodeid] = set()

    def pytest_runtest_logfinish(self, nodeid, location):
        global active
        active = None

    def pytest_runtest_logreport(self, report):
        """Save every phase so teardown errors cannot be mistaken for passes. A subtest is no phase: its failure fails
        its test."""
        if type(report).__name__.lower() == "subtestreport":
            if report.failed:
                subtests_failed[report.nodeid] = subtests_failed.get(report.nodeid, "") + "\n" + report.longreprtext
                if os.getpid() == scan_owner:
                    with open(destination + ".failed", "a") as stream:
                        stream.write(json.dumps([report.nodeid, "fail", report.longreprtext, round(report.duration * 1000)]) + "\n")
            return
        status = phase_status(report)
        text = report.longreprtext
        if hasattr(report, "wasxfail"):
            text += "\n" + str(report.wasxfail)
        text += "".join(f"\n{label}\n{body}" for label, body in report.sections)
        phases = reports.setdefault(report.nodeid, [])
        phases.append((report.when, status, text, report.duration))
        if status in ("failed", "error") and os.getpid() == scan_owner:
            with open(destination + ".failed", "a") as stream:
                outcome = "fail" if status == "failed" else "error"
                stream.write(json.dumps([report.nodeid, outcome, text, round(report.duration * 1000)]) + "\n")


def phase_status(report):
    if hasattr(report, "wasxfail"):
        if report.when == "setup":
            return "skipped" if str(report.wasxfail).startswith("[NOTRUN]") else "xfailed"
        return "passed" if report.when == "call" else "error"
    return "error" if report.failed and report.when != "call" else report.outcome


def collection_skips():
    rows = {}
    for collector, text in skipped_collectors.items():
        for node in selected_nodes.difference(reports):
            if node.startswith((collector + "::", collector + "/")):
                rows[node] = ("skipped", text, 0, [])
    return rows


def results():
    """Invalid or repeated phase sequences force an isolated retry; the test a stop cut short has no result. A failed
    call stays a failure whatever its teardown. Phase and collection skips produce rows."""
    rows = collection_skips()
    for node, phases in reports.items():
        names, statuses, texts, times = zip(*phases)
        if stopping is not None and names in (("setup",), ("setup", "call")):
            continue
        if names not in (("setup", "call", "teardown"), ("setup", "teardown")):
            return {}
        if "failed" in statuses:
            outcome = "fail"
        elif "error" in statuses:
            outcome = "error"
        elif "xfailed" in statuses and set(statuses) <= {"passed", "xfailed"}:
            outcome = "pass"
        elif "skipped" in statuses and set(statuses) <= {"passed", "skipped"}:
            outcome = "skipped"
        elif len(names) == 3 and set(statuses) == {"passed"}:
            outcome = "pass"
        else:
            return {}
        text = "\n".join(filter(None, texts))
        if node in subtests_failed and outcome in ("pass", "skipped"):
            outcome, text = "fail", (text + subtests_failed[node]).strip()
        rows[node] = (outcome, text, round(sum(times) * 1000), sorted(case_reads.get(node, ())))
    return rows
