"""Collect with pytest's normal search path, even when test folders reuse a filename."""

import json
import pytest

warm_environment()


class Inventory:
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
