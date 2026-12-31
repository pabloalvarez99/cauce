#!/usr/bin/env python3
"""Proves that the tests can still fail: plants each fault of planted-faults.json, one at a time, in a
copy of the tree and asks its test command to turn red. The working tree is never written.

A fault counts as caught only when its file still compiles (or loads) and a test reports a failure.
Red when: the text of a fault is not there exactly once, a test command is not green without the fault,
a fault does not compile, a fault survives, a run takes too long, or fewer faults ran than the
`planted` minimum of gate-minimums.json.
"""
import json
import os
import pathlib
import re
import shutil
import signal
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
FAULTS = ROOT / "scripts" / "planted-faults.json"
FIELDS = {"id", "file", "find", "replace", "dir", "test", "harm"}
# The slowest faulted run takes well under a minute on the reference machine.
SECONDS = 300
# By the suffix of the faulted file: what a test run that passed something prints, and one that failed.
MARKS = {
    ".rs": (r"^test result: ok\. [1-9]", r"^test result: FAILED\."),
    ".py": (r"^Ran [1-9]\d* tests?", r"^FAILED \(.*failures="),
    ".ts": (r"^# pass [1-9]", r"^# fail [1-9]"),
}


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


def compile_command(fault):
    """The command that fails when the faulted file is not even a program."""
    path = pathlib.PurePosixPath(fault["file"])
    if path.suffix == ".rs":
        command = list(fault["test"])
        command.insert(command.index("--") if "--" in command else len(command), "--no-run")
        return command
    if path.suffix == ".py":
        return ["python3", "-B", "-c", f"import sys; sys.path.insert(0, {str(path.parent)!r}); "
                f"import {path.stem}"], "."
    return ["node", "--input-type=module", "-e", f"await import({'./' + str(path)!r})"], "."


def compiles(fault, tree, env):
    command = compile_command(fault)
    folder = tree / fault["dir"]
    if isinstance(command, tuple):
        command, folder = command[0], tree
    return run(command, folder, env)


def copy_tree(source, target):
    """The files of the working tree that git would keep. New modification times, so nothing built
    from an earlier copy is taken for current."""
    names = subprocess.run(["git", "ls-files", "-z", "--cached", "--others", "--exclude-standard"],
                           cwd=source, check=True, capture_output=True).stdout.decode("utf-8")
    shutil.rmtree(target, ignore_errors=True)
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
        path = tree / fault["file"]
        if ids.count(fault["id"]) > 1:
            wrong.append(f"{fault['id']}: the id is there twice")
        if path.suffix not in MARKS or not path.is_file():
            wrong.append(f"{fault['id']}: no Rust, Python or TypeScript file {fault['file']}")
            continue
        found = path.read_text(encoding="utf-8").count(fault["find"])
        if found != 1:
            wrong.append(f"{fault['id']}: the text is {found} times in {fault['file']}, not once")
    return wrong


def plant(faults, tree, env, say=print):
    """(what is wrong, faults caught). `tree` is a copy: its files are rewritten."""
    wrong = check_list(faults, tree)
    if wrong:
        return wrong, 0
    # Without a fault everything must be green, or a red run would prove nothing.
    controls = {(f["dir"], tuple(f["test"]), pathlib.PurePosixPath(f["file"]).suffix) for f in faults}
    for folder, command, suffix in sorted(controls):
        code, output = run(list(command), tree / folder, env)
        if code or not re.search(MARKS[suffix][0], output, re.M):
            say(output[-4000:])
            return [f"the control without a fault is not green: {' '.join(command)}"], 0
        say(f"planted: control green: {' '.join(command)}")
    caught = 0
    for fault in faults:
        path = tree / fault["file"]
        original = path.read_bytes()
        text = path.read_text(encoding="utf-8")
        path.write_text(text.replace(fault["find"], fault["replace"]), encoding="utf-8", newline="\n")
        try:
            code, output = compiles(fault, tree, env)
            if code:
                say(output[-4000:])
                wrong.append(f"{fault['id']}: does not compile, so no test was asked")
                continue
            code, output = run(fault["test"], tree / fault["dir"], env)
            if not code:
                wrong.append(f"{fault['id']}: SURVIVED. {fault['harm']}")
            elif not re.search(MARKS[path.suffix][1], output, re.M):
                say(output[-4000:])
                wrong.append(f"{fault['id']}: the command failed, but no test reported a failure")
            else:
                caught += 1
                say(f"planted: caught {fault['id']}")
        finally:
            path.write_bytes(original)
    return wrong, caught


def too_few(caught, least):
    if type(least) is not int or least < 1:
        return ["gate-minimums.json has no minimum for planted"]
    return [] if caught >= least else [f"{caught} faults caught, at least {least} expected"]


def main():
    faults = json.loads(FAULTS.read_text(encoding="utf-8"))
    least = json.loads((ROOT / "gate-minimums.json").read_text(encoding="utf-8")).get("planted", 0)
    work = ROOT / "target" / "planted"
    copy_tree(ROOT, work / "tree")
    env = {**os.environ, "CARGO_TARGET_DIR": str(work / "target")}
    env.pop("GATE_REPORT", None)
    try:
        wrong, caught = plant(faults, work / "tree", env, lambda line: print(line, flush=True))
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
