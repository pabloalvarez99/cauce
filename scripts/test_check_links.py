"""check-links against a server on this machine, and the shape of the table it reads."""
import csv
import re
import http.server
import io
import tempfile
import threading
import unittest
from importlib.machinery import SourceFileLoader
from importlib.util import module_from_spec, spec_from_loader
from pathlib import Path

HERE = Path(__file__).resolve().parent
loader = SourceFileLoader("check_links", str(HERE / "check-links"))
cl = module_from_spec(spec_from_loader(loader.name, loader))
loader.exec_module(cl)

RECORD = b'<html><h1 class="title">Flood map of  Somewhere &amp; around</h1><input type="password"></html>'
PAGES = {
    "/map.pdf": (200, b"%PDF-1.7 rest"),
    "/gone.pdf": (404, b""),
    "/key.pdf": (401, b""),
    "/soft.pdf": (200, b"<html>Page not found</html>"),
    "/form.pdf": (200, b'<form><input type="password"></form>'),
    "/opac-detail.pl?biblionumber=1": (200, RECORD),
    "/opac-detail.pl?biblionumber=2": (200, b'<h1 class="title">Another thing</h1>'),
    "/login": (200, b"%PDF"),
    "/opac-detail.pl?biblionumber=4": (200, RECORD + b'<a href="/map.pdf">file</a>'),
    "/opac-detail.pl?biblionumber=3": (200, RECORD + b'<a href="/gone.pdf">file</a><a href="/map.pdf">file</a>'),
}


class Server(http.server.BaseHTTPRequestHandler):
    headers_seen = []
    paths_seen = []

    def do_GET(self):
        Server.headers_seen.append(dict(self.headers))
        Server.paths_seen.append(self.path)
        if self.path == "/flaky.pdf":
            status, body = (503, b"") if Server.paths_seen.count(self.path) < 3 else (200, b"%PDF")
            self.send_response(status)
            self.end_headers()
            self.wfile.write(body)
            return
        if self.path == "/moved.pdf":
            self.send_response(302)
            self.send_header("Location", "/login")
            self.send_header("Set-Cookie", "session=1")
            self.end_headers()
            return
        status, body = PAGES[self.path]
        self.send_response(status)
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def log_message(self, *args):
        pass


class Links(unittest.TestCase):
    def setUp(self):
        Server.headers_seen = []
        Server.paths_seen = []
        cl.Unhurried.pause = 0
        self.server = http.server.HTTPServer(("127.0.0.1", 0), Server)
        threading.Thread(target=self.server.serve_forever, daemon=True).start()
        self.addCleanup(self.server.server_close)
        self.addCleanup(self.server.shutdown)
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.folder = Path(folder.name)

    def run_on(self, *paths, covers=""):
        table = self.folder / "table.csv"
        with open(table, "w", newline="", encoding="utf-8") as handle:
            writer = csv.writer(handle)
            writer.writerow(["place", "title", "url", "covers_es"])
            for path in paths:
                url = f"http://127.0.0.1:{self.server.server_port}{path}" if path else ""
                writer.writerow(["SOMEWHERE", "Flood map of Somewhere & around", url, covers])
        out = io.StringIO()
        return cl.check(table, 0, out, retry_wait=0), out.getvalue()

    def test_good_links_pass_and_empty_ones_are_not_asked_for(self):
        code, said = self.run_on("/map.pdf", "/opac-detail.pl?biblionumber=1", "")
        self.assertEqual(code, 0, said)
        self.assertIn("2 links and 0 attached files, 0 with a problem", said)

    def test_each_failure_has_its_name(self):
        for path, word in [("/gone.pdf", "BROKEN"), ("/soft.pdf", "BROKEN"), ("/key.pdf", "LOCKED"),
                           ("/form.pdf", "LOCKED"), ("/moved.pdf", "LOCKED"),
                           ("/opac-detail.pl?biblionumber=2", "CHANGED")]:
            with self.subTest(path=path):
                code, said = self.run_on(path)
                self.assertEqual(code, 1)
                self.assertTrue(said.startswith(word), said)
                self.assertIn("shown for: SOMEWHERE", said)

    def test_a_passing_failure_is_tried_again_before_it_is_called_broken(self):
        code, said = self.run_on("/flaky.pdf")
        self.assertEqual(code, 0, said)
        self.assertEqual(len(Server.paths_seen), 3)

    def test_who_is_asked_how_many_times(self):
        self.run_on("/gone.pdf")
        self.assertEqual(Server.paths_seen.count("/gone.pdf"), 3)
        Server.paths_seen.clear()
        self.run_on("/key.pdf")
        self.assertEqual(Server.paths_seen, ["/key.pdf"])
        Server.paths_seen.clear()
        self.run_on("/opac-detail.pl?biblionumber=3", covers="no abria (error 404).")
        self.assertEqual(Server.paths_seen.count("/gone.pdf"), 1)

    def test_a_live_record_with_a_dead_file_is_reported(self):
        code, said = self.run_on("/opac-detail.pl?biblionumber=3")
        self.assertEqual(code, 1)
        self.assertIn("2 attached files, 1 with a problem", said)
        self.assertIn("/gone.pdf\n  HTTP 404; file offered by", said)

    def test_a_dead_file_the_table_already_tells_about_is_not_news(self):
        code, said = self.run_on("/opac-detail.pl?biblionumber=3", covers="no abria (error 404).")
        self.assertEqual(code, 0)
        self.assertIn("0 with a problem, 1 dead files", said)

    def test_a_file_that_comes_back_is_reported(self):
        code, said = self.run_on("/opac-detail.pl?biblionumber=4", covers="no abria (error 404).")
        self.assertEqual(code, 1)
        self.assertIn("it does now", said)

    def test_sends_nothing_that_names_anybody_and_writes_nothing(self):
        self.run_on("/moved.pdf")
        self.assertEqual(len(Server.headers_seen), 2)
        for headers in Server.headers_seen:
            self.assertEqual(headers["User-Agent"], "link-check/1.0")
            self.assertFalse({"Cookie", "Referer", "From", "Authorization"} & set(headers))
        self.assertEqual([p.name for p in self.folder.iterdir()], ["table.csv"])


