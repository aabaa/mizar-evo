"""Compare candidate observations in saved analysis_before_after.py --by-element output.

    python3 examples/semver_candidates.py grouped.json

Use trusted, unedited groups with independently documented candidate inputs.
The files named in the report are never opened. Different working trees can
declare the same version. In that case require different direct changes as
well as separate captures. Neither the version nor the file name identifies
a tree. A one-sided row means only that the other report lacks that change.
Report and change indices are zero-based. Left and right follow input order.
"""

from itertools import combinations
import json
from pathlib import Path
import re
import sys


def compare(saved):
    reports, groups = saved["reports"], saved["groups"]
    direct = [{} for _ in reports]
    packages = [set() for _ in reports]
    unknown = []
    for key, group in enumerate(groups):
        identity = group["identity"]
        if identity is None:
            unknown.extend(group["rows"])
            continue
        # Only the grouping reader establishes direct identity. Never parse
        # an export location or match a name across separate groups.
        owner = identity["owner"]
        package, _, module = owner.partition(".")
        if not package or not module or " " in owner:
            raise ValueError("expected a direct owner")
        element = f"{owner} {identity['kind']} {identity['name']}"
        for entry in group["rows"]:
            i = entry["report"]
            if type(i) is not int or not 0 <= i < len(reports):
                raise ValueError("invalid report index")
            report = reports[i]
            if (
                key in direct[i] or entry["row"]["element"] != element
                or entry["row"]["code"] not in ("W0301", "W0302")
                or report["commit"] != identity["commit"]
                or report["baseline"] != identity["baseline"]
                or not re.fullmatch(r"[0-9a-f]{40}(?:[0-9a-f]{24})?", report["commit"])
            ):
                raise ValueError("inconsistent saved identity")
            packages[i].add(package)
            direct[i][key] = entry

    pairs, paired = [], set()
    for i, j in combinations(range(len(reports)), 2):
        left, right = direct[i], direct[j]
        if (
            len(packages[i]) != 1 or packages[i] != packages[j]
            or left.keys().isdisjoint(right)
            or reports[i]["file"] == reports[j]["file"]
        ):
            continue
        if (
            reports[i]["candidate"] == reports[j]["candidate"]
            and left.keys() == right.keys()
            and all(left[k]["row"] == right[k]["row"] for k in left)
        ):
            continue
        pairs.append({
            "package": next(iter(packages[i])), "left": i, "right": j,
            "shared": [
                {"identity": groups[k]["identity"], "left": left[k], "right": right[k]}
                for k in left if k in right
            ],
            "left_only": [left[k] for k in left if k not in right],
            "right_only": [right[k] for k in right if k not in left],
        })
        paired.update((i, j))
    return {
        "reports": reports, "pairs": pairs,
        "unpaired_rows": [row for i, rows in enumerate(direct) if i not in paired
                          for row in rows.values()],
        "unknown": unknown, "display_only": saved["display_only"],
    }


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit("usage: semver_candidates.py grouped.json")
    try:
        saved = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
        print(json.dumps(compare(saved), indent=2))
    except (OSError, ValueError, KeyError, TypeError, AttributeError) as error:
        sys.exit(f"cannot compare saved candidates: {error}")
