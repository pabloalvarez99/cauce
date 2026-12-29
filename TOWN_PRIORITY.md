# Which towns next

Written and committed before the places were put in this order. It was not
written blind: the same work had already built the history table and the table
of official documents, so which places have records and documents was partly
known. Nothing had been sorted or counted by these rules.

The order says where to work next. It is not a hazard level, and a place low in
it, or not in it, is not safer.

## Candidates

Every comuna and place name in the three `data/towns/*-places.csv` lists, except
Chañaral and Copiapó, which already have an event worked in `data/events`. Two
localities with the same name in one comuna count as one place, with their
people added up.

## Order

Each rule only decides among places the rules before it left tied. There are no
weights.

1. **Recorded history** (`data/towns/history.csv`): first the places a published
   record names (the place, its sector or its quebrada); then those with records
   about their comuna only; then those with no record.
2. **Official plan published**: first the places with **none** in
   `data/official-maps.csv`, because their people have less to read today. A
   plan is a row whose title says "Plan Regulador" or "Plan Comunal", drafts and
   their studies included; we did not check that any is in force.
3. **People exposed**: more people first, counted as `people_within_200_m` of
   the places list (census blocks within 200 m of a watercourse). That is
   distance, not hazard. In Antofagasta it uses the official network only, so
   its counts are not comparable with the other two regions.
4. Ties: by comuna and place name.

The number of records of a place does not count: it says more about what was
published and searched than about the place.

## Order of work

Decided on 2026-12-29, **after seeing the list below**. The rule above still
says which ten; it does not say in what order they are worked. That is by
`people_within_200_m`, more first: Ovalle, Antofagasta, Tierra Amarilla, Diego
de Almagro, Los Loros, El Salado, El Tránsito, Paipote, Taltal, Nantoco. Nantoco
stays in the list. Antofagasta's count uses the official network only.

Changed later on 2026-12-29: two published records were found for Ovalle, so the
rule now places it among the ten and leaves Chañaral Alto out. Chañaral Alto
already has its document, which stays.

## The next ten (a proposal, not yet decided)

Written on 2026-12-29 for places with no document of their own yet. Printed by
`scripts/town-priority --next`. First the places a record names, then places with
records about their comuna only; within each, more people first. A record is a
date in `data/towns/history.csv`, which is far from complete. "Within 200 m" is
the distance to a watercourse or river, not a hazard level.

| # | Place (comuna) | Dates naming the place | Dates about the comuna only | People within 200 m |
|---|---|---|---|---|
| 1 | OVALLE (OVALLE) | 2 | 0 | 18407 |
| 2 | QUEBRADA EL JILGUERO (VALLENAR) | 1 | 1 | 229 |
| 3 | SERÓN (RÍO HURTADO) | 1 | 0 | 182 |
| 4 | HUATULAME (MONTE PATRIA) | 1 | 0 | 41 |
| 5 | LA SERENA (LA SERENA) | 0 | 1 | 51017 |
| 6 | VALLENAR (VALLENAR) | 0 | 2 | 11176 |
| 7 | VICUÑA (VICUÑA) | 0 | 2 | 5078 |
| 8 | COMBARBALÁ (COMBARBALÁ) | 0 | 1 | 2898 |
| 9 | TOCOPILLA (TOCOPILLA) | 0 | 1 | 2791 |
| 10 | EL PALQUI (MONTE PATRIA) | 0 | 1 | 1801 |

A first version ranked Maitencillo (Freirina) fourth, on a 2018 MOP table that names a
Quebrada Maitencillo. That ravine is at Vallenar, not at the village, so the record was
removed and El Palqui entered. Maitencillo already has its page.

Coquimbo (45,302 people within 200 m) and Caldera (7,210) are left out only
because the table has no record for them. That is a gap in our search, not a sign
that nothing happened there.

## The first ten

Printed by `scripts/town-priority`. "Official plan: not found" is about regulatory
and communal plans only: places 1 to 8 have SERNAGEOMIN maps or reports listed in
`data/official-maps.csv`, most of them with files that did not open. The record
links of SERNAGEOMIN are catalogue records. People: INE, Censo 2024.

| # | Place (comuna) | Record | Newest such record | Official plan | People within 200 m |
|---|---|---|---|---|---|
| 1 | TIERRA AMARILLA (TIERRA AMARILLA) | names the place | [2015-03-24/2015-03-26](https://dgop.mop.gob.cl/uploads/sites/5/2024/08/VulnerabilidadObrasMOPyMedidasdeAdaptacionalCCMOP.pdf) | not found | 7510 |
| 2 | DIEGO DE ALMAGRO (DIEGO DE ALMAGRO) | names the place | [2017-05-11/2017-05-13](https://catalogobiblioteca.sernageomin.cl/cgi-bin/koha/opac-detail.pl?biblionumber=313654) | not found | 5595 |
| 3 | LOS LOROS (TIERRA AMARILLA) | names the place | [2017-05-11/2017-05-13](https://catalogobiblioteca.sernageomin.cl/cgi-bin/koha/opac-detail.pl?biblionumber=313652) | not found | 922 |
| 4 | EL SALADO (CHAÑARAL) | names the place | [2017-05-11/2017-05-13](https://catalogobiblioteca.sernageomin.cl/cgi-bin/koha/opac-detail.pl?biblionumber=313654) | not found | 531 |
| 5 | EL TRÁNSITO (ALTO DEL CARMEN) | names the place | [2020-01-27](https://catalogobiblioteca.sernageomin.cl/cgi-bin/koha/opac-detail.pl?biblionumber=318263) | not found | 390 |
| 6 | PAIPOTE (COPIAPÓ) | names the place | [2017-01-23](https://catalogobiblioteca.sernageomin.cl/cgi-bin/koha/opac-detail.pl?biblionumber=313650) | not found | 209 |
| 7 | TALTAL (TALTAL) | names the place | [2015-03-24/2015-03-26](https://dgop.mop.gob.cl/uploads/sites/5/2024/08/VulnerabilidadObrasMOPyMedidasdeAdaptacionalCCMOP.pdf) | not found | 106 |
| 8 | NANTOCO (TIERRA AMARILLA) | names the place | [2015-03-24/2015-03-26](https://dgop.mop.gob.cl/uploads/sites/5/2024/08/VulnerabilidadObrasMOPyMedidasdeAdaptacionalCCMOP.pdf) | not found | 0 |
| 9 | OVALLE (OVALLE) | names the place | [2026-07](https://www.minvu.gob.cl/noticia/ministro-ivan-poduje-mantiene-despliegue-en-la-region-de-coquimbo-para-enfrentar-emergencia-por-sistema-frontal/) | [found](https://eae.mma.gob.cl/storage/documents/02_IA_PRI_Limari.pdf.pdf) | 18407 |
| 10 | ANTOFAGASTA (ANTOFAGASTA) | names the place | [1991-06-18](https://catalogobiblioteca.sernageomin.cl/cgi-bin/koha/opac-detail.pl?biblionumber=261133) | [found](https://municipalidaddeantofagasta.cl/phocadownload/planregulador/MemoriaExplicativaParte1.pdf) | 15514 |
