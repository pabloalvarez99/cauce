#!/usr/bin/env python3
"""Write QUEBRADAS*.md from the town tables, the comparison with the official river
network and the table of official documents.

`--check` writes nothing and fails if the file is not up to date.
"""
import csv
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
RECORD = "https://catalogobiblioteca.sernageomin.cl/cgi-bin/koha/opac-detail.pl?biblionumber="


def read(name):
    with open(ROOT / "data" / "towns" / name, newline="", encoding="utf-8") as f:
        return list(csv.DictReader(f))


def emergency():
    """The emergency numbers, on one line, with the day they were read."""
    with open(ROOT / "data" / "emergency.csv", newline="", encoding="utf-8") as f:
        rows = list(csv.DictReader(f))
    short = {
        "131": "ambulancia (SAMU)", "132": "Bomberos", "133": "Carabineros",
        "130": "incendios forestales (CONAF)", "134": "PDI", "137": "rescate marítimo",
    }
    assert {r["number"] for r in rows} == set(short), "a number without its Spanish name"
    day = {r["consulted"] for r in rows}
    assert len(day) == 1, "numbers read on different days"
    year, month, date = day.pop().split("-")
    numbers = " · ".join(f"**{r['number']}** {short[r['number']]}" for r in rows)
    return f"Emergencias: {numbers} (consultados el {date}-{month}-{year})."


REGIONS = {
    "atacama": ("Atacama", "QUEBRADAS.md", ""),
    "antofagasta": ("Antofagasta", "QUEBRADAS-ANTOFAGASTA.md", "antofagasta-"),
    "coquimbo": ("Coquimbo", "QUEBRADAS-COQUIMBO.md", "coquimbo-"),
}


def comparison(prefix):
    """The rows of the 200 m rule of CHANNEL_CHECK.md, one per place compared."""
    return [r for r in read(f"{prefix}channel-check.csv") if r["tolerance_m"] == "200"]


def found(row):
    """What the computation finds of the official watercourses of one place."""
    total = int(row["official"])
    if total == 0:
        return "el mapa oficial no dibuja ninguno a 500 m o menos"
    return f"encontramos {row['found']} de {total}"


def totals(prefix):
    """Every place of the region against the official network."""
    rows = read(f"{prefix}channel-all.csv")
    return len(rows), *(
        sum(int(r[k]) for r in rows) for k in ("official", "found", "missing", "computed_extra")
    )


def checked(prefix):
    """How the computed lines compare with the official network."""
    rows = comparison(prefix)
    match, extra, covered, missing = (
        sum(int(r[k]) for r in rows)
        for k in ("computed_match", "computed_extra", "official_covered", "official_missing")
    )
    places, official, seen, lost, surplus = totals(prefix)
    small = sum(float(r["largest_catchment_km2"]) < 1 for r in read(f"{prefix}channel-missing.csv"))
    return [
        "### Manda el mapa oficial",
        "",
        "**Para saber por dónde hay un cauce, mire primero la red oficial** («Red hidrográfica»,",
        "Biblioteca del Congreso Nacional de Chile,",
        "[descarga](https://www.bcn.cl/siit/mapas_vectoriales)). Es **referencial**: puede faltar",
        "un cauce o estar corrido. Lo nuestro es un complemento: **calculado, puede fallar**.",
        "Un cauce que no está en ningún mapa puede existir igual.",
        "",
        f"**En los {places} poblados encontramos {seen} de {official} cauces oficiales: se nos escapan",
        f"{lost}**, y {surplus} tramos calculados no están en el mapa oficial (sobran). Se cuentan los",
        "cauces a 500 m o menos de las manzanas; «encontrar» es pasar a 200 m o menos.",
        "",
        f"En los {len(rows)} poblados de más habitantes, comparados primero: de {match + extra} tramos calculados, {match} coinciden",
        f"y {extra} no están en el mapa oficial; de {covered + missing} cauces de esa red, {missing} no aparecen en el",
        "cálculo. De los que faltan, con menos de 1 km² de cuenca en nuestro relieve (no dibujamos",
        f"nada tan chico): {small}; con cuenca suficiente, pero nuestra línea va por otro lado: {missing - small}.",
        "Nadie lo revisó en terreno. Detalle: [CHANNEL_CHECK.md](CHANNEL_CHECK.md).",
    ]


def links(documents):
    if not documents:
        return "No hallamos plano ni informe. Eso no significa que estés a salvo."
    return "<br>".join(
        f"[{'Plano' if d['kind'] == 'map' else 'Informe'} {d['year']} ({d['catalog_record']})]"
        f"({RECORD}{d['catalog_record']})"
        for d in documents
    )


