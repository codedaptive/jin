"""Describe this interpreter and the installed modules on its ordered search path."""
import os
import sys

# Keep the worktree from shadowing modules used by the measurement itself.
layout = [os.path.realpath(p or ".") for p in sys.path]
top = os.path.realpath(".")
sys.path[:] = [p for p in layout if not (p == top or p.startswith(top + os.sep))]
import hashlib
import json
import sysconfig
import stat

digest = hashlib.sha256()


def add(value):
    digest.update(json.dumps(value, separators=(",", ":")).encode() + b"\0")


def content(path):
    with open(path, "rb") as stream:
        for block in iter(lambda: stream.read(65536), b""):
            digest.update(block)
    digest.update(b"\0")


def external(path):
    return path != top and not path.startswith(top + os.sep)


def relative(path):
    return path if external(path) else "<repo>/" + os.path.relpath(path, top)


add((sys.version, sys.executable, sys.prefix, sys.base_prefix, [relative(p) for p in layout]))
content(sys.executable)
roots = {os.path.realpath(sysconfig.get_path(key)) for key in ("stdlib", "platstdlib", "purelib", "platlib")}
roots.update(p for p in layout if os.path.basename(p) in ("site-packages", "dist-packages"))
roots = sorted(p for p in roots if external(p) and os.path.isdir(p))
add(roots)


def failed(error):
    raise error


# RECORD covers installed distributions. Include metadata for manual edits and
# unowned files too, including the names of potential new shadow modules.
for root in sorted(set(roots + [p for p in layout if external(p)])):
    add(root)
    if os.path.isfile(root):
        content(root)
        continue
    if not os.path.isdir(root):
        add(None)
        continue
    if root not in roots:
        # An arbitrary user path can be an ancestor of this checkout. Only
        # its immediate import candidates and installed records belong here.
        add(sorted(n for n in os.listdir(root) if n != "__pycache__"))
        for name in sorted(os.listdir(root)):
            record = os.path.join(root, name, "RECORD")
            if name.endswith(".dist-info") and os.path.isfile(record):
                content(record)
        continue
    for folder, dirs, files in os.walk(root, onerror=failed):
        dirs[:] = sorted(d for d in dirs if d != "__pycache__" and os.path.join(folder, d) not in roots)
        add((folder, dirs))
        for name in sorted(files):
            path = os.path.join(folder, name)
            info = os.lstat(path)
            add((name, info.st_mode, info.st_size, info.st_mtime_ns))
            if stat.S_ISLNK(info.st_mode):
                # Homebrew links individual installed files out of site-packages.
                add(os.readlink(path))
                try:
                    target = os.stat(path)
                except FileNotFoundError:
                    add(None)
                    continue
                add((target.st_mode, target.st_size, target.st_mtime_ns))
            if name in ("RECORD", "METADATA", "PKG-INFO") or name.endswith(".pth"):
                content(path)
print(json.dumps([digest.hexdigest(), roots]))
