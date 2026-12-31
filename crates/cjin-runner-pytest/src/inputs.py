"""Keep finder probes and distinguish framework scans from listings made by tests."""

import importlib.machinery

destination = sys.argv.pop(1)
limits = sys.argv.pop(1)
selected_path = sys.argv.pop(1)
with open(selected_path, encoding="utf-8", newline="\n") as selection:
    selected_nodes = {line.rstrip("\n") for line in selection}
owner_path = destination + ".owner"
try:
    owner_fd = os.open(owner_path, os.O_CREAT | os.O_EXCL | os.O_WRONLY)
except FileExistsError:
    with open(owner_path, encoding="ascii") as owner:
        if owner.read() != str(scan_owner):
            scan_owner = None
else:
    with os.fdopen(owner_fd, "w", encoding="ascii") as owner:
        owner.write(str(scan_owner))
probes = set()
startup = set()
framework = set()
explicit = set()
finder = importlib.machinery.FileFinder
original = finder.find_spec


def observe(event, args):
    if event not in ("os.listdir", "os.scandir"):
        return
    path = args[0] if args else None
    if isinstance(path, int):
        return
    path = os.path.abspath(os.fsdecode(path or "."))
    if not path.startswith(top):
        return
    caller = sys._getframe(1)
    module = caller.f_globals.get("__name__")
    name = caller.f_code.co_name
    if caller.f_code is finder._fill_cache.__code__ or (
        module == "_pytest.pathlib" and name == "scandir"
        and caller.f_back is not None
        and caller.f_back.f_globals.get("__name__") in ("_pytest.main", "_pytest.python")
    ):
        framework.add(path)
    else:
        explicit.add(path)


def find_spec(self, fullname, target=None):
    """Probe candidates hidden by FileFinder's cached listing in loader order."""
    spec = original(self, fullname, target)
    folder = os.path.abspath(self.path)
    if (folder + os.sep).startswith(top):
        base = os.path.join(folder, fullname.rpartition(".")[2])
        for stem in (os.path.join(base, "__init__"), base):
            for suffix, _ in self._loaders:
                candidate = stem + suffix
                if spec and candidate == spec.origin:
                    return spec
                # The evaluator checks these paths once. No extra system call inside the traced interpreter.
                probes.add(candidate)
    return spec


sys.addaudithook(observe)
finder.find_spec = find_spec
import platform
import pytest

warm_environment()


sys.addaudithook(case_input)


class SelectedNode(CaseReports):
    """Pytest asks about siblings only after accepting the requested path and its parents."""

    @pytest.hookimpl(tryfirst=True)
    def pytest_collectstart(self, collector):
        """Pytest and the parent conftests usually make the same probes across many tests."""
        if isinstance(collector, pytest.Module) and not startup:
            startup.update(probes)

    @pytest.hookimpl(tryfirst=True)
    def pytest_collection_modifyitems(self, session, config, items):
        kept = []
        deselected = []
        for item in items:
            if item.nodeid in selected_nodes:
                kept.append(item)
            else:
                deselected.append(item)
        items[:] = kept
        if deselected:
            config.hook.pytest_deselected(items=deselected)

    @pytest.hookimpl(tryfirst=True)
    def pytest_ignore_collect(self, collection_path, config):
        requested = os.path.abspath(sys.argv[-1].split("::", 1)[0])
        path = os.path.abspath(collection_path)
        if path != requested and not requested.startswith(path + os.sep):
            return True
        return None


watch_limits(limits)
try:
    sys.exit(pytest.main(sys.argv[1:], plugins=[SelectedNode()]))
finally:
    finishing = True
    write_scans(
        destination, probes, startup, framework - explicit, results(), session_reads,
        versions={"python": platform.python_version(), "pytest": pytest.__version__},
    )
