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


def observe_session(names):
    """Keep login values out of snapshots and children until Python asks for one by name."""
    pending = {name: os.environ.pop(name) for name in names if name in os.environ}
    reads = set()
    # Even a cleared process can acquire platform keys after exec. Only a
    # missing key can come from the login. A bulk copy visits existing keys.
    mapping = type(os.environ)
    lookup = mapping.__getitem__
    assign = mapping.__setitem__
    remove = mapping.__delitem__

    def key_name(key):
        return os.fsdecode(key) if isinstance(key, bytes) else key

    def getitem(env, key):
        try:
            return lookup(env, key)
        except KeyError:
            if env is not os.environ and env is not getattr(os, "environb", None):
                raise
            name = key_name(key)
            if name.isascii():
                reads.add(name)
            if name not in pending:
                raise
            assign(os.environ, name, pending.pop(name))
            return lookup(env, key)

    def setitem(env, key, value):
        assign(env, key, value)
        if env is os.environ or env is getattr(os, "environb", None):
            pending.pop(key_name(key), None)

    def delitem(env, key):
        if env is os.environ or env is getattr(os, "environb", None):
            name = key_name(key)
            if name in names:
                reads.add(name)
                if name in pending:
                    del pending[name]
                    return
        remove(env, key)

    mapping.__getitem__ = getitem
    mapping.__setitem__ = setitem
    mapping.__delitem__ = delitem
    return reads
