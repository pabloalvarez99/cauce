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

    def test_the_order_of_work_is_the_ten_by_people_near_a_watercourse(self):
        said = " ".join((HERE.parent / "TOWN_PRIORITY.md").read_text(encoding="utf-8").split()).casefold()
        ten = sorted(tp.order()[:10], key=lambda found: -found[-1])
        self.assertIn("more first: " + ", ".join(found[0][1] for found in ten).casefold() + ".", said)

    def test_the_proposal_for_the_next_ten_is_what_the_data_give(self):
        said = (HERE.parent / "TOWN_PRIORITY.md").read_text(encoding="utf-8")
        self.assertIn(tp.next_table(), said)


if __name__ == "__main__":
    unittest.main()
