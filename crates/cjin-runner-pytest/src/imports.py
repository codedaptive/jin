"""Observe the local modules each import actually resolves, including cache hits."""
import builtins
from functools import lru_cache

edges = set()
original_import = builtins.__import__
original_module = importlib.import_module


def local(filename):
    """Resolve relative names against the working directory at the time of the import."""
    if not isinstance(filename, str) or filename.startswith("<"):
        return None
    return local_absolute(filename if os.path.isabs(filename) else os.path.abspath(filename))


@lru_cache(maxsize=None)
def local_absolute(filename):
    """Cache only paths whose meaning survives a change of directory."""
    if not filename.startswith(top):
        return None
    path = os.path.abspath(filename)
    if path.startswith(top):
        return path[len(top):].replace(os.sep, "/")


def link(source, module):
    """Record only imports between distinct local files."""
    if issubclass(type(module), type(sys)):
        filename = vars(module).get("__file__")
        target = local(filename)
        if target and source != target:
            edges.add((source, target))


def observe_import(name, globals=None, locals=None, fromlist=(), level=0):
    """Resolve the requested name even when __import__ returns a parent package."""
    result = original_import(name, globals, locals, fromlist, level)
    filename = globals.get("__file__") if isinstance(globals, dict) else None
    if not isinstance(filename, str):
        filename = sys._getframe(1).f_code.co_filename
    source = local(filename)
    if not source:
        return result
    absolute = name
    if level:
        package = (globals or {}).get("__package__")
        if not package:
            return result
        absolute = importlib.util.resolve_name("." * level + name, package)
    module = sys.modules.get(absolute)
    if name:
        link(source, module)
    if isinstance(fromlist, (list, tuple)) and issubclass(type(module), type(sys)):
        for member in fromlist:
            child = sys.modules.get(f"{absolute}.{member}")
            if child is not None and vars(module).get(member) is child:
                link(source, child)
    return result


def observe_module(name, package=None):
    """Include explicit importlib imports such as modules with hyphenated names."""
    result = original_module(name, package)
    source = local(sys._getframe(1).f_code.co_filename)
    if source:
        link(source, result)
    return result


builtins.__import__ = observe_import
importlib.import_module = observe_module
