"""planted.py on tiny projects of its own: each way it has to turn red."""
import os
import pathlib
import shutil
import subprocess
import tempfile
import unittest
from unittest import mock

import planted

# Windows has a second way to link a folder, with no rights needed: the junction.
FOLDER_LINKS = ("symlink", "junction") if os.name == "nt" else ("symlink",)


def link_folder(kind, to, at):
    """The line of Python that makes `at` a link of this kind to the folder `to`."""
    if kind == "junction":
        return f"__import__('_winapi').CreateJunction({str(to)!r}, {str(at)!r})"
    return f"os.symlink({str(to)!r}, {str(at)!r})"

CODE = "def twice(x):\n    return 2 * x  # doubled\n"
TEST = """import unittest
import code_under_test


class Twice(unittest.TestCase):
    def test_twice(self):
        self.assertEqual(code_under_test.twice(3), 6)
"""


def folder(case):
    """A new folder that git can list, as planted.py copies what git would keep."""
    made = tempfile.TemporaryDirectory()
    case.addCleanup(made.cleanup)
    subprocess.run(["git", "init", "-q"], cwd=made.name, check=True)
    return pathlib.Path(made.name).resolve()


def files(root):
    """Every file below a folder, with what it holds and when it was last written."""
    return {p.relative_to(root).as_posix(): (p.read_bytes(), p.stat().st_mtime_ns)
            for p in root.rglob("*") if p.is_file() and ".git" not in p.parts}


def fault(find, replace, **other):
    return {"id": "one", "file": "code_under_test.py", "find": find, "replace": replace, "dir": ".",
            "test": ["test_code"], "caught_by": "Twice.test_twice", "harm": "A wrong figure.", **other}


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
        self.red("did not run and say no", fault("2 * x", "unknown_name"))

    def test_a_test_that_could_not_load_is_not_caught(self):
        (self.tree / "test_code.py").write_text(TEST.replace("import code_under_test", "from code_under_test import twice\nimport code_under_test"), encoding="utf-8")
        self.red("did not run and say no", fault("def twice", "def thrice"))

    def test_a_set_up_of_the_class_that_breaks_is_not_caught(self):
        (self.tree / "test_code.py").write_text(TEST.replace(
            "    def test_twice", "    @classmethod\n    def setUpClass(cls):\n        assert code_under_test.twice(3) == 6\n\n"
            "    def test_twice"), encoding="utf-8")
        self.red("did not run and say no", fault("2 * x", "3 * x"))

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
            return fault("2 * x", replace, file="src/lib.rs", test=["--lib"], caught_by="doubles")

        env = {**os.environ, "CARGO_TARGET_DIR": str(folder(self))}
        wrong, caught = planted.plant([one("2 * y")], tree, env, lambda line: None)
        self.assertEqual(caught, 0)
        self.assertIn("does not compile", wrong[0])
        self.assertEqual(planted.plant([one("3 * x")], tree, env, lambda line: None), ([], 1))


def rust_tree(case, code):
    tree = folder(case)
    (tree / "src").mkdir()
    shutil.copyfile(planted.ROOT / "rust-toolchain.toml", tree / "rust-toolchain.toml")
    (tree / "Cargo.toml").write_text(
        '[package]\nname = "tiny"\nversion = "0.0.0"\nedition = "2024"\n[workspace]\n', encoding="utf-8")
    (tree / "Cargo.lock").write_text('version = 4\n\n[[package]]\nname = "tiny"\nversion = "0.0.0"\n',
                                     encoding="utf-8")
    (tree / "src" / "lib.rs").write_text(code, encoding="utf-8")
    return tree, {**os.environ, "CARGO_TARGET_DIR": str(folder(case))}


class Doctest(unittest.TestCase):
    def test_a_doctest_cannot_be_the_test_that_notices(self):
        # cargo splits the name at its spaces, so it runs nothing; a doctest that does not compile
        # would otherwise be listed as a failed test.
        tree, env = rust_tree(self, "/// ```\n/// assert_eq!(tiny::twice(3), 6);\n/// ```\n"
                                    "pub fn twice(x: u32) -> u32 {\n    2 * x\n}\n")
        one = fault("fn twice", "fn thrice", file="src/lib.rs", test=["--doc"], caught_by="src/lib.rs - twice (line 1)")
        wrong, caught = planted.plant([one], tree, env, lambda line: None)
        self.assertEqual(caught, 0, wrong)
        self.assertIn("control", wrong[0])


