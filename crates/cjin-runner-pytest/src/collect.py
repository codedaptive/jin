"""Collect with pytest's normal search path, even when test folders reuse a filename."""

import json

try:
    import pytest
    from _pytest.pathlib import fnmatch_ex
except ModuleNotFoundError as error:
    if not (error.name or "").startswith(("pytest", "_pytest")):
        raise
    print("CJIN_TOOL_MISSING pytest")
    sys.exit(1)

warm_environment()


def eligible(session, arg):
    config = session.config
    path = config.invocation_params.dir / arg.partition("::")[0]
    boundary = config.invocation_params.dir / runner_root
    if boundary not in path.parents:
        return True
    for candidate in (path, *path.parents):
        if candidate == boundary:
            break
        hooks = session.gethookproxy(candidate)
        if hooks.pytest_ignore_collect(collection_path=candidate, config=config):
            return False
    if path.suffix == ".py" and path.is_file():
        return any(fnmatch_ex(pattern, path) for pattern in config.getini("python_files"))
    return True


class Inventory:
    @pytest.hookimpl(tryfirst=True)
    def pytest_collection(self, session):
        args = session.config.args
        args[:] = [arg for arg in args if eligible(session, arg)]

    def pytest_collectreport(self, report):
        if report.failed:
            path = report.nodeid.partition("::")[0]
            print("CJIN_UNCOLLECTED", json.dumps({"path": path, "output": report.longreprtext}))

    @pytest.hookimpl(tryfirst=True)
    def pytest_collectstart(self, collector):
        """Separate bare test modules just as pytest separates bare conftest modules."""
        if not isinstance(collector, pytest.Module):
            return
        module_path = collector.path
        name = module_path.stem
        previous = getattr(sys.modules.get(name), "__file__", None)
        if (previous and os.path.basename(previous) == module_path.name
                and not module_path.with_name("__init__.py").is_file()
                and os.path.realpath(previous) != os.path.realpath(module_path)):
            del sys.modules[name]

    def pytest_collection_finish(self, session):
        """Emit only selected node ids, independently of verbosity and warnings."""
        for item in session.items:
            print("CJIN_NODE", item.nodeid)
        print("CJIN_COUNT", len(session.items))


status = pytest.main(sys.argv[1:], plugins=[Inventory()])
print("CJIN_ENV", json.dumps(sorted(session_reads)))
sys.exit(status)
