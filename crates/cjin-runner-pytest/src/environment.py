"""Warm the interpreter's own imports, without enabling pytest's assertion rewrite cache."""
import importlib.util
import os
import sys

top = os.getcwd() + os.sep


def warm_environment():
    """Cache only imported environment sources, in Jin's private folder, with source hash validation."""
    import pytest

    if not sys.pycache_prefix or os.path.isfile(importlib.util.cache_from_source(pytest.__file__)):
        return
    import py_compile

    for module in tuple(sys.modules.values()):
        if not issubclass(type(module), type(sys)):
            continue
        path = vars(module).get("__file__")
        if not isinstance(path, str) or not path.endswith(".py") or not os.path.isabs(path) or path.startswith(top):
            continue
        try:
            cache = importlib.util.cache_from_source(path)
            if cache.startswith(sys.pycache_prefix + os.sep) and not os.path.isfile(cache):
                py_compile.compile(path, cfile=cache, doraise=True, invalidation_mode=py_compile.PycInvalidationMode.CHECKED_HASH)
        except (OSError, py_compile.PyCompileError):
            # The cache is optional. A read-only environment can still run from source.
            continue
