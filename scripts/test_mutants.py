"""mutants.sh on a tiny repository of its own: which lines it takes for changed."""
import json
import os
import pathlib
import shutil
import subprocess
import tempfile
import unittest

SCRIPT = pathlib.Path(__file__).resolve().parent / "mutants.sh"


class Changed(unittest.TestCase):
    def test_on_main_itself_the_last_commit_counts(self):
        self.counts(pushed=False)

    def test_on_main_itself_every_commit_of_the_push_counts(self):
        self.counts(pushed=True)

    def counts(self, pushed):
        made = tempfile.TemporaryDirectory()
        self.addCleanup(made.cleanup)
        repo = pathlib.Path(made.name)

        def git(*args):
            subprocess.run(["git", "-c", "user.name=t", "-c", "user.email=t@example.invalid",
                            "-c", "commit.gpgsign=false", *args], cwd=repo, check=True, capture_output=True)

        (repo / "scripts").mkdir()
        shutil.copyfile(SCRIPT, repo / "scripts" / "mutants.sh")
        (repo / ".gitignore").write_text("target/\n", encoding="utf-8")
        git("init", "-q")
        git("add", ".")
        git("commit", "-qm", "base")
        (repo / "lib.rs").write_text("pub fn twice(x: u32) -> u32 {\n    2 * x\n}\n", encoding="utf-8")
        git("add", ".")
        git("commit", "-qm", "code")
        env = {k: v for k, v in os.environ.items() if k != "GITHUB_EVENT_PATH"}
        if pushed:
            before = subprocess.run(["git", "rev-parse", "HEAD^"], cwd=repo, check=True, capture_output=True,
                                    text=True).stdout.strip()
            (repo / "notes").write_text("no Rust here\n", encoding="utf-8")
            git("add", ".")
            git("commit", "-qm", "notes")
            (repo / "target").mkdir()
            (repo / "target" / "event.json").write_text(json.dumps({"before": before}), encoding="utf-8")
            env["GITHUB_EVENT_PATH"] = str(repo / "target" / "event.json")
        git("update-ref", "refs/remotes/origin/main", "HEAD")
        # A cached download that is not the release: the script stops there, with no network.
        (repo / "target" / "tools").mkdir(parents=True, exist_ok=True)
        (repo / "target" / "tools" / "27.1.0-cargo-mutants-x86_64-unknown-linux-gnu.tar.gz").write_bytes(b"no")
        ran = subprocess.run([shutil.which("bash"), "scripts/mutants.sh"], cwd=repo, capture_output=True, text=True, env=env)
        self.assertNotIn("0 mutants", ran.stdout)
        self.assertNotEqual(ran.returncode, 0, ran.stdout)


if __name__ == "__main__":
    unittest.main()
