"""planted.py on tiny projects of its own: each way it has to turn red."""
import os
import pathlib
import shutil
import subprocess
import tempfile
import unittest

import planted

CODE = "def twice(x):\n    return 2 * x  # doubled\n"
TEST = """import unittest
import code_under_test


class Twice(unittest.TestCase):
    def test_twice(self):
        self.assertEqual(code_under_test.twice(3), 6)
"""


def folder(case):
    made = tempfile.TemporaryDirectory()
    case.addCleanup(made.cleanup)
    return pathlib.Path(made.name)


def fault(find, replace, **other):
    return {"id": "one", "file": "code_under_test.py", "find": find, "replace": replace, "dir": ".",
            "test": ["python3", "-B", "-m", "unittest", "test_code"], "harm": "A wrong figure.", **other}


class Python(unittest.TestCase):
    def setUp(self):
        self.tree = folder(self)
        (self.tree / "code_under_test.py").write_text(CODE, encoding="utf-8")
        (self.tree / "test_code.py").write_text(TEST, encoding="utf-8")

    def plant(self, *faults):
        wrong, caught = planted.plant(list(faults), self.tree, dict(os.environ), lambda line: None)
        self.assertEqual((self.tree / "code_under_test.py").read_text(encoding="utf-8"), CODE)
        return wrong, caught

    def red(self, words, *faults):
        wrong, caught = self.plant(*faults)
        self.assertEqual(caught, 0)
        self.assertEqual(len(wrong), 1, wrong)
        self.assertIn(words, wrong[0])

    def test_a_wrong_result_is_caught(self):
        self.assertEqual(self.plant(fault("2 * x", "3 * x")), ([], 1))

    def test_a_fault_that_changes_nothing_is_red(self):
        self.red("SURVIVED", fault("# doubled", "# tripled"))

    def test_a_text_that_is_not_there_is_red(self):
        self.red("0 times", fault("4 * x", "5 * x"))

    def test_a_text_that_is_there_twice_is_red(self):
        self.red("2 times", fault("x", "y"))

    def test_a_fault_that_does_not_compile_is_red_and_not_caught(self):
        self.red("does not compile", fault("2 * x", "2 *"))

    def test_an_error_that_no_assertion_saw_is_not_caught(self):
        self.red("no test reported a failure", fault("2 * x", "unknown_name"))

    def test_a_control_that_is_red_stops_everything(self):
        (self.tree / "test_code.py").write_text(TEST.replace("6)", "7)"), encoding="utf-8")
        self.red("control", fault("2 * x", "3 * x"))

    def test_a_control_that_runs_no_test_is_not_green(self):
        (self.tree / "test_code.py").write_text("", encoding="utf-8")
        self.red("control", fault("2 * x", "3 * x"))


class Rust(unittest.TestCase):
    def test_a_compile_error_is_told_apart_from_a_failing_test(self):
        tree = folder(self)
        (tree / "src").mkdir()
        shutil.copyfile(planted.ROOT / "rust-toolchain.toml", tree / "rust-toolchain.toml")
        (tree / "Cargo.toml").write_text(
            '[package]\nname = "tiny"\nversion = "0.0.0"\nedition = "2024"\n[workspace]\n', encoding="utf-8")
        (tree / "Cargo.lock").write_text('version = 4\n\n[[package]]\nname = "tiny"\nversion = "0.0.0"\n',
                                         encoding="utf-8")
        (tree / "src" / "lib.rs").write_text(
            "pub fn twice(x: u32) -> u32 {\n    2 * x\n}\n"
            "#[test]\nfn doubles() {\n    assert_eq!(twice(3), 6);\n}\n", encoding="utf-8")

        def one(replace):
            return fault("2 * x", replace, file="src/lib.rs", test=["cargo", "test", "--locked"])

        env = {**os.environ, "CARGO_TARGET_DIR": str(tree / "target")}
        wrong, caught = planted.plant([one("2 * y")], tree, env, lambda line: None)
        self.assertEqual(caught, 0)
        self.assertIn("does not compile", wrong[0])
        self.assertEqual(planted.plant([one("3 * x")], tree, env, lambda line: None), ([], 1))


class Rest(unittest.TestCase):
    def test_fewer_than_the_minimum_is_red(self):
        self.assertEqual(planted.too_few(6, 6), [])
        self.assertIn("at least 6", planted.too_few(5, 6)[0])
        self.assertTrue(planted.too_few(0, 0))

    def test_the_copy_holds_what_git_would_keep(self):
        source, target = folder(self), folder(self) / "copy"
        subprocess.run(["git", "init", "-q"], cwd=source, check=True)
        for name, text in ((".gitignore", "ignored\n"), ("tracked", "a"), ("new", "b"), ("ignored", "c")):
            (source / name).write_text(text, encoding="utf-8")
        subprocess.run(["git", "add", ".gitignore", "tracked"], cwd=source, check=True)
        planted.copy_tree(source, target)
        self.assertEqual(sorted(p.name for p in target.iterdir()), [".gitignore", "new", "tracked"])


if __name__ == "__main__":
    unittest.main()
