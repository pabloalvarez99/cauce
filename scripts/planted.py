#!/usr/bin/env python3
"""Proves that the tests can still fail: plants each fault of planted-faults.json, one at a time, in a
copy of the tree and asks its test command to turn red. The working tree is never written.
It finds mistakes and does not contain hostile code: it gives no protection from a process that attacks
on purpose, for example one that stays alive in the background and swaps folders while a test runs.

Every run has a new copy, in a temporary folder made at that moment. The fault goes in before anything
runs there, and after that the script writes nothing in it: it is deleted, links not followed.

Each fault names, in `caught_by`, the one test that has to notice it. It is caught only when that test
passes without the fault and, with it, its body runs and says no. Another red test, a pending or
skipped one, a broken set-up or hook and a file that does not load count for nothing. In Python and
TypeScript "says no" is a failed assertion (a TypeScript test is its file, groups and name: the same
ones with and without the fault, the file being that of its outermost group and one of `test`); in
Rust it is any panic inside the test, its set-up included, which cannot be told apart. A doctest cannot be named: cargo splits its name at the
spaces.
`test` says where that test is: the arguments of `cargo test`, the Python module or the node test file.
A fault may only name files and folders inside the copy.
Red when: the text of a fault is not there exactly once, a named test does not pass without the fault,
a fault does not compile, a fault survives, a run takes too long, or fewer faults ran than the
`planted` minimum of gate-minimums.json.
"""
import contextlib
import json
import os
import pathlib
import re
import shutil
import signal
import subprocess
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parent.parent
FAULTS = ROOT / "scripts" / "planted-faults.json"
FIELDS = {"id", "file", "find", "replace", "dir", "test", "caught_by", "harm"}
SUFFIXES = {".rs", ".py", ".ts"}
# The slowest faulted run takes well under a minute on the reference machine.
SECONDS = 300


class Red(Exception):
    pass


def run(command, folder, env):
    """(exit code, output). A wait that runs out is a failure, never a caught fault."""
    if command[0] == "python3":
        command = [sys.executable, *command[1:]]
    child = subprocess.Popen(command, cwd=folder, env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                             text=True, encoding="utf-8", errors="replace", start_new_session=True)
    try:
        output = child.communicate(timeout=SECONDS)[0]
    except subprocess.TimeoutExpired:
        if hasattr(os, "killpg"):
            os.killpg(child.pid, signal.SIGKILL)
        else:
            child.kill()
        child.communicate()
        raise Red(f"took more than {SECONDS} s: {' '.join(command)}") from None
    return child.returncode, output.replace("\r\n", "\n")


def ask(fault, tree, env, who=None):
    """Runs the test a fault names: (exit code, output, "passed", "said no" or None, who answered).
    `who` is the answer of an earlier run: only that same TypeScript test is listened to."""
    suffix, name, folder = pathlib.PurePosixPath(fault["file"]).suffix, fault["caught_by"], tree / fault["dir"]
    if suffix == ".rs":
        code, output = run(["cargo", "test", "--locked", *fault["test"], "--", "--exact", name], folder, env)
        ends = re.findall(rf"^test {re.escape(name)}(?: - should panic)? \.\.\. (\w+)$", output, re.M)
        if ends == ["ok"] and not code:
            return code, output, "passed", None
        return code, output, "said no" if "FAILED" in ends else None, None
    # What the test said goes to a file, where nothing that a test prints can pass for it.
    with tempfile.TemporaryDirectory() as made:
        verdict = pathlib.Path(made) / "verdict"
        if suffix == ".py":
            command = ["python3", "-B", str(ROOT / "scripts" / "planted_verdict.py"),
                       f"{fault['test'][0]}.{name}", str(verdict)]
        else:
            command = ["node", "--test", f"--test-reporter={(ROOT / 'scripts' / 'planted_reporter.mjs').as_uri()}",
                       f"--test-reporter-destination={verdict}", *fault["test"]]
        code, output = run(command, folder, env)
        said = verdict.read_text(encoding="utf-8") if verdict.is_file() else ""
    if suffix == ".ts":
        ends = [(test, end) for test, end in map(json.loads, said.splitlines())
                if test[-1] == name and who in (None, test)]
        lost = {test[0] for test, _ in ends} - {os.path.normpath(file) for file in fault["test"]}
        if lost:
            raise Red(f"{fault['id']}: {name} is registered from {', '.join(sorted(lost))}, which is not in `test`, "
                      "so its test file is unknown: call it inside a describe() of the test file")
        who, said = ends[0] if len(ends) == 1 else (who, None)
    return code, output, said or None, who


def outside(value, tree):
    """Whether a path of a fault could reach anything that is not in the copy, links followed."""
    written = pathlib.PureWindowsPath(value)  # reads both separators and drive letters
    return bool(written.anchor) or ".." in written.parts or not (tree / value).resolve().is_relative_to(tree.resolve())


