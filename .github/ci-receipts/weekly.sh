#!/bin/sh
# Install outside Git. Authenticate this package independently before invocation.
set -eu
PATH=/usr/bin:/bin
export PATH
if [ -n "${MIZAR_CVC5_1_1_2+x}${LD_PRELOAD+x}${LD_LIBRARY_PATH+x}${RUSTC_WRAPPER+x}${RUSTC_WORKSPACE_WRAPPER+x}" ]; then
    echo 'unexpected solver or execution override' >&2
    exit 1
fi
exec /usr/bin/env -i PATH="$PATH" /usr/bin/python3 -I -B - "$(dirname "$(realpath "$0")")" <<'PY'
import fcntl
import hashlib
import json
from pathlib import Path
import sys
import tempfile
import types

here = Path(sys.argv[1])
with (here / "transition.lock").open("a") as lock:
    fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
    package = (here / "package.json").read_bytes()
    pins = json.loads(package)
    def checked(name):
        path = here / name
        data = path.read_bytes()
        if path.resolve() != path or hashlib.sha256(data).hexdigest() != pins[name]:
            raise ValueError("untrusted weekly input " + name)
        return data
    for name in ("weekly.sh", "custody.json", "policy.json", "generate.py", "admit.py"):
        checked(name)
    admission = types.ModuleType("custody_admission")
    admission.__file__ = str(here / "admit.py")
    exec(compile(checked("admit.py"), admission.__file__, "exec"), admission.__dict__)
    g, config, policy = admission.custody(("git", "cargo", "rustc", "rustdoc", "ssh_keygen", "bwrap"))
    if g.inputs() != pins or g.canonical(pins) != package or policy != checked("policy.json"):
        raise ValueError("weekly package drift")
    command, env = admission.transport(g, config)
    remote = config["publish_remote"]
    ref = "refs/heads/main"
    def current():
        rows = g.run([*command, "ls-remote", "--refs", remote, ref], env=env).splitlines()
        if len(rows) != 1 or rows[0].split()[1].decode() != ref:
            raise ValueError("missing or ambiguous weekly main")
        return rows[0].split()[0].decode()
    source = current()
    root = Path(config["work_root"])
    root.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="weekly-", dir=root) as temp:
        repo = Path(temp) / "main"
        g.run([*command, "clone", "--no-checkout", "--no-local", "--no-tags", "--single-branch",
               "--branch", "main", "--", remote, str(repo)], env=env)
        git = config["git"]
        g.run([git, "-C", str(repo), "checkout", "--detach", source])
        tree = g.run([git, "-C", str(repo), "rev-parse", "HEAD^{tree}"]).decode().strip()
        def unchanged():
            if (current() != source or (here / "package.json").read_bytes() != package or
                    g.run([git, "-C", str(repo), "rev-parse", ref]).decode().strip() != source):
                raise ValueError("weekly source or package moved")
            g.clean(git, repo, source, tree)
            for name in ("weekly.sh", "policy.json"):
                if (repo / ".github/ci-receipts" / name).read_bytes() != checked(name):
                    raise ValueError("weekly mirror mismatch")
        unchanged()
        try:
            result = g.generate(source, source, weekly=(repo, unchanged))
        finally:
            unchanged()
        print("weekly full test passed", source, tree, result["counts"], result["log_sha256"])
PY
