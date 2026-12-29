# What happened before, by place

`data/history.csv` holds one published record per line: date, the place or comuna
it names, what it says, and the official document. `scripts/history.py` spreads
them over the places of `data/towns` into `data/towns/history.csv`, which `ci.sh`
checks. No names of victims and no counts per place.

The lists have 151 rows, one per census locality. Two localities of Paihuano,
Pisco Elqui and La Jarilla, hold a place with the same name, Pisco Elqui, and a
record cannot tell them apart: they share one entry here. So of 150 listed places
(name and comuna), 16 are named by a record, 70 only have
one about their comuna, and 64 have none. **"No record" does not mean it never
happened.** This is a short search, not a catalogue:

- MOP, *Diagnóstico de la vulnerabilidad de las obras MOP* (2018): event sheets
  for March 2015, from ONEMI and DOH.
- Titles of documents in SERNAGEOMIN's library catalogue. The documents
  themselves answered 404 on 29 December 2026, so a line quotes the title and
  says no more than it.
- A MOP news item of 21 July 2026. Some of its lines are about cut roads and
  floods, not mudflows at the place; each says what the item says.

Not searched: events before 1991, municipal and regional archives, the press
(not an official source) and SENAPRED's event reports, whose site excludes its
search from automated clients.
