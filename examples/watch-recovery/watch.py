"""Save one bounded cargo mizar watch process or read its reports offline."""

import hashlib
import json
from pathlib import Path
import re
import subprocess
import sys

COMMAND = ["cargo", "mizar", "watch", "--locked", "--offline", "--message-format", "json", "--count"]
USAGE = ("watch.py record DIR COUNT (--workspace | --package NAME)  or  "
         "watch.py (read | failure-runs) DIR  or  watch.py failure-context DIR ORDINAL "
         "(one-based watch.jsonl line of a failure)  or  "
         "watch.py error-diff DIR LEFT RIGHT (distinct one-based watch.jsonl failure lines)  or  "
         "watch.py error-search DIR TEXT (nonempty literal error substring)")


def selection(args):
    match args:
        case [count, "--workspace"]:
            pass
        case [count, "--package", name] if re.fullmatch(r"\w[\w-]*", name):
            pass
        case _:
            raise ValueError(USAGE)
    if not re.fullmatch(r"[1-9][0-9]*", count):
        raise ValueError(USAGE)
    return int(count), args[1:]


def record(directory, args):
    selection(args)
    directory.mkdir()
    argv = COMMAND + args
    digest = hashlib.sha256()
    with (directory / "watch.jsonl").open("xb") as log:
        with subprocess.Popen(argv, stdout=subprocess.PIPE) as child:
            try:
                for line in child.stdout:
                    digest.update(line)
                    log.write(line)
                    sys.stdout.buffer.write(line)
                    sys.stdout.buffer.flush()
            except BaseException:
                child.kill()
                raise
            code = child.wait()
    # Only a completed process gets a receipt. Bind scope and exit to the bytes read.
    digest.update(json.dumps([argv, code]).encode())
    receipt = dict(argv=argv, exit=code, sha256=digest.hexdigest())
    (directory / "run.json").write_bytes(json.dumps(receipt).encode() + b"\n")
    return code


def unique(pairs):
    obj = dict(pairs)
    if len(obj) != len(pairs):
        raise ValueError("duplicate JSON key")
    return obj


def report_error(line, scope):
    row = json.loads(line.decode(), object_pairs_hook=unique)
    header = dict(schema_version=1, kind="command_finished", command="watch")
    if (not isinstance(row, dict) or type(row.get("schema_version")) is not int
            or any(row.get(k) != v for k, v in header.items())
            or type(row.get("success")) is not bool or "error" not in row
            or row.keys() - header.keys() - {"success", "error", "sequents"}):
        raise ValueError("expected a v1 watch report")
    error = row["error"]
    if not row["success"]:
        if not isinstance(error, str) or not error.strip() or "sequents" in row:
            raise ValueError("invalid failure report")
        error.encode()  # Reject unpaired surrogates before printing any report.
        return error
    if error is not None:
        raise ValueError("unexpected error on success")
    if "sequents" in row:
        items = row["sequents"]
        if not isinstance(items, list) or not items:
            raise ValueError("expected sequent summaries")
        for item in items:
            if (not isinstance(item, dict)
                    or item.keys() != {"package", "target", "profile", "disposition", "method"}
                    or not all(isinstance(v, str) and v.strip().encode() for v in item.values())
                    or (scope[0] == "--package" and item["package"] != scope[1])):
                raise ValueError("invalid sequent summary")
    return None


