# Are the computed lines where the official map draws a watercourse?

## Rule, fixed before the official layer was downloaded

- **Official network:** «Red hidrográfica» of the Biblioteca del Congreso
  Nacional de Chile ([mapas vectoriales](https://www.bcn.cl/siit/mapas_vectoriales),
  read on 2026-12-29): free to use citing the Library. It is a compilation of
  official sources, at a referential scale, not the DGA or IGM layer itself.
- **Places:** the ten places of `data/towns/atacama-places.csv` with most
  residents (column `people`). Chosen by size, not by result.
- **Area of a place:** the cells of its 90 m map whose centre is within 500 m of
  a block point.
- **Channel:** a group of touching cells (sides or corners) of one network
  inside the area. Groups under 3 cells (270 m) are not counted.
- A computed channel (10 km² or more) **matches** if at least half of its cells
  are within 200 m of an official line; if not, it is **extra**.
- An official channel is **missing** if less than half of its cells are within
  200 m of a computed line. Every official line counts, however small its
  catchment: a person does not know that the method stops at 10 km².
- Also reported, without changing the rule above: the same three counts with
  100 m and 400 m.

Matching says that two maps agree. Neither one was checked on the ground.

**Added on 2026-12-29, before computing any line of Antofagasta or Coquimbo:**
the same rule, unchanged, for the ten places with most residents of each of
those regions.

## Result

`scripts/fetch.py hydro`, then `scripts/channel_check.py`; counts in
[data/towns/channel-check.csv](data/towns/channel-check.csv). Computed and official
channels are counted apart: they are not cut into the same pieces.

| Tolerance | Computed: match | Computed: extra | Official: covered | Official: missing |
|---:|---:|---:|---:|---:|
| 200 m (the rule) | 17 | 6 | 13 | 3 |
| 100 m | 14 | 9 | 12 | 4 |
| 400 m | 20 | 3 | 15 | 1 |

At 200 m, by place:

| Place (comuna) | Match | Extra | Covered | Missing |
|---|---:|---:|---:|---:|
| COPIAPÓ (COPIAPÓ) | 2 | 1 | 2 | 0 |
| VALLENAR (VALLENAR) | 1 | 0 | 1 | 0 |
| CALDERA (CALDERA) | 1 | 1 | 1 | 0 |
| CHAÑARAL (CHAÑARAL) | 2 | 0 | 2 | 1 |
| TIERRA AMARILLA (TIERRA AMARILLA) | 2 | 4 | 0 | 2 |
| DIEGO DE ALMAGRO (DIEGO DE ALMAGRO) | 2 | 0 | 1 | 0 |
| HUASCO (HUASCO) | 1 | 0 | 1 | 0 |
| EL SALVADOR (DIEGO DE ALMAGRO) | 0 | 0 | 0 | 0 |
| FREIRINA (FREIRINA) | 2 | 0 | 1 | 0 |
| VICUÑA MACKENNA (FREIRINA) | 4 | 0 | 4 | 0 |

- Where the two differ most is Tierra Amarilla: 4 extra and 2 missing.
- El Salvador has no line of either network in its area, so it tests nothing.
- No case was checked on the ground.
- Ten places, the largest, say little about small villages in narrow ravines.
- We did not use the DGA's layer (the copies found carried conflicting licences) and
  did not examine the terms of the IGM's.

## Antofagasta and Coquimbo, same rule

| Region, tolerance 200 m | Computed: match | Computed: extra | Official: covered | Official: missing |
|---|---:|---:|---:|---:|
| Atacama | 17 | 6 | 13 | 3 |
| Antofagasta | 5 | 14 | 9 | 10 |
| Coquimbo | 14 | 8 | 18 | 8 |

Antofagasta is far worse than the other two: there, do not rely on these lines.

## Why watercourses are missing

For each missing one, `channel-missing.csv` (one per region) gives the largest
catchment our terrain has within 200 m of it and how far the computed line is.

| Region | Missing | Under 10 km² in our terrain | With 10 km² or more |
|---|---:|---:|---:|
| Atacama | 3 | 1 | 2 |
| Antofagasta | 10 | 8 | 2 |
| Coquimbo | 8 | 6 | 2 |

1. **Small catchment.** The method draws from 10 km² up, so it leaves these out by
   construction. In Chañaral the missing one has 0.1 km² in our terrain. Whether it
   is in truth a small ravine, or the 90 m terrain sends its water elsewhere, was
   not checked.
2. **Enough catchment, another course.** In Tierra Amarilla both are of this kind:
   on the flat floor of the Copiapó valley the computed line runs along one side,
   typically 250 to 400 m from the official one. A 90 m surface model, which holds
   buildings and trees, cannot be expected to place a channel on flat ground.

Both can happen in any place, also in those not compared. We did not lower the
10 km² threshold to make the count better: the rule was fixed first.

## Changing the method: rule fixed on 2026-12-29, before computing any candidate

Aim: fewer official watercourses that the map does not show. Extra lines are
preferred to a hidden watercourse, and are counted.

- **Candidates:** a drainage threshold of 10 (today), 5, 2, 1, 0.5 or 0.2 km²,
  alone or with a **valley floor**: the cells within 500 m of a line of 10 km² or
  more that stand no more than 0, 2 or 5 m above the nearest cell of that line.
  Twenty-four candidates, nothing else.
- **Measure:** the rule above, unchanged (200 m, at least half of an official
  channel). «Shown» means the lines and the valley floor.
- **Chance:** the share of the area of the places that lies within 200 m of what
  is shown. An official channel can be «covered» that easily by luck.
- **Choice:** among the candidates whose share is 50 % or less on the tuning
  places (pooled), the one with fewest missing channels; then the smallest share;
  then the largest threshold; then the lowest floor. The 50 % is our judgement of
  when a map stops saying where the water goes.
- **Tuning, five places** (already compared, those with most missing channels,
  ties by region and name): Tocopilla, Coquimbo, La Serena, Tierra Amarilla,
  Antofagasta.
- **Check, five places** never compared before: of those with an official channel,
  the first five by the SHA-256 of `region/comuna/locality/place`: Quebrada de
  Talca, Panguecillo, Caleta Hornos, Huasco Bajo, Rivadavia.
- The choice is not revised after seeing the check. All other places are compared
  afterwards and reported, whatever they show.

### What that rule gave

It chose 0.5 km² with a 0 m floor. Tuning places: missing 15 → 6 of 24, extra
14 → 66, share 11 % → 48 %. Check places: missing 1 → 0 of 6, extra 2 → 4, share
31 % → **61 %**, above the 50 % cap: much of that gain may be luck. It was not
adopted: the decision below replaced it.

## The official network is the base (decided on 2026-12-29)

The maps draw BCN's network first. Our computed line is only a complement, drawn
differently and labelled «calculado, puede fallar». Antofagasta is published
without our lines. Licence, read on 2026-12-29 on the
[download page](https://www.bcn.cl/siit/mapas_vectoriales): «Las personas o
instituciones pueden usar libremente esta información, señalando como fuente a la
Biblioteca del Congreso Nacional de Chile»; the material is referential only.
What these terms leave open: [DATA.md](DATA.md#bcns-river-network).

## Thresholds of 1 and 0.3 km²: rule fixed before computing them in all places

- Thresholds 10 (today), 1 and 0.3 km², no valley floor. No choice is made here.
- The measure and the 200 m of the first rule, unchanged, in **every** place of
  the three regions. Reported: official channels found and missing, computed
  channels that match and that are extra, and the share of the area within 200 m
  of a computed line.
- Already seen when writing this: 1 km² on the five tuning and five check places
  above. 0.3 km² had not been computed anywhere.

### Result, every place

[data/towns/channel-thresholds.csv](data/towns/channel-thresholds.csv), from
`scripts/channel_check.py`. 24 places in Atacama, 14 in Antofagasta, 113 in Coquimbo.

| Region | Threshold km² | Official found | Official missing | Computed: match | Computed: extra | Area within 200 m |
|---|---:|---:|---:|---:|---:|---:|
| Atacama | 10 | 22 | 7 | 28 | 7 | 24 % |
| Atacama | 1 | 25 | 4 | 26 | 24 | 41 % |
| Atacama | 0.3 | 25 | 4 | 25 | 40 | 58 % |
| Antofagasta | 10 | 11 | 12 | 7 | 17 | 14 % |
| Antofagasta | 1 | 19 | 4 | 10 | 48 | 37 % |
| Antofagasta | 0.3 | 22 | 1 | 9 | 83 | 61 % |
| Coquimbo | 10 | 89 | 24 | 89 | 24 | 19 % |
| Coquimbo | 1 | 101 | 12 | 90 | 125 | 38 % |
| Coquimbo | 0.3 | 105 | 8 | 86 | 208 | 55 % |

All together, from 10 to 1 to 0.3 km²: missing 43 → 20 → 13; extra 48 → 197 → 331.
At 0.3 km² more than half of the area of the places is within 200 m of a line, so
much of what it «finds» could be luck.

**Decided on 2026-12-29, after these figures: the computed layer is drawn from
1 km²**, dotted and thinner than the official one. The rule above made no choice.
Missing goes from 43 to 20 and extra from 48 to 197. Antofagasta stays without
computed lines: it was decided on its 11 of 23 at 10 km²; at 1 km² it finds 19 of
23 with 48 stretches that are not on the official map.

The distance from a town to a watercourse is now the distance to the closer of
both layers, and the town tables say which (`nearest_line`, `nearest_m`).

`channel-check.csv`, `channel-missing.csv` and `channel-all.csv` are now measured
with 1 km². The figures higher up on this page were measured with 10 km², before
this decision.

The first rule's figures: `scripts/channel_tune.py`.
