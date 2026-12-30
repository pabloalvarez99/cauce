"""The documents on each town keep their safety texts, and their links lead somewhere."""
import re
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
FOLDER = ROOT / "docs" / "pueblos"
INDEX = FOLDER / "README.md"
TOWNS = sorted(set(FOLDER.glob("*.md")) - {INDEX})
SENAPRED_END = "aléjate del curso de ríos, esteros y quebradas.»"
UNKNOWN_POINT = (
    "Si tienes que salir y no conoces un Punto de Encuentro para aluviones, o no puedes "
    "llegar a él, no esperes: aléjate ya de ríos, esteros y quebradas, y de las calles "
    "por donde baje agua o barro."
)
UNKNOWN_POINT_EN = (
    "If you have to leave and do not know of a Meeting Point for mudflows, or cannot "
    "get to it, do not wait: move away now from rivers, streams and ravines, and from "
    "streets where water or mud is coming down."
)

NO_CROSS = (
    "No cruces ríos, esteros ni quebradas, ni calles con agua, barro o escombros, "
    "aunque ya no se muevan: ni a pie ni en auto, ni siquiera para llegar a un Punto de "
    "Encuentro. Si vas manejando, aléjate del lugar."
)
NO_CROSS_EN = (
    "Do not cross rivers, streams or ravines, or streets with water, mud or debris, "
    "even if it has stopped moving: not on foot, not by car, not even to reach a "
    "Meeting Point. If you are driving, move away from the place."
)
GO_BACK = "Vuelve a tu hogar cuando las autoridades indiquen que es seguro hacerlo."

CANNOT_LEAVE = (
    "Si el aluvión se está acercando y no puedes evacuar hacia un Punto de Encuentro, "
    "evacua hacia zonas superiores de casas, techos, edificios u otra estructura."
)

NOT_TSUNAMI = "Un Punto de Encuentro de tsunami no es para aluviones."
NOT_TSUNAMI_EN = "A tsunami Meeting Point is not for mudflows."
NO_BRIDGE = "No te quedes en un puente ni en un badén."
NO_BRIDGE_EN = "Do not stay on a bridge or at a ford."

NOT_EVEN_DRY = "En una emergencia no lo cruces, aunque se vea seco, ni para llegar al Punto de Encuentro."
# A crossing forbidden only while there is water reads as allowed once there is none.
ONLY_WHILE_WET = re.compile(r"[Nn]o (?:lo |la )?(?:cruces|atravieses|pases)\b[^.]*(?:con agua|amain|crec)[^.]*\.")


def flat(path):
    """The text on one line, without bold marks, so that wrapping changes nothing."""
    return " ".join(path.read_text(encoding="utf-8").replace("**", "").split())


def internal_links(path):
    text = path.read_text(encoding="utf-8")
    for target in re.findall(r"\]\(\s*<?([^)>\s]+)", text):
        if not re.match(r"[a-z]+:|#", target):
            yield target, (path.parent / target.split("#")[0]).resolve()


