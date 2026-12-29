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