def compiles(fault, tree, env):
    """Fails when the faulted file is not even a program."""
    path = pathlib.PurePosixPath(fault["file"])
    if path.suffix == ".rs":
        return run(["cargo", "test", "--locked", *fault["test"], "--no-run"], tree / fault["dir"], env)
    if path.suffix == ".py":
        return run(["python3", "-B", "-c", f"import sys; sys.path.insert(0, {str(path.parent)!r}); "
                    f"import {path.stem}"], tree, env)
    return run(["node", "--input-type=module", "-e", f"await import({'./' + str(path)!r})"], tree, env)


@contextlib.contextmanager
def fresh(source):
    """A new copy of the tree under a name nobody knew before. It is one level down, so that a link a
    test leaves in its place is an entry to rmtree, which drops it and leaves its target alone."""
    made = pathlib.Path(tempfile.mkdtemp(prefix="planted-")).resolve()
    try:
        copy_tree(source, made / "tree")
        yield made / "tree"
    finally:
        shutil.rmtree(made, ignore_errors=True)


def copy_tree(source, target):
    """The files of the working tree that git would keep. New modification times, so nothing built
    from an earlier copy is taken for current."""
    names = subprocess.run(["git", "ls-files", "-z", "--cached", "--others", "--exclude-standard"],
                           cwd=source, check=True, capture_output=True).stdout.decode("utf-8")
    for name in filter(None, names.split("\0")):
        if (source / name).is_file():
            (target / name).parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(source / name, target / name)


def check_list(faults, tree):
    wrong = []
    ids = [f.get("id") for f in faults]
    for fault in faults:
        if set(fault) != FIELDS or not all(fault[key] for key in FIELDS - {"replace"}):
            wrong.append(f"{fault.get('id')}: a fault has exactly the fields {', '.join(sorted(FIELDS))}")
            continue
        away = [fault[key] for key in ("file", "dir") if outside(fault[key], tree)]
        if away:
            wrong.append(f"{fault['id']}: {away[0]} is outside the copy")
            continue
        path = tree / fault["file"]
        if ids.count(fault["id"]) > 1:
            wrong.append(f"{fault['id']}: the id is there twice")
        if path.suffix not in SUFFIXES or not path.is_file():
            wrong.append(f"{fault['id']}: no Rust, Python or TypeScript file {fault['file']}")
            continue
        found = path.read_text(encoding="utf-8").count(fault["find"])
        if found != 1:
            wrong.append(f"{fault['id']}: the text is {found} times in {fault['file']}, not once")
    return wrong


def plant(faults, source, env, say=print):
    """(what is wrong, faults caught). `source` is only read."""
    wrong = check_list(faults, source)
    if wrong:
        return wrong, 0
    # Without a fault every named test must pass, or a no from it would prove nothing.
    passed = {}
    for fault in faults:
        key = (fault["dir"], *fault["test"], fault["caught_by"])
        if key in passed:
            continue
        with fresh(source) as tree:
            code, output, said, who = ask(fault, tree, env)
        if code or said != "passed":
            say(output[-4000:])
            return [f"{fault['id']}: the control without a fault is not green: {fault['caught_by']} did not pass"], 0
        passed[key] = who
        say(f"planted: control green: {fault['caught_by']}")
    caught = 0
    for fault in faults:
        with fresh(source) as tree:
            path = tree / fault["file"]
            path.write_bytes(path.read_text(encoding="utf-8").replace(fault["find"], fault["replace"]).encode("utf-8"))
            code, output = compiles(fault, tree, env)
            if code:
                say(output[-4000:])
                wrong.append(f"{fault['id']}: does not compile, so no test was asked")
                continue
            code, output, said, _ = ask(fault, tree, env, passed[(fault["dir"], *fault["test"], fault["caught_by"])])
        if said == "passed":
            wrong.append(f"{fault['id']}: SURVIVED. {fault['harm']}")
        elif not code or said != "said no":
            say(output[-4000:])
            wrong.append(f"{fault['id']}: {fault['caught_by']} did not run and say no")
        else:
            caught += 1
            say(f"planted: caught {fault['id']}")
    return wrong, caught


def too_few(caught, least):
    if type(least) is not int or least < 1:
        return ["gate-minimums.json has no minimum for planted"]
    return [] if caught >= least else [f"{caught} faults caught, at least {least} expected"]


def main():
    faults = json.loads(FAULTS.read_text(encoding="utf-8"))
    least = json.loads((ROOT / "gate-minimums.json").read_text(encoding="utf-8")).get("planted", 0)
    work = ROOT / "target" / "planted"
    env = {**os.environ, "CARGO_TARGET_DIR": str(work / "target")}
    env.pop("GATE_REPORT", None)
    try:
        wrong, caught = plant(faults, ROOT, env, lambda line: print(line, flush=True))
    except Red as error:
        wrong, caught = [str(error)], 0
    wrong += too_few(caught, least)
    for line in wrong:
        print(f"planted: FAIL {line}", file=sys.stderr)
    if wrong:
        return 1
    print(f"planted: {caught} of {len(faults)} faults caught")
    if os.environ.get("GATE_REPORT"):
        with open(os.environ["GATE_REPORT"], "a", encoding="utf-8") as out:
            out.write(f"planted\t{caught}\n")
    return 0


if __name__ == "__main__":
    sys.exit(main())