def named(r, twice):
    name = r["place"]
    if (r["comuna"], name) in twice:
        name += f", localidad {r['locality']}"
    return f"{name} ({r['comuna']})"


def table(rows, studies, counts, twice):
    out = [
        "| Poblado (comuna) | Cauces oficiales | Cauce más cercano | Personas a ≤200 m | Personas a ≤500 m | Habitantes | SERNAGEOMIN |",
        "|---|---|---|---:|---:|---:|---|",
    ]
    for r in rows:
        documents = (
            "Aún no buscamos"
            if studies is None
            else links([s for s in studies if s["place"] == r["place"]])
        )
        out.append(
            f"| {named(r, twice)} | {found(counts[key(r)])} | {LAYER[r['nearest_line']]} "
            f"| {int(r['people_within_200_m']):,} "
            f"| {int(r['people_within_500_m']):,} | {int(r['people']):,} "
            f"| {documents} |"
        )
    return out


# Which layer holds the closest line, as scripts and the town tables say it.
LAYER = {
    "official": "mapa oficial",
    "computed": "calculado, puede fallar",
    "both": "mapa oficial y calculado",
}
NOT_FOUND = "No encontramos uno, y eso no significa que estés a salvo."


def key(r):
    return r["comuna"], r["locality"], r["place"]


def heading(title, region):
    return [
        f"# Cauces junto a poblados de {title}",
        "",
        "<!-- Generated by scripts/quebradas.py; do not edit. -->",
        "",
        emergency(),
        "",
        f"**La lista solo trae ciudades, pueblos y aldeas de {title}, no las zonas rurales:"
        " si tu lugar no aparece, no significa que estés a salvo.**",
        "",
        "Otras regiones: " + " · ".join(
            f"[{t}]({f})" for k, (t, f, _) in REGIONS.items() if k != region
        ) + ".",
        "",
    ]


SOURCES = [
    "## Fuentes",
    "",
    "Red hidrográfica: Biblioteca del Congreso Nacional de Chile. Población: adaptado de INE,",
    "Censo de Población y Vivienda 2024, CC BY-SA 4.0; esta lista se publica con la misma",
    "licencia. Terreno: Copernicus DEM GLO-30 (aviso en [TOWNS.md](TOWNS.md)).",
    "",
]


OFFICIAL_NEAR = {
    True: "sí",
    False: "no encontramos uno, y eso no significa que estés a salvo",
}


def official_only(region):
    """A region whose computed lines are not published: the official network only."""
    title, _, prefix = REGIONS[region]
    places = read(f"{region}-places.csv")
    keys = [(r["comuna"], r["place"]) for r in places]
    twice = {k for k in keys if keys.count(k) > 1}
    counts = {key(r): r for r in read(f"{prefix}channel-all.csv")}
    n, official, seen, lost, surplus = totals(prefix)
    wide = next(r for r in read("channel-thresholds.csv")
                if r["region"] == region and r["threshold_km2"] == "10")
    return "\n".join(
        [
            *heading(title, region),
            "**Aquí no publicamos nuestras líneas: fallan demasiado.** Frente a la red oficial,",
            f"en {n} poblados, con 10 km² de cuenca encontraban {wide['official_found']} de {official} cauces; con 1 km²,",
            f"{seen} de {official}, pero con {surplus} tramos que no están en ese mapa. Para saber por dónde hay un cauce, mire la",
            "[red hidrográfica de la Biblioteca del Congreso Nacional](https://www.bcn.cl/siit/mapas_vectoriales)",
            "(referencial: puede faltar un cauce o estar corrido). Un cauce que no está en ningún",
            "mapa puede existir igual.",
            "No es un mapa de riesgo. En una emergencia manda [SENAPRED](https://senapred.cl/).",
            "",
            "| Poblado (comuna) | Cauce del mapa oficial a 500 m o menos | Nuestro cálculo frente a ese mapa | Habitantes |",
            "|---|---|---|---:|",
            *[
                f"| {named(r, twice)} | {OFFICIAL_NEAR[bool(r['nearest_line'])]} | {found(counts[key(r)])} | {int(r['people']):,} |"
                for r in sorted(places, key=lambda r: (-int(r["people"]), r["place"]))
            ],
            "",
            *SOURCES,
        ]
    )