class TownDocs(unittest.TestCase):
    def test_the_index_lists_every_town_and_the_readme_links_the_index(self):
        self.assertTrue(TOWNS)
        listed = {found for _, found in internal_links(INDEX)}
        self.assertEqual({town.resolve() for town in TOWNS}, listed)
        self.assertIn(INDEX.resolve(), [found for _, found in internal_links(ROOT / "README.md")])

    def test_a_place_without_a_plan_or_report_is_not_told_it_is_safe(self):
        cells = []
        for page in ROOT.glob("QUEBRADAS*.md"):
            cells += [c.strip() for c in page.read_text(encoding="utf-8").split("|") if "No hallamos plano ni informe" in c]
        self.assertTrue(cells)
        self.assertEqual({"No hallamos plano ni informe. Eso no significa que estés a salvo."}, set(cells))

    def test_every_internal_link_leads_to_a_file_of_the_repository(self):
        for page in [INDEX, *TOWNS]:
            for target, found in internal_links(page):
                with self.subTest(page=page.name, link=target):
                    self.assertTrue(found.is_file() and found.is_relative_to(ROOT))

    def test_every_page_says_that_not_listed_is_not_safe(self):
        for page in [INDEX, *TOWNS]:
            with self.subTest(page=page.name):
                said = flat(page).partition(" ## ")[0].partition("SENAPRED aconseja")[0]
                self.assertRegex(said, r"no aparece aquí, no significa que estés a salvo")

    def test_every_page_gives_the_advice_of_senapred(self):
        for page in [INDEX, *TOWNS]:
            with self.subTest(page=page.name):
                said = flat(page)
                self.assertIn("aléjate del curso de ríos, esteros y quebradas", said)
                self.assertIn("https://senapred.cl/aluviones/", said)

    def test_every_town_warns_about_dry_weather_floods_before_the_evacuation_maps(self):
        for page in TOWNS:
            with self.subTest(page=page.name):
                before, maps, _ = flat(page).partition(" ## Planos de evacuación ")
                self.assertTrue(maps)
                self.assertIn("Puede bajar un aluvión aunque aquí no llueva.", before)
                self.assertIn(UNKNOWN_POINT, before.partition(SENAPRED_END)[2])

    def test_the_index_says_what_to_do_without_a_known_meeting_point(self):
        self.assertIn(UNKNOWN_POINT, flat(INDEX).partition(SENAPRED_END)[2])

    def test_every_page_says_what_to_do_when_it_is_too_late_to_leave(self):
        for page in [INDEX, *TOWNS, ROOT / "EVACUATION.md", ROOT / "web" / "src" / "i18n.ts"]:
            with self.subTest(page=page.name):
                self.assertIn(CANNOT_LEAVE, flat(page))
                # Nobody waits for the way to be cut before going up.
                self.assertNotIn("Si ya no puedes salir", flat(page))
                self.assertIn(GO_BACK, flat(page))

    def test_the_meeting_points_are_not_those_for_a_tsunami(self):
        for page in [INDEX, *TOWNS, ROOT / "EVACUATION.md"]:
            with self.subTest(page=page.name):
                said = flat(page)
                self.assertIn(NOT_TSUNAMI, said)
                # Read before the order to go to one.
                self.assertLess(said.index(NOT_TSUNAMI), said.index("Si debes evacuar, hazlo"))
        texts = (ROOT / "web" / "src" / "i18n.ts").read_text(encoding="utf-8")
        for said in (NOT_TSUNAMI, NOT_TSUNAMI_EN):
            self.assertIn(said, texts)

    def test_nobody_is_left_waiting_on_a_bridge(self):
        for page in [INDEX, *TOWNS, ROOT / "EVACUATION.md"]:
            with self.subTest(page=page.name):
                self.assertIn(f"u otra estructura.» {NO_BRIDGE}", flat(page))
        texts = (ROOT / "web" / "src" / "i18n.ts").read_text(encoding="utf-8")
        for said in (NO_BRIDGE, NO_BRIDGE_EN):
            self.assertIn(said, texts)

    def test_not_crossing_is_said_to_everybody(self):
        for page in [INDEX, *TOWNS, ROOT / "EVACUATION.md"]:
            with self.subTest(page=page.name):
                # A paragraph of its own, not the end of the one on unknown Meeting Points.
                paragraphs = [" ".join(p.replace("**", "").split()) for p in page.read_text(encoding="utf-8").split("\n\n")]
                self.assertTrue(any(p.strip("«»").endswith(NO_CROSS) and UNKNOWN_POINT not in p for p in paragraphs))
        texts = (ROOT / "web" / "src" / "i18n.ts").read_text(encoding="utf-8")
        for said in (NO_CROSS, NO_CROSS_EN):
            self.assertIn(said, texts)
        self.assertIn(NO_CROSS_EN, flat(ROOT / "EVACUATION.md"))

    def test_no_crossing_is_forbidden_only_while_it_carries_water(self):
        found = 0
        for page in [INDEX, *TOWNS]:
            said = flat(page).replace(NO_CROSS, "")
            for warning in ONLY_WHILE_WET.finditer(said):
                found += 1
                with self.subTest(page=page.name, said=warning[0]):
                    self.assertTrue(said[warning.end():].lstrip().startswith(NOT_EVEN_DRY))
        self.assertGreaterEqual(found, 3, "the pattern no longer finds the warnings on fords")

    def test_the_evacuation_page_gives_the_sentence_in_both_languages(self):
        said = flat(ROOT / "EVACUATION.md")
        self.assertIn(UNKNOWN_POINT, said)
        self.assertIn(UNKNOWN_POINT_EN, said)

    def test_the_web_page_says_the_same_sentence_as_the_documents(self):
        texts = (ROOT / "web" / "src" / "i18n.ts").read_text(encoding="utf-8")
        self.assertIn(UNKNOWN_POINT, texts)
        self.assertIn(UNKNOWN_POINT_EN, texts)

    def test_every_page_says_what_we_do_not_know(self):
        for page in [INDEX, *TOWNS]:
            with self.subTest(page=page.name):
                self.assertIn("\n## Lo que no sabemos\n", page.read_text(encoding="utf-8"))


if __name__ == "__main__":
    unittest.main()