class Table(unittest.TestCase):
    def test_every_listed_place_has_a_row_and_says_when_nothing_was_found(self):
        data = HERE.parent / "data"
        with open(data / "official-maps.csv", newline="", encoding="utf-8") as handle:
            rows = list(csv.DictReader(handle))
        have = {(row["comuna"], row["place"]) for row in rows}
        listed = set()
        for region in ("atacama", "coquimbo", "antofagasta"):
            with open(data / "towns" / f"{region}-places.csv", newline="", encoding="utf-8") as handle:
                listed |= {(row["comuna"], row["place"]) for row in csv.DictReader(handle)}
        self.assertEqual(listed - have, set())
        for row in rows:
            self.assertEqual(row["url"] == "", row["title"] == "no encontramos", row)
            self.assertNotIn("/Archivos/", row["url"], "link the record, not the file")

    def test_the_counts_in_data_md_are_those_of_the_table(self):
        root = HERE.parent
        said = re.search(
            r"(\d+) of (\d+) distinct comuna and place names have a document and (\d+) say `no\s+encontramos`",
            (root / "DATA.md").read_text(encoding="utf-8"),
        )
        self.assertIsNotNone(said, "DATA.md no longer states the counts")
        listed = set()
        for region in ("atacama", "coquimbo", "antofagasta"):
            with open(root / "data" / "towns" / f"{region}-places.csv", newline="", encoding="utf-8") as handle:
                listed |= {(row["comuna"], row["place"]) for row in csv.DictReader(handle)}
        with open(root / "data" / "official-maps.csv", newline="", encoding="utf-8") as handle:
            found = {(row["comuna"], row["place"]) for row in csv.DictReader(handle) if row["url"]}
        with_one = len(listed & found)
        self.assertEqual(tuple(map(int, said.groups())), (with_one, len(listed), len(listed) - with_one))

    def test_a_dead_file_is_told_with_the_day_it_was_tried_and_the_record_linked(self):
        with open(HERE.parent / "data" / "official-maps.csv", newline="", encoding="utf-8") as handle:
            rows = [row for row in csv.DictReader(handle) if cl.KNOWN in row["covers_es"]]
        self.assertTrue(rows)
        for row in rows:
            self.assertTrue(cl.is_record(row["url"]), row)
            self.assertRegex(row["covers_es"], r"no abría el \d{4}-\d\d-\d\d \(error 404\)")
            self.assertRegex(row["covers_en"], r"did not open on \d{4}-\d\d-\d\d \(error 404\)")


if __name__ == "__main__":
    unittest.main()
