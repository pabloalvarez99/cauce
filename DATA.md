# Data

Raw inputs are not stored in the repository. `python3 scripts/fetch.py` downloads
them into `$CAUCE_DATA` (default `raw-data/`, not committed), `python3 scripts/prepare.py` reprojects them (GDAL
command line tools), and `cauce-scene` writes `data/events/`. All retrieved on
2026-12-28.

## Files in this repository

Every committed data file, all made on 2026-12-28 from the sources below. Each
may be redistributed with the attribution listed (for BCN's network this rests
on [our reading of its terms](#bcns-river-network)); the code licence (MIT) does
not cover them.

| File under `data/events/` | Made from | Licence | Attribution |
|---|---|---|---|
| `atacama-2015-chanaral/terrain.u16`, `bed.f32` | Copernicus DEM GLO-30, resampled | Copernicus DEM licence | DEM |
| `atacama-2015-chanaral/bed.json` | grid description written by this repository | MIT | none |
| `atacama-2015-chanaral/observed.u8` | Landsat 7 and 8 change detection; slopes from the DEM | Landsat: public domain; DEM licence | USGS (courtesy), DEM |
| `atacama-2015-chanaral/scene.json` | ERA5 rain via Open-Meteo, routed on the DEM; cited flood peak; radiosonde value | CC BY 4.0 (rain), DEM licence, cited figures | DEM, ERA5 / Open-Meteo, Wilcox et al. |
| `atacama-2015-chanaral/height.u16`, `licanten-2023/height.u16` | height above the river, from the DEM | Copernicus DEM licence | DEM |
| `licanten-2023/terrain.u16`, `bed.f32` | Copernicus DEM GLO-30, resampled | Copernicus DEM licence | DEM |
| `atacama-2015-copiapo/observed.u8` | Landsat 7 and 8 change detection; slopes from the DEM | Landsat: public domain; DEM licence | USGS (courtesy), DEM |
| `atacama-2015-copiapo/terrain.u16`, `bed.f32`, `height.u16` | Copernicus DEM GLO-30, resampled; height above the river | Copernicus DEM licence | DEM |
| `licanten-2023/observed.u8` | Sentinel-1 RTC new water; slopes from the DEM | CC BY 4.0; DEM licence | Sentinel, DEM |
| `licanten-2023/scene.json`, `scene-gauged.json` | ERA5 rain and forecast freezing level via Open-Meteo, routed on the DEM; cited discharge; one OpenStreetMap coordinate | CC BY 4.0, DEM licence, ODbL 1.0 (the hospital location), cited figure | DEM, ERA5 / Open-Meteo, CIGIDEN, OpenStreetMap |

| File under `data/towns/` | Made from | Licence | Attribution |
|---|---|---|---|
| `atacama-places.csv`, `atacama-rural.csv` | Census 2024 populations and outlines; catchment areas from the DEM; distances to BCN's river network ([TOWNS.md](TOWNS.md)) | CC BY-SA 4.0 | INE, DEM, BCN |
| `channel-check.csv`, `channel-missing.csv` | Town maps and BCN's river network ([CHANNEL_CHECK.md](CHANNEL_CHECK.md)) | CC BY-SA 4.0 | INE, DEM, BCN |
| `*channel-all.csv`, `channel-thresholds.csv` | Every place against BCN's network ([CHANNEL_CHECK.md](CHANNEL_CHECK.md)) | CC BY-SA 4.0 | INE, DEM, BCN |
| `antofagasta-*`, `coquimbo-*`, `maps-antofagasta/`, `maps-coquimbo/` | The same as the Atacama files, for those regions; Antofagasta without computed lines or distances | CC BY-SA 4.0 | INE, DEM, BCN |
| `../checks/position.csv`, `position-readings.csv` | 20 lines of BCN's network against Sentinel-2 ([POSITION_CHECK.md](POSITION_CHECK.md)); the images are not in the repository | [BCN's terms](#bcns-river-network); Copernicus Sentinel data terms | Biblioteca del Congreso Nacional de Chile; contains modified Copernicus Sentinel data 2026 |
| `maps*/<place>/official.u8` (every place; the base of the maps) | BCN's «Red hidrográfica» drawn on the grid of the map | [BCN's terms](#bcns-river-network) | Biblioteca del Congreso Nacional de Chile |
| `maps/<place>/terrain.u16`, `lines.u8`, `blocks.u8`, `meta.json` | DEM at 90 m; cells that drain 1 km² or more; cells that hold the point of a census block | CC BY-SA 4.0 | INE, DEM |

Attributions in full:

- **DEM:** "produced using Copernicus WorldDEM-30 © DLR e.V. 2010-2014 and
  © Airbus Defence and Space GmbH 2014-2018 provided under COPERNICUS by the
  European Union and ESA; all rights reserved". "The organisations in charge of
  the Copernicus programme by law or by delegation do not incur any liability for
  any use of the Copernicus WorldDEM-30."
  ([licence](https://documentation.dataspace.copernicus.eu/APIs/SentinelHub/Data/DEM/resources/license/License-COPDEM-30.pdf), article 6).
  Neither the providers nor the programme endorse this project.
- **ERA5 / Open-Meteo:** contains modified Copernicus Climate Change Service
  information; weather data by [Open-Meteo.com](https://open-meteo.com/), CC BY 4.0.
- **Sentinel:** contains modified Copernicus Sentinel data 2023.
- **OpenStreetMap:** © OpenStreetMap contributors, ODbL 1.0.
- **INE:** Instituto Nacional de Estadísticas, Censo de Población y Vivienda
  2024, cartografía censal, Región de Atacama; adapted. CC BY-SA 4.0.
- **Wilcox et al. / CIGIDEN:** a number cited from each; their works are not copied.

Test fixtures are synthetic except the 48-point elevation profile in
`crates/shallow/tests/hillside.rs`, taken from the DEM (attribution above and in
that file). No raw download is committed.

## Sources

| Data | Source | Licence | In the repository |
|---|---|---|---|
| Elevation, 30 m | Copernicus DEM GLO-30, [AWS open data](https://registry.opendata.aws/copernicus-dem/) | Copernicus DEM licence: free use and redistribution with attribution (below) | Derived scene grid |
| Elevation profile, 48 points | Copernicus DEM GLO-30, south of Chañaral | Copernicus DEM licence (below) | `crates/shallow/tests/hillside.rs` |
| River network | [BCN, mapas vectoriales](https://www.bcn.cl/siit/mapas_vectoriales), «Red hidrográfica», read on 2026-12-29 | [BCN's terms](#bcns-river-network); referential only | Comparison of the computed lines; redrawn as `official.u8` |
| Census blocks and rural areas, 2024 | [INE](https://censo2024.ine.gob.cl/), cartografía censal, GeoPackage of regions 2, 3 and 4 ([terms](https://www.ine.gob.cl/terminos-de-uso-y-licencia-de-datos-abiertos)) | CC BY-SA 4.0 | Totals by place |
| Position check, 10 m | Sentinel-2 L2A through [Earth Search](https://earth-search.aws.element84.com/v1) (Element 84), scenes listed in `data/checks/position.csv` | Free and open Copernicus Sentinel data; credit «contains modified Copernicus Sentinel data 2026» | Readings only |
| Soil, 250 m | [SoilGrids 2.0](https://soilgrids.org), ISRIC | CC BY 4.0 | No |
| Hourly precipitation | ERA5 (ECMWF, Copernicus C3S) via [Open-Meteo](https://open-meteo.com/en/license) | CC BY 4.0; the free API is for non-commercial use | Derived series |
| 0 °C level, 2023 | Open-Meteo historical forecast | CC BY 4.0 | No |
| Radiosondes | [IGRA 2](https://www.ncei.noaa.gov/products/weather-balloon/integrated-global-radiosonde-archive), NOAA NCEI: Antofagasta, Santo Domingo | Public domain (US government) | One cited value |
| Streamflow to 2018 | [CAMELS-CL](https://doi.org/10.1594/PANGAEA.894885), Alvarez-Garreton et al. 2018 | CC BY 4.0 | No |
| Optical imagery, 2015 | Landsat 7 and 8 Collection 2 (USGS) via Microsoft Planetary Computer | Public domain | Derived change mask |
| Radar imagery, 2023 | Sentinel-1 RTC via Microsoft Planetary Computer | CC BY 4.0; contains modified Copernicus Sentinel data 2023 | No |
| Soil parameters | Rawls, Brakensiek & Miller 1983, table 2 | Published values, cited | In code |
| 2015 flood peak, about 1000 m3/s | [Wilcox et al. 2016](https://doi.org/10.1002/2016GL069751) | Cited figure | In the scene |

## BCN's river network

The [page of the vector maps](https://www.bcn.cl/siit/mapas_vectoriales), read on
2026-12-30, says:

> Los mapas vectoriales son puestos a disposición en virtud del principio de transparencia de la función pública. Las
> personas o instituciones pueden usar libremente esta información, señalando como fuente a la Biblioteca del Congreso
> Nacional de Chile. El material sólo posee carácter referencial, y bajo ninguna circunstancia debería ser utilizado
> para realizar trabajos que requieran precisión geodésica.

The page names no licence and does not mention redistribution. This project reads
«usar libremente» as allowing a redrawn copy that credits BCN. That is this
project's reading; BCN has not confirmed it.

To do without the copy in this repository, `python3 scripts/fetch.py hydro`
downloads the original from BCN and `python3 scripts/channel_check.py` redraws
`official.u8` from it. The second needs the GDAL command line tools and the
output of `cauce-scene towns`; the order is in [TOWNS.md](TOWNS.md).

## Flood footprints

We found no open vector footprint for either event: Copernicus EMS lists no
flood activation for Chile, and the International Charter maps of June 2023
(activation 826) are finished map images, which we do not reuse. The footprint
is therefore our own, from satellite imagery, and is not ground truth.

**2015 (`observed.u8`).** Landsat scene of 20 February against those of 9 and
25 April, 3 May and 24 September. A cell is marked when its reflectance changed
more than 99 % of the ground at least 30 m above any channel, in at least half
of the clear later images. About 1 % false marks are expected by construction.
It shows where the surface changed, mostly mud, not depth or maximum extent.
Slopes over 15 degrees are not evaluated.

Much of the mask lies on the flat beach at the river mouth, where the images of
3 May and 24 September show mud and lagoons that were not there on 20 February.
Only those two Landsat 7 images see it (the April ones are cloudy there), and
both have scan gaps.

**Copiapó 2015 (`atacama-2015-copiapo/observed.u8`).** The same rule and dates
as above, on path 001 row 079, fixed in [SCORING.md](SCORING.md) before the
mask was made. No computation exists for this place. Of 150,000 cells, 5,173 are
marked, 69,108 are not and 75,719 are not evaluated: 71,271 of those are slopes
over 15 degrees and the rest gaps and clouds, including the stripes of Landsat 7.
Seen by eye, the marks follow the valley and Paipote, but in the city they are
scattered specks and some patches may be farm fields changing with the season.
It is weaker evidence than one would want, and it has not been checked against
any official map of the flood.

## What the 2015 inflow is, and is not

The river entering the Chañaral scene is **assumed**, not measured; the basin
had no gauge for it. It comes from ERA5 rain on the 9,543 km2 that drain there
(closed salt-flat basins removed), routed with assumed speeds of 0.3 m/s on
hillslopes and 3 m/s in channels. Two numbers were fitted to published facts:
a runoff coefficient of 0.16, so the peak is 1000 m3/s, and the speeds, so it
falls on 25 March. Neither peak nor timing can be used as validation. The
footprint can.

**What was used instead of an infiltration model:** one runoff coefficient,
0.16, uniform in space and time, fitted to the peak. **Uncertainty: unknown.**
No error margin can be computed: there is no measured discharge to compare with,
and we read the 1000 m3/s figure (and a second one of 997 m3/s) only in search
summaries, not in the full texts. The inflow scales one to one with whatever the
true peak was, and any error in ERA5 rain is absorbed by the coefficient.

The freezing level (4300 m) comes from the Antofagasta soundings of 24 and
27 March; there is none for the 25th and 26th, the days that mattered.

## A simple method that fails, stated

Green-Ampt with the Rawls class parameters and SoilGrids texture predicts **no
runoff at all** for March 2015, even with the soil 90 % saturated (`cauce-scene`
prints it). Hourly ERA5 rain never exceeds the infiltration capacity of those
texture classes, yet the flood happened. Likely reasons, none tested: 0.25 degree
rain smooths out intensities, and desert crusts and bare rock infiltrate far
less than their texture suggests. Infiltration from these two sources alone must
not be used to call a ravine safe.

## Licantén, June 2023: the untuned test

The hydrology is the one fixed on Atacama 2015 (commit `b7f27d8`): runoff
coefficient 0.161, flow speeds 0.3 and 3.0 m/s, the same snow-line and
closed-basin rules. Nothing was adjusted after seeing this flood.

| | computed | reported |
|---|---|---|
| catchment above Licantén | 5533 km² | not checked |
| liquid precipitation, 20–27 June, catchment mean | 287 mm | 288 mm (CIGIDEN, 21–26 June) |
| peak discharge | 1241 m³/s | at least 5300 m³/s (gauge failed) |
| time of peak | 24 June 02:30 local | water entered the town about 06:00 |

**The method fails on the peak: it gives less than a quarter of the recorded
discharge.** Had all the liquid rain run off, the peak would be 7710 m³/s, so
matching 5300 needs a coefficient of at least 0.69. A coefficient fitted in a
desert does not transfer to a winter catchment.

`scene.json` carries the untuned inflow. `scene-gauged.json` scales the same
river hydrograph to 5300 m³/s (the rain on the terrain is unchanged), so the hydraulics can be judged apart from the
rainfall–runoff error; its shape in time is still assumed.

Why the peak falls short, cause by cause: [LICANTEN.md](LICANTEN.md). It also
uses ERA5 rain and soil water of earlier dates (Open-Meteo, CC BY 4.0) and the
daily discharge of CAMELS-CL; none of that is committed.

The test in [HYPOTHESIS.md](HYPOTHESIS.md) uses the same three sources over the
Itata basin (Copernicus DEM, ERA5 via Open-Meteo, CAMELS-CL gauge 8135002 and
its catchment outline); only the figures in that file are committed.

**Missing: the gauge record.** We have no DGA hourly or daily series for June
2023 under a licence that lets us use it: CAMELS-CL ends in 2018 and the DGA
portal serves data through a form. The 5300 m³/s above is the figure CIGIDEN
cites, not a series.

Sources, retrieved 2026-12-28:

- CIGIDEN (2023), *Informe post desastre: inundaciones 21–26 junio 2023*, © CIGIDEN,
  <https://cigiden.cl/wp-content/uploads/2026/08/CIGIDEN_Informe2023_Inundaciones_v02-1.pdf>.
  Figures cited only. It also reports a water level of about 10.3 m above sea
  level in the town; the terrain model reads 13.7 m at the hospital.
- Sentinel-1 RTC, 2, 14 and 26 June 2023, Microsoft Planetary Computer. Contains
  modified Copernicus Sentinel data 2023. CC BY 4.0.
- Freezing level: Open-Meteo historical forecast API, CC BY 4.0.
- Hospital location: © OpenStreetMap contributors, ODbL 1.0.

The observed layer is new open water: VV below −15 dB on 26 June after a 3×3
mean, at least 3 dB darker than on 14 June; slopes over 15° are left out. The
same rule between the two dry dates marks 45 cells, against 5118 for the flood.
The radar passed two days after the peak, and its pass does not cover the
south-east of the window, so the layer misses much of what flooded.

## SERNAGEOMIN catalogue records

`data/towns/studies.csv` lists maps and reports about places of the table of
towns: record number, year, kind, official title and address in the catalogue of
the SERNAGEOMIN library (`catalogobiblioteca.sernageomin.cl`), read on
2026-12-29. Only these bibliographic facts and the links are stored; none of the
documents is downloaded or redistributed, and their licence was not checked. The
PDF addresses given by those records answered 404 on that date. The list comes
from searching the catalogue and may be incomplete.

## Emergency numbers

`data/emergency.csv`: each number with the name its source gives, the official
page that states it and the day it was read (2026-12-29). Nothing but the number
and the service name is copied. They are national: the same in Atacama and in
Maule. We found no regional emergency number of SENAPRED for either region on
its contact page, so none is listed; follow <https://senapred.cl/> and your
municipality.

The page on chile.gob.cl (source of 134 and 137, and also listing 131, 132 and
133) says of itself that it is more than three years old. PDI's own site refused
our request.

## Links to official documents

`data/official-maps.csv`: for one place a row, the title, year, body and direct
link of an official map or report about mudflow or flood hazard, what it covers
(Spanish and English) and the day the link was opened. Only links and titles:
no map or data is copied. `covers_*` says when it rests on the catalogue title
alone. We did not check that any document is still in force.

Every place in the three `data/towns/*-places.csv` lists has at least one row:
101 of 150 distinct comuna and place names have a document and 49 say `no
encontramos`. Each of those rows says what was looked at for that town and on
what day: the documents held for its comuna, where there are any, searched for
its name, and the SERNAGEOMIN library catalogue, also by name (only the titles
on the first results page were read). That is not exhaustive, least of all for
the smaller places. It never means that no document exists. The twelve places with most mudflow records were searched first. One
extra row covers the three regions at once. The catalogue of SERNAGEOMIN gives a
record of each document, not always the file. Many documents are drafts of
regulatory plans, and most describe one town inside a study of a whole comuna. The files that SERNAGEOMIN
records link to did not open (error 404): those rows say so and whom to ask.

Also not found, for those twelve: the official risk study of the Chañaral,
El Salado, Diego de Almagro or Copiapó zoning plans.

Links die. `scripts/check-links` opens each one, one at a time with a pause of
at least a second, tries a failing one three times, and reports those that are broken, ask for a password, or (catalogue records) changed
title. It also opens the files a catalogue record offers. On 2026-12-29 the
files offered by 32 SERNAGEOMIN records answered 404; their rows say so, the
script counts them apart and reports if one comes back. It stores nothing. It
depends on other people's servers, so it is not in the gate:
`.github/workflows/links.yml` runs it every Monday, and a failed run is the
warning. GitHub stops scheduled workflows after 60 days without activity in the
repository. A file replaced by another PDF at the same address
goes unnoticed.
