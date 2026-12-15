"""Write one complete record for the pytest runner."""
import json
import os

scan_owner = os.getpid()


def write_scans(destination, edges=(), probes=(), startup=(), listings=(), reports=None, environment=()):
    """Mark the end only after every import, finder probe and framework listing was written."""
    if os.getpid() != scan_owner:
        return
    with open(destination, "xb") as stream:
        stream.write(json.dumps(sorted(edges), separators=(",", ":")).encode() + b"\0")
        if environment:
            stream.write(b"E" + json.dumps(sorted(environment)).encode() + b"\0")
        if reports is not None:
            stream.write(b"P" + json.dumps(reports, separators=(",", ":")).encode() + b"\0")
        for candidate in probes:
            stream.write((b"S" if candidate in startup else b"T") + os.fsencode(candidate) + b"\0")
        for directory in listings:
            stream.write(b"L" + os.fsencode(directory) + b"\0")
        stream.write(b"done\0")
