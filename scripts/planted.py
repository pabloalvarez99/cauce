#!/usr/bin/env python3
"""Proves that the tests can still fail: plants each fault of planted-faults.json, one at a time, in a
copy of the tree and asks its test command to turn red. The working tree is never written.

Each fault names, in `caught_by`, the one test that has to notice it. It is caught only when that test
passes without the fault and, with it, its body runs and says no. Another red test, a pending or
skipped one, a broken set-up or hook and a file that does not load count for nothing. In Python and
TypeScript "says no" is a failed assertion; in Rust it is any panic inside the test, its set-up
included, which cannot be told apart. A doctest cannot be named: cargo splits its name at the spaces.
`test` says where that test is: the arguments of `cargo test`, the Python module or the node test file.
A fault may only name files and folders inside the copy, and nothing is written through a link.
Red when: the text of a fault is not there exactly once, a named test does not pass without the fault,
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


def ask(fault, tree, env):
    """Runs the test a fault names: (exit code, output, "passed", "said no" or None)."""
    suffix, name, folder = pathlib.PurePosixPath(fault["file"]).suffix, fault["caught_by"], tree / fault["dir"]
    if suffix == ".rs":
        code, output = run(["cargo", "test", "--locked", *fault["test"], "--", "--exact", name], folder, env)
        ends = re.findall(rf"^test {re.escape(name)}(?: - should panic)? \.\.\. (\w+)$", output, re.M)
        if ends == ["ok"] and not code:
            return code, output, "passed"
        return code, output, "said no" if "FAILED" in ends else None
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
        ends = [end for test, end in map(json.loads, said.splitlines()) if test == name]
        said = ends[0] if len(ends) == 1 else None
    return code, output, said or None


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


def copy_tree(source, target):
    """The files of the working tree that git would keep. New modification times, so nothing built
    from an earlier copy is taken for current."""
    names = subprocess.run(["git", "ls-files", "-z", "--cached", "--others", "--exclude-standard"],
                           cwd=source, check=True, capture_output=True).stdout.decode("utf-8")
    # A link left where the copy goes would send every file to wherever it points. A junction of
    # Windows is one too, and is_symlink() does not see it: what resolve() follows is what counts.
    if os.path.lexists(target) and target.resolve() != target.parent.resolve() / target.name:
        target.unlink()
    elif target.exists():
        shutil.rmtree(target)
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


def write(tree, name, content, mode):
    """Writes a file of the copy. `tree` is where the copy really was before any test ran, and this is
    checked at each write: a test that ran since may have put a link anywhere."""
    path = tree / name
    if path.parent.resolve() != path.parent:
        raise Red(f"{name}: a folder of the copy became a link, so nothing was written")
    path.unlink(missing_ok=True)  # a link, hard or not, is dropped and its target left alone
    with open(path, "xb") as out:
        out.write(content)
    path.chmod(mode)


def plant(faults, tree, env, say=print):
    """(what is wrong, faults caught). `tree` is a copy: its files are rewritten."""
    wrong = check_list(faults, tree)
    if wrong:
        return wrong, 0
    tree = tree.resolve()
    originals = {f["file"]: ((tree / f["file"]).read_bytes(), (tree / f["file"]).stat().st_mode) for f in faults}
    # Without a fault every named test must pass, or a no from it would prove nothing.
    passed = set()
    for fault in faults:
        key = (fault["dir"], *fault["test"], fault["caught_by"])
        if key in passed:
            continue
        code, output, said = ask(fault, tree, env)
        if code or said != "passed":
            say(output[-4000:])
            return [f"{fault['id']}: the control without a fault is not green: {fault['caught_by']} did not pass"], 0
        passed.add(key)
        say(f"planted: control green: {fault['caught_by']}")
    caught = 0
    for fault in faults:
        content, mode = originals[fault["file"]]
        text = content.decode("utf-8").replace("\r\n", "\n")
        try:
            write(tree, fault["file"], text.replace(fault["find"], fault["replace"]).encode("utf-8"), mode)
            code, output = compiles(fault, tree, env)
            if code:
                say(output[-4000:])
                wrong.append(f"{fault['id']}: does not compile, so no test was asked")
                continue
            code, output, said = ask(fault, tree, env)
            if said == "passed":
                wrong.append(f"{fault['id']}: SURVIVED. {fault['harm']}")
            elif not code or said != "said no":
                say(output[-4000:])
                wrong.append(f"{fault['id']}: {fault['caught_by']} did not run and say no")
            else:
                caught += 1
                say(f"planted: caught {fault['id']}")
        finally:
            write(tree, fault["file"], content, mode)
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
