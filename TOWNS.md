# Atacama places next to a large drainage line

Some people live next to a quebrada that has been dry for years. This table says
where the ground drains: for every populated place of the Census 2024 in the
Atacama region, how many people have a drainage line of a large catchment close
by.

**It is not a hazard map.** It uses the shape of the ground only: no rain, no
flood depth, no probability. A place with 0 is not thereby safe. In an
emergency, follow [SENAPRED](https://senapred.cl/) and your municipality.

**The official network is the base of every map**; the computed line is only a
complement, and can fail. Antofagasta is published without computed lines
([QUEBRADAS-ANTOFAGASTA.md](QUEBRADAS-ANTOFAGASTA.md)). Coquimbo follows the same
rules as Atacama ([QUEBRADAS-COQUIMBO.md](QUEBRADAS-COQUIMBO.md)); the figures below
are Atacama's. How the lines compare with the official network in every place:
[CHANNEL_CHECK.md](CHANNEL_CHECK.md). Nothing was checked on the ground.

## Tables

- [`data/towns/atacama-places.csv`](data/towns/atacama-places.csv): the 24
  cities, towns and villages, placed by their census blocks.
- [`data/towns/atacama-rural.csv`](data/towns/atacama-rural.csv): the 368
  populated rural census areas. These are too large to say where people live in
  them; the table only says how large a catchment crosses each.
- `data/towns/maps/<comuna>-<place>/`: a 90 m map of each of the 24 places:
  `terrain.u16` (little-endian, rows from north to south; metres are
  `offset_m + value * scale_m`), `official.u8` (1 where BCN's river network
  crosses the cell; the base layer), `lines.u8` (1 where the cell drains 1 km² or
  more; the computed layer, second to the official one), `blocks.u8` (1 where the point of a census block falls; not the outline
  of the block) and `meta.json`. A side is at most 200 cells; `cropped` says
  that the place was wider. The margin around the blocks is 1.5 km.

In the table of places, a watercourse is near if either layer has one:
`people_within_200_m` and `people_within_500_m` use the closer of the two,
`nearest_line` says which one it is (`official`, `computed`, `both` at the same
distance or when the two are under 100 m, empty if neither is within 500 m) and `nearest_m` how far, from the
point of a block to the centre of a 90 m cell. Where it is empty: we found none,
and that does not mean the place is safe. The official network is a reference
only: a watercourse may be missing from it or be drawn off its true place.

The last column of each file, `read_this`, says in Spanish and English that it
is not a hazard level, for whoever opens the file on its own.

[QUEBRADAS.md](QUEBRADAS.md) is the same list of places in Spanish, with links
to the SERNAGEOMIN maps and reports listed in
[`data/towns/studies.csv`](data/towns/studies.csv). Those rows were gathered by
searching the SERNAGEOMIN library catalogue on 2026-12-29; the list may be
incomplete.

`cauce-scene towns` prints the totals below.

| People in city, town and village blocks (270,103) within 500 m of a line draining at least | |
|---|---|
| 1 km² | 224,901 |
| 10 km² | 133,638 |
| 100 km² | 67,638 |
| 1,000 km² | 65,375 |

The answer depends strongly on what counts as a drainage line. The table of
places uses 1 km² plus the official network; the rural table uses computed lines
of 10 km² only. Of the 24,794 people in rural areas, 21,696 live in an area that such a
line crosses somewhere.

## How

1. Copernicus DEM GLO-30 averaged to 90 m over the region and the Andes above
   it. Closed depressions at least 30 m deep and 500 cells wide (salt flats)
   keep their water; 65 were found.
2. D8 flow directions after filling the other depressions.
3. `scripts/channel_check.py --raster` draws the official network on the same
   grids; run it before `cauce-scene towns`, and without arguments after it.
4. Each census block is one point inside it. The catchment listed for a place is
   the largest found within 500 m of any of its blocks.

## Limits

- Distance is horizontal. A block on a terrace well above the channel counts the
  same as one on the valley floor.
- The elevation model includes buildings and vegetation and has 90 m cells, so
  inside towns a line can be off by more than a block, and small quebradas,
  culverts and canals are missing.
- Catchment areas are computed, not taken from an official register, and which
  salt flats spill is uncertain. The Chañaral 2015 scene of this repository has
  9,543 km² draining into it, on a smaller grid; this table has 11,119 km² for
  the city, downstream of that point.
- `census_area_km2` is the size of the census outline as drawn on the 90 m
  grid, not a figure published by INE. A cell counts if the outline touches it,
  so a line just outside can be counted as crossing: 21,696 is an upper bound.
- A large catchment does not mean frequent floods, and a small one does not mean
  harmless ones.
- The blocks and rural areas with people add up to 294,897 residents.

## Sources and licence

The two tables and the maps are adapted from the INE, *Censo de Población y Vivienda 2024*,
cartografía censal, Región de Atacama
([INE terms](https://www.ine.gob.cl/terminos-de-uso-y-licencia-de-datos-abiertos)),
and are shared under
[CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/), not under the
MIT licence of the code. Changes: populations were summed by place and catchment
areas computed from the Copernicus DEM were added. INE did not make this
analysis and does not endorse it. Elevation attribution: see `DATA.md`.

Official evacuation plans: [EVACUATION.md](EVACUATION.md).
