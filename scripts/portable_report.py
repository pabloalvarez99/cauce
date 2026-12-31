#!/usr/bin/env python3
"""What became of each system in a run of portable.yml: `passed`, `failed` or `no machine`.

Reads on stdin the jobs of the run as GitHub lists them, one JSON object a line. A job that GitHub
never gave a runner has no runner and no step: nothing was tested, which is not green.
"""
import json
import os
import sys

# The jobs portable.yml starts for each system; each name begins with "<system>: ".
JOBS = {"ubuntu": 1, "macos": 1, "windows": 2}


def outcome(job):
    if job.get("conclusion") == "success":
        return "passed"
    return "failed" if job.get("runner_id") or job.get("steps") else "no machine"


def report(jobs):
    """The word for each system. A real failure says more than a missing machine."""
    said = {}
    for system, count in JOBS.items():
        words = [outcome(j) for j in jobs if j["name"].startswith(f"{system}: ")]
        if "failed" in words or len(words) != count:
            said[system] = "failed"
        else:
            said[system] = "no machine" if "no machine" in words else "passed"
    return said


def main():
    said = report([json.loads(line) for line in sys.stdin if line.strip()])
    lines = [f"{system}: {word}" for system, word in said.items()]
    print("\n".join(lines))
    if os.environ.get("GITHUB_STEP_SUMMARY"):
        with open(os.environ["GITHUB_STEP_SUMMARY"], "a", encoding="utf-8") as out:
            out.write("".join(f"- {line}\n" for line in lines))
    for system, word in said.items():
        if word != "passed":
            print(f"::error::{system}: {word}" + (", nothing was tested there" if word == "no machine" else ""))
    return 0 if set(said.values()) == {"passed"} else 1


if __name__ == "__main__":
    sys.exit(main())