ABOUT_LINKS = [
    "## Sobre los enlaces",
    "",
    "Llevan a la ficha del documento en el catálogo de la biblioteca de SERNAGEOMIN.",
    "Los planos de 2015 muestran zonas afectadas y zonas propuestas para evacuación de",
    "ese momento; pueden no estar vigentes. No enlazamos los archivos PDF: el",
    "29-12-2026 respondían «no encontrado», así que hay que pedirlos a la biblioteca.",
    "**No hallamos plano para Vallenar ni para Caldera**, ni para los otros poblados",
    "marcados así: nuestra búsqueda no dio con uno, lo que no significa que no exista.",
    "",
]


def page(region):
    if region == "antofagasta":
        return official_only(region)
    title, _, prefix = REGIONS[region]
    places = read(f"{region}-places.csv")
    keys = [(r["comuna"], r["place"]) for r in places]
    twice = {k for k in keys if keys.count(k) > 1}
    counts = {key(r): r for r in read(f"{prefix}channel-all.csv")}
    assert set(counts) == {key(r) for r in places}, "a place without its comparison"
    # Only Atacama's documents have been searched for.
    studies = read("studies.csv") if region == "atacama" else None
    if studies is not None:
        names = [r["place"] for r in places]
        unknown = {s["place"] for s in studies} - set(names)
        assert not unknown and len(names) == len(set(names)), f"places do not match: {unknown}"
        assert all(
            not any(s["place"] == r["place"] for s in studies)
            for r in places
            if int(r["people_within_500_m"]) == 0
        ), "a place listed without links has documents"
    near = [r for r in places if int(r["people_within_200_m"]) > 0]
    close = [r for r in places if r not in near and int(r["people_within_500_m"]) > 0]
    none = [r for r in places if int(r["people_within_500_m"]) == 0]
    return "\n".join(
        [
            *heading(title, region),
            *checked(prefix),
            "",
            "Una huella seca puede ser un cauce. **Esta lista no es un mapa de riesgo**: no usa",
            "lluvia, no dice cuándo ni cuánta agua puede bajar y no da niveles de peligro. Junta",
            "el mapa oficial y un cálculo con el relieve. «Quebrada» es aquí una línea del mapa oficial o una línea de",
            "drenaje calculada con 1 km² o más de cuenca; puede ser una quebrada seca o un río, y puede estar mal",
            "ubicada por más de una cuadra. Las distancias se miden al cauce más cercano, sea del",
            "mapa oficial o calculado; la tabla dice cuál es. En una emergencia manda",
            "[SENAPRED](https://senapred.cl/) y tu municipalidad.",
            "",
            f"*English: places of the {title} region where a watercourse, official or computed",
            "from the terrain, reaches the town. Not a hazard or risk map: no rain, no probability, no",
            "levels. In an emergency follow SENAPRED. Method and limits: [TOWNS.md](TOWNS.md).*",
            "",
            "## Por aquí pasaría un cauce, según el mapa oficial o el cálculo",
            "",
            "Cauce a 200 m o menos; puede haber obras o errores del mapa.",
            "Vale el cauce más cercano: el del mapa oficial o el calculado.",
            "En «Cauces oficiales»: cuántos del mapa oficial encuentra nuestro cálculo.",
            "Ordenado por personas a 500 m o menos.",
            "",
            *table(near, studies, counts, twice),
            "",
            "## También cerca, según el mapa oficial o el cálculo",
            "",
            "Cauce entre 200 y 500 m; puede haber obras o errores del mapa.",
            "",
            *table(close, studies, counts, twice),
            "",
            "## Sin resultado con este método",
            "",
            *([f"**{NOT_FOUND}** Ni el mapa oficial ni el cálculo muestran un cauce a 500 m o menos.",
               "No significa que sean seguros: hay quebradas chicas que no se ven en ninguno.",
               "",
               "| Poblado (comuna) | Cauces oficiales |",
               "|---|---|",
               *[f"| {named(r, twice)} | {found(counts[key(r)])} |" for r in none]]
              if none else ["Hoy ningún poblado de esta lista queda en este grupo."]),
            "",
            *(ABOUT_LINKS if studies is not None else
              ["## Documentos de SERNAGEOMIN", "",
               "Todavía no buscamos planos ni informes para esta región: que la tabla no los",
               "muestre no significa que no existan.", ""]),
            *SOURCES,
        ]
    )


stale = []
for region, (_, name, _) in REGIONS.items():
    text, path = page(region), ROOT / name
    if sys.argv[1:] != ["--check"]:
        path.write_text(text, encoding="utf-8")
    elif path.read_text(encoding="utf-8") != text:
        stale.append(name)
if stale:
    sys.exit(f"{', '.join(stale)} out of date: run scripts/quebradas.py")