WATER = "export function classify(depth) {\n  return depth > 1 ? 'deep' : 'shallow';\n}\n"
WATER_TEST = """import assert from 'node:assert';
import { beforeEach, before, describe, test } from 'node:test';
import { classify } from './water.ts';

test('deep water', () => assert.equal(classify(2), 'deep'));
"""


class TypeScript(unittest.TestCase):
    def plant(self, find, replace, tests=WATER_TEST, by="deep water", more=None, helpers=None):
        tree = folder(self)
        (tree / "package.json").write_text('{"type": "module"}', encoding="utf-8")
        (tree / "water.ts").write_text(WATER, encoding="utf-8")
        files = {"water.test.ts": tests, **(more or {})}
        for name, text in {**files, **(helpers or {})}.items():
            (tree / name).write_text(text, encoding="utf-8")
        one = fault(find, replace, file="water.ts", test=list(files), caught_by=by)
        return planted.plant([one], tree, dict(os.environ), lambda line: None)

    def not_caught(self, find, replace, tests=WATER_TEST, words="did not run and say no", **other):
        wrong, caught = self.plant(find, replace, tests, **other)
        self.assertEqual(caught, 0, wrong)
        self.assertIn(words, wrong[0])

    def test_an_assertion_that_fails_is_caught(self):
        self.assertEqual(self.plant("depth > 1", "depth > 3"), ([], 1))

    def test_a_test_that_could_not_load_is_not_caught(self):
        self.not_caught("export function", "function")

    def test_a_hook_that_breaks_is_not_caught(self):
        for hook in ("before", "beforeEach"):
            inside = f"{hook}(() => assert.equal(classify(2), 'deep'));\ntest('any', () => {{}});\n"
            tests = WATER_TEST.split("test('deep")[0]
            for body in (inside, f"describe('water', () => {{\n{inside}}});\n"):
                self.not_caught("depth > 1", "depth > 3", tests + body, by="any")

    def test_an_assertion_outside_every_test_is_not_caught(self):
        self.not_caught("depth > 1", "depth > 3",
                        WATER_TEST.split("test('deep")[0] + "assert.equal(classify(2), 'deep');\ntest('any', () => {});\n",
                        by="any")

    def test_an_error_that_no_assertion_saw_is_not_caught(self):
        self.not_caught("return depth", "return unknown")


    def test_another_test_in_red_does_not_count(self):
        other = "test('shallow water', () => assert.equal(classify(0), 'shallow'));\n"
        self.not_caught("'shallow';", "'dry';", WATER_TEST + other, words="SURVIVED")

    def test_a_pending_assertion_does_not_hide_a_file_that_did_not_load(self):
        todo = "import assert from 'node:assert';\nimport { test } from 'node:test';\ntest.todo('known', () => assert.equal(3, 2));\n"
        self.not_caught("export function", "function", more={"todo.test.ts": todo})

    def test_a_pending_test_cannot_be_the_one_that_notices(self):
        for pending in ("test.todo('pending', () => assert.equal(classify(2), 'deep'));\n",
                        "describe.todo('s', () => { test('pending', () => assert.equal(classify(2), 'deep')); });\n",
                        "test.skip('pending', () => {});\n"):
            self.not_caught("depth > 1", "depth > 3", WATER_TEST + pending, words="control", by="pending")

    def test_a_name_that_two_tests_have_is_refused(self):
        self.not_caught("depth > 1", "depth > 3", WATER_TEST + "test('deep water', () => {});\n", words="control")

    def test_the_same_name_in_another_file_or_group_is_another_test(self):
        # Without the export, the named test does not load and another of its name appears.
        other = ("import assert from 'node:assert';\nimport { describe, test } from 'node:test';\n"
                 "import * as water from './water.ts';\n"
                 "if (!water.classify) test('deep water', () => assert.fail());\n")
        self.not_caught("export function", "function", more={"other.test.ts": other})
        grouped = ("import assert from 'node:assert';\nimport { describe, test } from 'node:test';\n"
                   "import * as water from './water.ts';\n"
                   "describe(water.classify(2) === 'deep' ? 'water' : 'sand', () => {\n"
                   "  test('deep water', () => assert.equal(water.classify(2), 'deep'));\n});\n")
        self.not_caught("depth > 1", "depth > 3", grouped)

    def test_a_test_that_a_helper_registers_keeps_the_group_of_the_test_file(self):
        helper = ("import assert from 'node:assert';\nimport { test } from 'node:test';\n"
                  "import { classify } from './water.ts';\n"
                  "export const register = () => test('deep water', () => assert.equal(classify(2), 'deep'));\n")
        grouped = ("import { describe } from 'node:test';\nimport { classify } from './water.ts';\n"
                   "import { register } from './helper.ts';\n"
                   "describe(classify(2) === 'deep' ? 'water' : 'sand', () => { register(); });\n")
        self.not_caught("depth > 1", "depth > 3", grouped, helpers={"helper.ts": helper})

    def test_a_test_that_no_file_of_the_list_holds_is_refused(self):
        helper = ("import { test } from 'node:test';\n"
                  "export const register = () => test('deep water', () => {});\n")
        with self.assertRaisesRegex(planted.Red, "helper.ts"):
            self.plant("depth > 1", "depth > 3", "import { register } from './helper.ts';\nregister();\n",
                       helpers={"helper.ts": helper})

    def test_what_a_test_prints_is_not_its_verdict(self):
        printed = "console.log('[\"deep water\",\"said no\"]');\n"
        self.not_caught("export function", "function", WATER_TEST + printed)