def read(directory, *, failure_runs=False, failure=None, compare_with=None, fragment=None):
    receipt = (directory / "run.json").read_bytes()
    run = json.loads(receipt.decode(), object_pairs_hook=unique)
    if (not receipt.endswith(b"\n") or not isinstance(run, dict)
            or run.keys() != {"argv", "exit", "sha256"} or type(run["exit"]) is not int
            or not isinstance(run["argv"], list) or run["argv"][:len(COMMAND)] != COMMAND):
        raise ValueError("invalid watch receipt")
    argv, code = run["argv"], run["exit"]
    count, scope = selection(argv[len(COMMAND):])
    raw = (directory / "watch.jsonl").read_bytes()
    digest = hashlib.sha256(raw)
    digest.update(json.dumps([argv, code]).encode())
    if digest.hexdigest() != run["sha256"]:
        raise ValueError("watch capture mismatch")
    lines = raw.split(b"\n")
    if lines.pop() or len(lines) != count:
        raise ValueError("incomplete or extra reports")
    reports = [report_error(line, scope) for line in lines]
    if code != int(reports[-1] is not None):
        raise ValueError("watch exit disagrees with final report")
    for ordinal in (failure, compare_with):
        if ordinal is not None and (ordinal > count or reports[ordinal - 1] is None):
            raise ValueError("ordinal must identify a failed watch.jsonl report")

    print(*scope, f"(watch exit {code})")
    if fragment is not None:
        print("run sha256", run["sha256"])
        print("search", json.dumps(fragment), "| zero-based Unicode code points, end exclusive")
        starts = [error.find(fragment) if error is not None else -1 for error in reports]
        for i, (error, start) in enumerate(zip(reports, starts)):
            line = f"watch.jsonl:{i + 1}"
            if start < 0:
                print(line, "success" if error is None else "failure without match")
                continue
            if i == 0 or starts[i - 1] < 0:
                print("previous change", f"watch.jsonl:{i} -> {line}" if i else "none")
            while start >= 0:
                end = start + len(fragment)
                print(line, f"error[{start}:{end}]", json.dumps(error[start:end], ensure_ascii=False))
                start = error.find(fragment, start + 1)  # Include overlapping matches.
            if i + 1 == count or starts[i + 1] < 0:
                print("next change", f"{line} -> watch.jsonl:{i + 2}" if i + 1 < count else "none")
        if max(starts) < 0:
            print("no matches")
        return code

    if compare_with is not None:
        left, right = reports[failure - 1], reports[compare_with - 1]
        start, limit = 0, min(len(left), len(right))
        while start < limit and left[start] == right[start]:
            start += 1
        # Give the prefix priority so the common ends never overlap.
        suffix = 0
        while suffix < limit - start and left[-1 - suffix] == right[-1 - suffix]:
            suffix += 1
        print("run sha256", run["sha256"])
        if left == right:
            print("same recorded error | first difference none")
        else:
            print("first difference at zero-based Unicode code point offset", start)
        for ordinal, error in ((failure, left), (compare_with, right)):
            end = len(error) - suffix
            print(f"watch.jsonl:{ordinal} error[{start}:{end}]",
                  json.dumps(error[start:end], ensure_ascii=False))
        return code

    if failure is not None:
        # Expand the selected line to the zero-based failure interval [start, end).
        start, end = failure - 1, failure
        while start and reports[start - 1] is not None:
            start -= 1
        while end < count and reports[end] is not None:
            end += 1
        print(f"selected failure watch.jsonl:{failure}",
              json.dumps(reports[failure - 1], ensure_ascii=False))
        print("previous success", f"watch.jsonl:{start}" if start else "none")
        print("next success", f"watch.jsonl:{end + 1}" if end < count else "none")
        for index in range(start + 1, end):
            if reports[index] != reports[index - 1]:
                print(f"first error change watch.jsonl:{index + 1}",
                      json.dumps(reports[index], ensure_ascii=False))
                break
        else:
            print("first error change none")
        return code

    if failure_runs:
        if all(error is None for error in reports):
            print("no failures")
        start = 0
        while start < len(reports):
            if reports[start] is None:
                start += 1
                continue
            changes = [start]
            end = start + 1
            while end < len(reports) and reports[end] is not None:
                if reports[end] != reports[end - 1]:
                    changes.append(end)
                end += 1
            if end == start + 1:
                state = "single recorded error"
            else:
                state = "recorded error changed" if len(changes) > 1 else "same recorded error"
            recovery = (f"recovered at pass watch.jsonl:{end + 1}" if end < len(reports)
                        else "unrecovered at end")
            print(f"watch.jsonl:{start + 1}-{end} | failures {end - start} | {state} | {recovery}")
            for index in changes:
                print(f"  watch.jsonl:{index + 1} {json.dumps(reports[index], ensure_ascii=False)}")
            start = end + 1
        return code

    previous = "none"
    for number, error in enumerate(reports, 1):
        if number == 1:
            event = "first"
        elif reports[number - 2] is None:
            event = "continued pass" if error is None else "new failure"
        else:
            event = "recovery" if error is None else "continued failure"
        result = "passed" if error is None else "failed " + json.dumps(error, ensure_ascii=False)
        current = f"#{number} {result}"
        print(f"{event} | {current} | previous {previous}")
        previous = current
    return code


try:
    match sys.argv[1:]:
        case ["record", directory, *args]:
            sys.exit(record(Path(directory), args))
        case ["read", directory]:
            sys.exit(read(Path(directory)))
        case ["failure-runs", directory]:
            sys.exit(read(Path(directory), failure_runs=True))
        case ["failure-context", directory, ordinal] if re.fullmatch(r"[1-9][0-9]*", ordinal):
            sys.exit(read(Path(directory), failure=int(ordinal)))
        case ["error-diff", directory, left, right] if (
                left != right and all(re.fullmatch(r"[1-9][0-9]*", n) for n in (left, right))):
            sys.exit(read(Path(directory), failure=int(left), compare_with=int(right)))
        case ["error-search", directory, fragment] if fragment:
            sys.exit(read(Path(directory), fragment=fragment))
        case _:
            raise ValueError(USAGE)
except (OSError, ValueError, TypeError, RecursionError) as exc:
    print(f"watch.py: {exc}", file=sys.stderr)
    sys.exit(2)
