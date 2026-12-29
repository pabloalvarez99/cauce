#!/usr/bin/env python3
"""Write QUEBRADAS.md from the town table and the table of official documents.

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


def missed(row):
    """(official watercourses not shown, official watercourses) of a place compared."""
    missing = int(row["official_missing"])
    return missing, int(row["official_covered"]) + missing


def checked(prefix):
    """How the lines of ten places compare with an official map, and what they leave out."""
    rows = comparison(prefix)
    match, extra, covered, missing = (
        sum(int(r[k]) for r in rows)
        for k in ("computed_match", "computed_extra", "official_covered", "official_missing")
    )
    small = sum(float(r["largest_catchment_km2"]) < 10 for r in read(f"{prefix}channel-missing.csv"))
    bad = 2 * match < match + extra and 2 * missing > covered + missing
    return [
        "### Cauces que esta lista no muestra",
        "",
        *(["**Aquí la mayoría de las líneas calculadas no está en el mapa oficial, y más de la",
           "mitad de sus cauces no aparece: no confíe en estas líneas.**", ""] if bad else []),
        *[
            f"- **En {r['place']} {'falta' if m == 1 else 'faltan'} {m} de {n} cauces del mapa oficial.**"
            for r in rows
            for m, n in [missed(r)]
            if m
        ],
        "",
        f"Por qué: el cálculo solo dibuja cauces con 10 km² o más de cuenca, así que **las",
        f"quebradillas no aparecen** ({small} de los {missing} que faltan); en los otros "
        f"{missing - small} hay cuenca suficiente,",
        "pero la línea calculada va por otro lado, como pasa en un fondo de valle plano. Puede",
        "ocurrir lo mismo en cualquier poblado.",
        "",
        f"**Comparado con un mapa oficial en {len(rows)} poblados (los de más habitantes), no en",
        f"terreno:** de {match + extra} tramos calculados, {match} coinciden con un cauce de la red",
        f"hidrográfica de la Biblioteca del Congreso Nacional y {extra} no están en ella (sobran);",
        f"de {covered + missing} cauces de esa red, {missing} no aparecen en el cálculo (faltan).",
        "«Coincidir» es estar a 200 m o menos. En los demás poblados: **no comprobado**.",
        "No es la capa de la DGA ni del IGM. Detalle: [CHANNEL_CHECK.md](CHANNEL_CHECK.md).",
    ]


def links(documents):
    if not documents:
        return "No hallamos plano ni informe"
    return "<br>".join(
        f"[{'Plano' if d['kind'] == 'map' else 'Informe'} {d['year']} ({d['catalog_record']})]"
        f"({RECORD}{d['catalog_record']})"
        for d in documents
    )


def table(rows, studies, compared, twice):
    out = [
        "| Poblado (comuna) | Personas a ≤200 m | Personas a ≤500 m | Habitantes | SERNAGEOMIN |",
        "|---|---:|---:|---:|---|",
    ]
    for r in rows:
        name = r["place"]
        if (r["comuna"], name) in twice:
            name += f", localidad {r['locality']}"
        documents = (
            "Aún no buscamos"
            if studies is None
            else links([s for s in studies if s["place"] == r["place"]])
        )
        m, n = missed(compared[r["comuna"], r["place"]]) if (r["comuna"], r["place"]) in compared else (0, 0)
        if m:
            documents = f"⚠ {'falta' if m == 1 else 'faltan'} {m} de {n} cauces oficiales<br>{documents}"
        out.append(
            f"| {name} ({r['comuna']}) | {int(r['people_within_200_m']):,} "
            f"| {int(r['people_within_500_m']):,} | {int(r['people']):,} "
            f"| {documents} |"
        )
    return out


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
    title, _, prefix = REGIONS[region]
    places = read(f"{region}-places.csv")
    keys = [(r["comuna"], r["place"]) for r in places]
    twice = {k for k in keys if keys.count(k) > 1}
    compared = {(r["comuna"], r["place"]): r for r in comparison(prefix)}
    assert set(compared) <= set(keys) - twice, "a compared place is not in the table"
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
            f"# Cauces calculados junto a poblados de {title}",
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
            *checked(prefix),
            "",
            "Una huella seca puede ser un cauce. **Esta lista no es un mapa de riesgo**: no usa",
            "lluvia, no dice cuándo ni cuánta agua puede bajar y no da niveles de peligro. Solo",
            "usa la forma del terreno. «Quebrada» es aquí una línea de drenaje calculada, con",
            "10 km² o más de cuenca; puede ser una quebrada seca o un río, y puede estar mal",
            "ubicada por más de una cuadra. En una emergencia manda",
            "[SENAPRED](https://senapred.cl/) y tu municipalidad.",
            "",
            f"*English: places of the {title} region where a drainage line computed from the",
            "terrain reaches the town. Not a hazard or risk map: no rain, no probability, no",
            "levels. In an emergency follow SENAPRED. Method and limits: [TOWNS.md](TOWNS.md).*",
            "",
            "## Por aquí pasaría un cauce, según la forma del terreno",
            "",
            "Calculado a 200 m o menos; puede haber obras o errores del mapa.",
            "Ordenado por personas a 500 m o menos.",
            "",
            *table(near, studies, compared, twice),
            "",
            "## Un poco más lejos, según la forma del terreno",
            "",
            "Calculado entre 200 y 500 m; puede haber obras o errores del mapa.",
            "",
            *table(close, studies, compared, twice),
            "",
            "## Sin resultado con este método",
            "",
            "No apareció una línea de 10 km² o más a 500 m. **No significa que sean seguros**:",
            "las quebradas chicas no se ven con este método.",
            "",
            *[f"- {r['place']} ({r['comuna']})" for r in none],
            "",
            *(ABOUT_LINKS if studies is not None else
              ["## Documentos de SERNAGEOMIN", "",
               "Todavía no buscamos planos ni informes para esta región: que la tabla no los",
               "muestre no significa que no existan.", ""]),
            "## Fuentes",
            "",
            "Población: adaptado de INE, Censo de Población y Vivienda 2024, CC BY-SA 4.0; esta",
            "lista se publica con la misma licencia. Terreno: Copernicus DEM GLO-30 (aviso en",
            "[TOWNS.md](TOWNS.md)). Las cifras cuentan residentes por manzana censal.",
            "",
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
