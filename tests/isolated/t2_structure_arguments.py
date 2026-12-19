"""Run T2 theorem experiments in a disposable, explicitly patched pinned tree."""
import argparse
import difflib
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import tarfile
import tempfile

BASE = "9b266be6d7fe0848bf4c5f0c2a35e84d8d72ac07"
CHECKER = "crates/mizar-checker/src/source_sequent.rs"
TEST = "crates/mizar-test/tests/module_imports.rs"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path, help="new evidence directory")
    args = parser.parse_args()
    root = Path(__file__).resolve().parents[2]
    original = subprocess.check_output(["git", "show", f"{BASE}:{CHECKER}"], cwd=root)
    if (root / CHECKER).read_bytes() != original:
        raise RuntimeError("T2 requires unchanged pinned production source")
    output = args.output.resolve()
    output.mkdir(parents=True, exist_ok=False)
    source = output / "source"
    source.mkdir()
    with tempfile.TemporaryFile() as archive:
        subprocess.run(["git", "archive", BASE], cwd=root, stdout=archive, check=True)
        archive.seek(0)
        with tarfile.open(fileobj=archive) as tree:
            tree.extractall(source, members=(m for m in tree if m.name != "target"), filter="data")
    shutil.copyfile(root / TEST, source / TEST)
    (source / ".tools").mkdir()
    (source / ".tools/provers").symlink_to((root / ".tools/provers").resolve())
    before = original.decode()
    old = """        if kind != S::Predicate
            && self
                .scope
                .iter()
                .any(|(_, _, t, _)| matches!(t, Radix::Structure(..)))
        {
            return Err(invalid());
        }"""
    new = """        let structure_functor = kind == S::Functor
            && self.scope.iter().any(|(_, _, t, _)| matches!(t, Radix::Structure(..)));
        if kind != S::Predicate && (structure_functor || self.scope.iter()
            .any(|(_, _, t, _)| matches!(t, Radix::Structure(..))))
            && !(structure_functor && self.scope.iter().all(|(_, _, t, _)| match t {
                Radix::Set => true,
                Radix::Structure(owner, args) => args.is_empty()
                    && self.structures.get(&self.items[*owner].symbol).is_some_and(|layout|
                        layout.structures().last().is_some_and(|s| s.members().iter().all(|m|
                            m.ty() == &crate::source_structure_semantics::SourceStructureType::Set))),
                _ => false,
            }))
        {
            return Err(invalid());
        }"""
    guard = "            let (guard, radix) = self.guard(ty, E::It)?;"
    restriction = """
            if structure_functor && radix != Radix::Set {
                return Err("checker.definition.result_type".into());
            }"""
    if before.count(old) != 1 or before.count(guard) != 1:
        raise RuntimeError("pinned patch anchors changed")
    after = before.replace(old, new).replace(guard, guard + restriction)
    (source / CHECKER).write_text(after)
    (output / "prototype.patch").write_text("".join(difflib.unified_diff(
        before.splitlines(True), after.splitlines(True), fromfile=CHECKER, tofile=CHECKER)))
    digest = lambda data: hashlib.sha256(data).hexdigest()
    (output / "inputs.json").write_text(json.dumps({
        "base": BASE,
        "tree": subprocess.check_output(["git", "rev-parse", f"{BASE}^{{tree}}"], cwd=root).decode().strip(),
        "checker_before": digest(original), "checker_after": digest(after.encode()),
        "test": digest((source / TEST).read_bytes()),
        "runner": digest(Path(__file__).read_bytes()),
        "scope": "auxiliary theorem experiment; no Algorithm gate or Kernel changes",
    }, indent=2) + "\n")
    env = dict(os.environ, CARGO_BUILD_JOBS="4", MIZAR_T2_FUNCTOR_EXPERIMENT="1")
    env["CARGO_TARGET_DIR"] = str(output / "target")
    command = ["cargo", "test", "-p", "mizar-test", "--test", "module_imports", "--", "--nocapture"]
    with (output / "test.log").open("w") as log:
        result = subprocess.run(command, cwd=source, env=env, stdout=log, stderr=subprocess.STDOUT)
    (output / "result.json").write_text(json.dumps({"command": command, "exit": result.returncode}) + "\n")
    if (root / CHECKER).read_bytes() != original:
        raise RuntimeError("production source changed during experiment")
    raise SystemExit(result.returncode)


if __name__ == "__main__":
    main()
