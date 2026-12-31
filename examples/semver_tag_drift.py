"""Check tag drift against saved human cargo mizar semver-check stdout.

    python3 examples/semver_tag_drift.py report.txt /path/to/local/repo

Use one trusted, unedited report and a fixed local repository (worktree
root or bare). JSON alone lacks the original --baseline argument. Only
tags are inspected. A short v-prefixed version selects just that tag.
The saved commit may still exist without any tag. "same" compares peeled
commits and says nothing about intervening moves or the current package.
Exit zero means the observation succeeded, including missing or conflicting
tags. The saved bump verdict still describes only the original comparison.
"""

import json
import os
from pathlib import Path
import re
import subprocess
import sys


def observe(report, repo):
    lines = report.splitlines()
    if len(lines) < 2:
        raise ValueError("need saved human stdout with --baseline, resolved commit and summary")
    header, summary, *changes = lines
    match = re.fullmatch(
        r'--baseline "([A-Za-z0-9_./+-]+)" resolved to commit ([0-9a-f]{40}(?:[0-9a-f]{24})?)',
        header,
    )
    if not match or any(not line.startswith("W03") for line in changes):
        raise ValueError("expected one saved human report with an explicit tag baseline")
    argument, saved = match.groups()
    number = r"(?:0|[1-9][0-9]*)"
    pre = rf"(?:{number}|[0-9]*[A-Za-z-][0-9A-Za-z-]*)"
    version = (rf"{number}\.{number}\.{number}(?:-{pre}(?:\.{pre})*)?"
               r"(?:\+[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*)?")
    if not re.fullmatch(
        rf"{version} -> {version}: (?:no MAJOR/MINOR bump required|"
        rf"required (?:MAJOR|MINOR), minimum {version} \(declared bump (?:in)?sufficient\))",
        summary,
    ):
        raise ValueError("expected the saved version and bump summary")

    # Pin the repository explicitly, without inherited Git directory or
    # object overrides, replacement refs, or access to remote transports.
    directory = repo / ".git" if (repo / ".git").is_dir() else repo

    def git(*args, data=""):
        result = subprocess.run(
            ["git", "--git-dir=.", "--no-replace-objects", "--no-optional-locks", *args],
            cwd=directory, input=data, capture_output=True, encoding="utf-8",
            env={"PATH": os.environ["PATH"], "LC_ALL": "C", "GIT_ALLOW_PROTOCOL": "",
                 "GIT_NO_LAZY_FETCH": "1", "GIT_CONFIG_NOSYSTEM": "1",
                 "GIT_CONFIG_GLOBAL": os.devnull},
        )
        if result.returncode or result.stderr:
            raise ValueError(result.stderr.strip() or "Git lookup failed")
        return result.stdout.splitlines()

    if re.fullmatch(version, argument):
        if not summary.startswith(argument + " -> "):
            raise ValueError("bare version differs from saved baseline")
        refs = [f"refs/tags/{argument}", f"refs/tags/v{argument}"]
    elif re.fullmatch("v" + version, argument):
        refs = [f"refs/tags/{argument}"]
    elif argument.startswith("refs/tags/"):
        git("check-ref-format", argument)
        refs = [argument]
    else:
        raise ValueError("expected a bare version, v-prefixed version or full tag ref")

    tags = {}
    for row in git("for-each-ref", "--format=%(refname) %(objectname)", *refs):
        ref, oid = row.split()
        if ref in refs:  # Git also lists descendants of a literal prefix.
            commit, = git("rev-parse", "--verify", "--end-of-options", oid + "^{commit}")
            tags[ref] = {"object": oid, "commit": commit}
    commits = {tag["commit"] for tag in tags.values()}
    if not commits:
        status = "missing"
    elif len(commits) > 1:
        status = "conflict"
    else:
        status = "same" if saved in commits else "moved"

    # Check the exact object independently, even on missing/conflicting refs.
    info, = git("cat-file", "--batch-check=%(objectname) %(objecttype)", data=saved + "\n")
    if info not in (saved + " commit", saved + " missing"):
        raise ValueError("saved ID does not identify an exact commit")
    return {
        "saved": {"argument": argument, "commit": saved, "stdout": report},
        "current": {"status": status, "tags": tags,
                    "original_commit_available": info == saved + " commit"},
    }


if __name__ == "__main__":
    if len(sys.argv) != 3:
        sys.exit("usage: semver_tag_drift.py REPORT REPOSITORY")
    try:
        print(json.dumps(observe(Path(sys.argv[1]).read_bytes().decode(), Path(sys.argv[2]))))
    except (OSError, ValueError) as error:
        sys.exit(f"cannot inspect saved baseline: {error}")
