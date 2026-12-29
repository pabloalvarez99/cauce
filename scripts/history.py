#!/usr/bin/env python3
"""What happened before in each listed place: data/history.csv, one published
record per line, spread over the places of data/towns.

A record of scope "lugar" or "sector" goes to that place, one of scope "comuna"
to every listed place of the comuna, and says so. A place with no record says
so too.

Usage: history.py [--check]
"""
import csv
import io
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
NONE = "No encontramos registro. Eso no significa que nunca haya pasado."
READ_THIS = ("Hechos publicados, no una lista completa ni un mapa de riesgo / "
             "Published records, neither complete nor a risk map")
SCOPE = {"lugar": "nombra este lugar", "sector": "nombra el sector o la quebrada",
         "comuna": "habla de la comuna, no de este lugar en particular"}


def read(path):
    with open(path, newline="", encoding="utf-8") as f:
        return list(csv.DictReader(f))


def table():
    places = [r for region in ("atacama", "coquimbo", "antofagasta")
              for r in read(ROOT / f"data/towns/{region}-places.csv")]
    records = read(ROOT / "data/history.csv")
    listed = {(p["comuna"], p["place"]) for p in places}
    comunas = {p["comuna"] for p in places}
    for r in records:
        known = r["comuna"] in comunas if r["scope"] == "comuna" else (r["comuna"], r["place"]) in listed
        if not known or (r["scope"] == "comuna") != (r["place"] == ""):
            sys.exit(f"a record for no listed place: {r}")
    out = io.StringIO()
    w = csv.writer(out, lineterminator="\n")
    w.writerow(["comuna", "place", "date", "scope", "what", "source", "url", "read_this"])
    for comuna, place in sorted(listed):
        mine = sorted((r for r in records if r["comuna"] == comuna and r["place"] in ("", place)),
                      key=lambda r: (r["date"], r["url"]), reverse=True)
        for r in mine:
            w.writerow([comuna, place, r["date"], SCOPE[r["scope"]], r["what"], r["source"], r["url"], READ_THIS])
        if not mine:
            w.writerow([comuna, place, "", "", NONE, "", "", READ_THIS])
    return out.getvalue()


def main():
    path, text = ROOT / "data/towns/history.csv", table()
    if "--check" in sys.argv[1:]:
        if path.read_text(encoding="utf-8") != text:
            sys.exit("data/towns/history.csv is not what data/history.csv gives")
        return
    path.write_text(text, encoding="utf-8", newline="\n")


if __name__ == "__main__":
    main()
