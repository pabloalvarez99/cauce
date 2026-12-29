"""The ten places printed in TOWN_PRIORITY.md are the ones the data give today."""
import unittest
from importlib.machinery import SourceFileLoader
from importlib.util import module_from_spec, spec_from_loader
from pathlib import Path

HERE = Path(__file__).resolve().parent
loader = SourceFileLoader("town_priority", str(HERE / "town-priority"))
tp = module_from_spec(spec_from_loader(loader.name, loader))
loader.exec_module(tp)


class Priority(unittest.TestCase):
    def test_the_document_shows_what_the_rule_gives(self):
        said = (HERE.parent / "TOWN_PRIORITY.md").read_text(encoding="utf-8")
        self.assertTrue(said.endswith("\n\n" + tp.table()), "run scripts/town-priority again")


if __name__ == "__main__":
    unittest.main()
