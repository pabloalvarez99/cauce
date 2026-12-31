"""Runs one unittest test for planted.py, from the folder it starts in, and writes what that test said
to a file: "passed", "said no" (its own body failed an assertion) or nothing."""
import os
import sys
import unittest

name, verdict = sys.argv[1:]
sys.path[0] = os.getcwd()  # as `-m unittest` does: the copy's modules, never the ones beside this file
suite = list(unittest.defaultTestLoader.loadTestsFromName(name))
# A module that did not load comes back as a test of another name.
if len(suite) != 1 or suite[0].id() != name:
    sys.exit(f"planted: there is no test {name}")
test, ran, said, inside = suite[0], [], [], []
call = test._callTestMethod  # the body alone, sync or async: not setUp, tearDown or cleanups


def body(method):
    ran.append(True)
    inside.append(True)
    try:
        call(method)
    except test.failureException:
        said.append(True)
        raise
    finally:
        inside.pop()


class Result(unittest.TextTestResult):
    def addSubTest(self, case, subtest, error):
        if inside and error and issubclass(error[0], case.failureException):
            said.append(True)
        super().addSubTest(case, subtest, error)


test._callTestMethod = body
result = unittest.TextTestRunner(resultclass=Result).run(unittest.TestSuite([test]))  # a suite, so that setUpClass and setUpModule run
passed = ran and result.wasSuccessful() and not result.skipped and not result.expectedFailures
with open(verdict, "w", encoding="utf-8") as out:
    out.write("said no" if said and result.failures else "passed" if passed else "")
sys.exit(not result.wasSuccessful())
