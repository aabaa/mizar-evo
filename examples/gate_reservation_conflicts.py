"""Run with python3 examples/gate_reservation_conflicts.py. Synthetic data only.

#373 checks isolation before inventory. TD33 illustrates the surrounding hold.
The launch subset follows runhost/run-launch.py (muse-orchestration 93e8de908).
cpu and path are assignment context. Reservation, phases and tree observations
are invented, on one boot's monotonic clock. Verification occupies its tick.
No result grants clearance or changes a reservation.
"""

import json


def example(number, start):
    launch = dict(version=1, state="launched", run_id=f"run-{number}",
                  boot_id="boot-a", pid=100 * number, start_ticks=str(start + 1))
    # Complete synthetic census including a child and grandchild (pid, start_ticks).
    descendants = [(launch["pid"] + i, str(start + i + 1)) for i in (1, 2)]
    return dict(launch=launch, cpu=str(number), path=f"/work/{number}",
                resource="host-build", reservation="acquired", reserved=start,
                preflight=start + 2, inventory=start + 4, full=start + 6,
                postflight=start + 8, wrapper_exit=start + 9, descendants=descendants,
                terminal=dict(root=launch.copy(), exited=descendants.copy(),
                              orphan=False, verified=start + 12))


def interval(run):
    launch = run.get("launch") or {}
    end = run.get("terminal") or {}
    span = dict(run_id=launch.get("run_id"), resource=run.get("resource"),
                cpu=run.get("cpu"), path=run.get("path"),
                reserved=None, verified=None)
    if run.get("reservation") == "failed":
        return span, "reservation acquisition failed"
    if run.get("reservation") != "acquired":
        return span, "no confirmed reservation"
    start = run.get("reserved")
    if type(start) is not int or start < 0:
        return span, "missing or invalid reservation time"
    span["reserved"] = start
    if not all(isinstance(s, str) and s.strip() for s in
               (span["resource"], span["run_id"], launch.get("boot_id"))):
        return span, "missing resource or launch identity"
    if (type(launch.get("version")) is not int or launch["version"] != 1
            or launch.get("state") != "launched"):
        return span, "unconfirmed launch"
    if not end:
        return span, "wrapper exit alone" if run.get("wrapper_exit") is not None else "no terminal"
    if end.get("root") != launch:
        return span, "launch identity changed (possible PID reuse)"
    if end.get("orphan") is not False:
        return span, "orphan or unknown ancestry"
    phases = ("preflight", "inventory", "full", "postflight", "wrapper_exit")
    times = [start, *(run.get(key) for key in phases), end.get("verified")]
    if any(type(t) is not int for t in times):
        return span, "missing or invalid phase or verification time"
    if any(a >= b for a, b in zip(times, times[1:])):
        return span, "inconsistent clock or phase order"
    children = run.get("descendants")
    if not isinstance(children, list) or end.get("exited") != children:
        return span, "missing or changed descendant identity"
    seen = set()
    earliest, latest = start, run["preflight"]
    for process in [(launch.get("pid"), launch.get("start_ticks")), *children]:
        if not isinstance(process, tuple) or len(process) != 2:
            return span, "incomplete process identity"
        pid, ticks = process
        if type(pid) is not int or pid <= 0 or pid in seen:
            return span, "missing or reused PID"
        if not (isinstance(ticks, str) and len(ticks) <= len(str(latest))
                and ticks.isascii() and ticks.isdecimal() and earliest <= int(ticks) <= latest):
            return span, "invalid process start ticks"
        if not seen:
            earliest, latest = int(ticks), run["wrapper_exit"]
        seen.add(pid)
    span["verified"] = end["verified"]
    return span, None


def compare(left, right):
    a, first = interval(left)
    b, second = interval(right)
    result = dict(intervals=[a, b], outcome="unknown")
    if first or second:
        result["reason"] = ", ".join(f"{side}: {why}" for side, why in
                                     (("left", first), ("right", second)) if why)
        return result
    left_pids, right_pids = [
        {run["launch"]["pid"], *(pid for pid, _ in run["descendants"])}
        for run in (left, right)
    ]
    if left["launch"]["boot_id"] != right["launch"]["boot_id"]:
        result.update(reason="incomparable boot clocks")
    elif a["run_id"] == b["run_id"]:
        result.update(reason="ambiguous run identity")
    elif left_pids & right_pids:
        result.update(reason="ambiguous or reused PID")
    elif a["resource"] != b["resource"]:
        result.update(outcome="disjoint", reason="different exclusive resources")
    elif a["verified"] < b["reserved"] or b["verified"] < a["reserved"]:
        result.update(outcome="disjoint", reason="verified before the other reservation")
    else:
        result.update(outcome="conflict", reason="same exclusive resource",
                      overlap=[max(a["reserved"], b["reserved"]), min(a["verified"], b["verified"])])
    return result


if __name__ == "__main__":
    a = example(1, 10)
    later = example(2, 23)
    end = a["terminal"]
    for label, tick in [("before preflight", 11), ("before inventory", 13),
                        ("inventory", 15), ("full", 17), ("postflight", 18),
                        ("after wrapper exit", 21), ("verification tick", 22)]:
        print(json.dumps(dict(case=label, **compare(a, example(2, tick)))))
    for label, changes in [
        ("after verification", {}),
        ("wrapper only", dict(terminal=None)),
        ("missing terminal", dict(wrapper_exit=None, terminal=None)),
        ("grandchild unverified", dict(terminal=dict(end, exited=end["exited"][:1]))),
        ("PID reuse", dict(terminal=dict(end, root=dict(a["launch"], start_ticks="12")))),
        ("clock reversal", dict(full=13)),
        ("orphan", dict(terminal=dict(end, orphan=True))),
        ("no reservation", dict(reservation=None, reserved=None)),
        ("acquisition failed", dict(reservation="failed", reserved=None)),
    ]:
        print(json.dumps(dict(case=label, **compare(dict(a, **changes), later))))
    other = dict(example(2, 11), resource="other-build")
    print(json.dumps(dict(case="other resource", **compare(a, other))))