class Named(unittest.TestCase):
    """Only the body of the named test, run and saying no, catches a fault."""

    def setUp(self):
        self.tree = folder(self)
        (self.tree / "code_under_test.py").write_text(CODE, encoding="utf-8")

    def plant(self, methods, **other):
        (self.tree / "test_code.py").write_text(TEST.split("    def test_twice")[0] + methods, encoding="utf-8")
        return planted.plant([fault("2 * x", "3 * x", **other)], self.tree, dict(os.environ), lambda line: None)

    def not_caught(self, methods, words="did not run and say no", **other):
        wrong, caught = self.plant(methods, **other)
        self.assertEqual(caught, 0, wrong)
        self.assertIn(words, wrong[0])

    RIGHT = "        self.assertEqual(code_under_test.twice(3), 6)\n"

    def test_a_set_up_or_tear_down_that_says_no_is_not_caught(self):
        for hook in ("setUp", "tearDown"):
            self.not_caught(f"    def {hook}(self):\n{self.RIGHT}\n    def test_twice(self):\n        pass\n",
                            words="did not run and say no")

    def test_another_test_in_red_does_not_count(self):
        self.not_caught(f"    def test_twice(self):\n        pass\n\n    def test_other(self):\n{self.RIGHT}", words="SURVIVED")

    def test_a_skipped_or_expected_failure_cannot_be_the_one_that_notices(self):
        for mark in ("skip('later')", "expectedFailure"):
            self.not_caught(f"    @unittest.{mark}\n    def test_twice(self):\n        self.fail()\n", words="control")

    def test_a_name_that_is_not_there_is_red(self):
        self.not_caught(f"    def test_twice(self):\n{self.RIGHT}", words="control", caught_by="Twice.test_thrice")

    def test_a_subtest_that_says_no_is_caught(self):
        body = f"    def test_twice(self):\n        with self.subTest():\n    {self.RIGHT}"
        self.assertEqual(self.plant(body), ([], 1))

    def test_an_async_body_that_says_no_is_caught(self):
        (self.tree / "test_code.py").write_text(
            TEST.replace("TestCase", "IsolatedAsyncioTestCase").replace("def test_twice", "async def test_twice"),
            encoding="utf-8")
        self.assertEqual(planted.plant([fault("2 * x", "3 * x")], self.tree, dict(os.environ), lambda line: None), ([], 1))


