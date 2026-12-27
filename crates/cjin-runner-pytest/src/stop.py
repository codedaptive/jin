"""End the run cleanly at the invocation's bound, when Jin is told to stop, or once one test passes its own limit, keeping what finished."""
import signal
import threading
import time

stopping = False
finishing = False
started_at = {}
clock = time.monotonic
nap = time.sleep
wall = time.time


def interrupt():
    if os.name == "nt":
        signal.raise_signal(signal.SIGINT)
    else:
        os.kill(os.getpid(), signal.SIGINT)


def watch_limits(spec):
    """`spec` is the bound in seconds since the epoch, then the limit on one test in seconds, each `none` when unset."""
    bound, limit = (None if word == "none" else float(word) for word in spec.split(","))
    if bound is None and limit is None or os.getpid() != scan_owner:
        return
    end = None if bound is None else clock() + (bound - wall())

    def write_stop(ended_by):
        with open(destination + ".stop", "w") as stream:
            stream.write(ended_by)

    def terminate(signum, frame):
        global stopping
        stopping = True
        write_stop("early")
        if not finishing:
            raise KeyboardInterrupt

    signal.signal(signal.SIGTERM, terminate)

    def watch():
        global stopping
        while not finishing:
            nap(0.05)
            if stopping:
                return
            now, node = clock(), active
            if (os.name == "nt" and os.path.exists(destination + ".told")) or (end is not None and now >= end):
                stopping = True
                ended_by = "early"
            elif limit is not None and node is not None and now - started_at.get(node, now) >= limit:
                stopping = True
                ended_by = "limit"
                with open(destination + ".failed", "a") as stream:
                    why = f"it ran past the {limit:.0f} s limit on one test and was stopped: the test is slow. Make it faster, or split it."
                    stream.write(json.dumps([node, "error", why, round(limit * 1000)]) + "\n")
            else:
                continue
            write_stop(ended_by)
            if not finishing:
                interrupt()
            return

    threading.Thread(target=watch, daemon=True).start()
