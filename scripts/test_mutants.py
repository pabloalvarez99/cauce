"""mutants.sh on a tiny repository of its own: which lines it takes for changed."""
import pathlib
import shutil
import subprocess
import tempfile
import unittest

SCRIPT = pathlib.Path(__file__).resolve().parent / "mutants.sh"


class Changed(unittest.TestCase):
    def test_on_main_itself_the_last_commit_counts(self):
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
        git("update-ref", "refs/remotes/origin/main", "HEAD")
        # A cached download that is not the release: the script stops there, with no network.
        (repo / "target" / "tools").mkdir(parents=True)
        (repo / "target" / "tools" / "27.1.0-cargo-mutants-x86_64-unknown-linux-gnu.tar.gz").write_bytes(b"no")
        ran = subprocess.run([shutil.which("bash"), "scripts/mutants.sh"], cwd=repo, capture_output=True, text=True)
        self.assertNotIn("0 mutants", ran.stdout)
        self.assertNotEqual(ran.returncode, 0, ran.stdout)


if __name__ == "__main__":
    unittest.main()