class Copies(unittest.TestCase):
    """Each run has its own copy, and once something ran there the script writes nothing in it."""

    def test_nothing_is_written_in_a_copy_after_its_first_test(self):
        source = folder(self)
        (source / "code_under_test.py").write_text(CODE, encoding="utf-8")
        (source / "test_code.py").write_text(TEST, encoding="utf-8")
        before, first, run = files(source), {}, planted.run

        def watched(command, where, env):
            first.setdefault(where, files(where))
            return run(command, where, env)

        faults = [fault("2 * x", "3 * x"), fault("2 * x", "4 * x", id="two")]
        # The copies are kept, to be read once everything has run.
        with mock.patch.object(planted, "run", watched), mock.patch.object(planted.shutil, "rmtree") as kept:
            self.assertEqual(planted.plant(faults, source, dict(os.environ), lambda line: None), ([], 2))
        for call in kept.call_args_list:
            self.addCleanup(shutil.rmtree, call.args[0])
        self.assertEqual(len(first), 3)  # one control and two faults
        for where, seen in first.items():
            self.assertFalse(where.is_relative_to(source))
            self.assertEqual(files(where), seen)
        self.assertEqual(files(source), before)

    def test_a_copy_is_deleted_without_following_the_links_a_test_left(self):
        for kind in FOLDER_LINKS:
            for swapped in ("part", "."):
                with self.subTest(kind=kind, swapped=swapped):
                    self.swap(kind, swapped)

    def swap(self, kind, swapped):
        """The test moves a folder of its copy away and leaves a link to `away` in its place."""
        source, away, seen = folder(self), folder(self), folder(self) / "seen"
        (away / "kept").write_text("d", encoding="utf-8")
        (source / "part").mkdir()
        (source / "part" / "code_under_test.py").write_text(CODE, encoding="utf-8")
        steps = ["copy = os.path.dirname(os.getcwd())",
                 f"open({str(seen)!r}, 'w').write(copy)",
                 "os.chdir(os.path.dirname(copy))",  # Windows does not rename the folder a process is in
                 f"moved = os.path.normpath(os.path.join(copy, {swapped!r}))",
                 "os.rename(moved, moved + '-moved')",
                 link_folder(kind, away, "MOVED").replace("'MOVED'", "moved")]
        (source / "part" / "test_code.py").write_text(
            TEST.replace("import code_under_test", "import os\nimport code_under_test")
            + "".join(f"        {line}\n" for line in steps), encoding="utf-8")
        one = fault("2 * x", "3 * x", file="part/code_under_test.py", dir="part")
        self.assertEqual(planted.plant([one], source, dict(os.environ), lambda line: None), ([], 1))
        self.assertEqual(files(away)["kept"][0], b"d")
        self.assertFalse(pathlib.Path(seen.read_text()).parent.exists())


class Outside(unittest.TestCase):
    """A fault may only name what is inside the copy."""

    def setUp(self):
        self.base = folder(self)
        self.tree = self.base / "copy"
        self.tree.mkdir()
        (self.tree / "code_under_test.py").write_text(CODE, encoding="utf-8")
        (self.tree / "test_code.py").write_text(TEST, encoding="utf-8")
        self.outside = self.base / "outside.py"
        self.outside.write_text(CODE, encoding="utf-8")
        os.utime(self.outside, (0, 0))

    def refused(self, **other):
        said = []
        wrong, caught = planted.plant([fault("2 * x", "3 * x", **other)], self.tree, dict(os.environ), said.append)
        self.assertEqual((caught, said), (0, []))
        self.assertEqual(len(wrong), 1, wrong)
        self.assertIn("outside the copy", wrong[0])
        self.assertEqual(self.outside.stat().st_mtime, 0)

    def test_a_file_with_two_dots(self):
        self.refused(file="../outside.py")

    def test_an_absolute_file(self):
        self.refused(file=str(self.outside))

    def test_a_file_behind_a_link(self):
        os.symlink(self.outside, self.tree / "link.py")
        self.refused(file="link.py")

    def test_a_folder_that_is_outside(self):
        os.symlink(self.base, self.tree / "up")
        for where in ("..", str(self.base), "up"):
            self.refused(dir=where)


class Rest(unittest.TestCase):
    def test_fewer_than_the_minimum_is_red(self):
        self.assertEqual(planted.too_few(6, 6), [])
        self.assertIn("at least 6", planted.too_few(5, 6)[0])
        self.assertTrue(planted.too_few(0, 0))

    def test_the_copy_holds_what_git_would_keep(self):
        source = folder(self)
        for name, text in ((".gitignore", "ignored\n"), ("tracked", "a"), ("new", "b"), ("ignored", "c")):
            (source / name).write_text(text, encoding="utf-8")
        subprocess.run(["git", "add", ".gitignore", "tracked"], cwd=source, check=True)
        target = folder(self) / "copy"
        planted.copy_tree(source, target)
        self.assertEqual(sorted(p.name for p in target.iterdir()), [".gitignore", "new", "tracked"])


if __name__ == "__main__":
    unittest.main()
