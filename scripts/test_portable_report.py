import unittest

from portable_report import report

RAN = {"runner_id": 7, "steps": [{}]}


def job(name, conclusion="success", **other):
    return {"name": name, "conclusion": conclusion, **RAN, **other}


def jobs(**macos):
    return [job("ubuntu: digest"), job("macos: digest and checks", **macos),
            job("windows: digest"), job("windows: checks")]


class Report(unittest.TestCase):
    def test_all_passed(self):
        self.assertEqual(report(jobs()), {"ubuntu": "passed", "macos": "passed", "windows": "passed"})

    def test_a_job_that_never_had_a_runner_is_not_a_failure_nor_green(self):
        # As GitHub listed the macOS jobs of run 52780999496.
        said = report(jobs(conclusion="cancelled", runner_id=0, steps=[]))
        self.assertEqual(said["macos"], "no machine")

    def test_a_job_that_ran_and_did_not_succeed_failed(self):
        for conclusion in ("failure", "cancelled", "timed_out", None):
            self.assertEqual(report(jobs(conclusion=conclusion))["macos"], "failed", conclusion)

    def test_a_failure_says_more_than_a_missing_machine(self):
        listed = jobs()
        listed[2] = job("windows: digest", "failure")
        listed[3] = job("windows: checks", "cancelled", runner_id=0, steps=[])
        self.assertEqual(report(listed)["windows"], "failed")

    def test_a_job_that_is_not_listed_is_not_green(self):
        self.assertEqual(report(jobs()[:3])["windows"], "failed")
        self.assertEqual(set(report([]).values()), {"failed"})


if __name__ == "__main__":
    unittest.main()
