# Data

Raw inputs are not stored in the repository. `python3 scripts/fetch.py` downloads
them into `$CAUCE_DATA`, `python3 scripts/prepare.py` reprojects them (GDAL
command line tools), and `cauce-scene` writes `data/events/`. All retrieved on
2026-12-28.

| Data | Source | Licence | In the repository |
|---|---|---|---|
| Elevation, 30 m | Copernicus DEM GLO-30, [AWS open data](https://registry.opendata.aws/copernicus-dem/) | Copernicus DEM licence: free use and redistribution with attribution (below) | Derived scene grid |
| Elevation profile, 48 points | Copernicus DEM GLO-30, south of Chañaral | as above | `crates/shallow/tests/hillside.rs` |
| Soil, 250 m | [SoilGrids 2.0](https://soilgrids.org), ISRIC | CC BY 4.0 | No |
| Hourly precipitation | ERA5 (ECMWF, Copernicus C3S) via [Open-Meteo](https://open-meteo.com/en/license) | CC BY 4.0; the free API is for non-commercial use | Derived series |
| 0 °C level, 2023 | Open-Meteo historical forecast | CC BY 4.0 | No |
| Radiosondes | [IGRA 2](https://www.ncei.noaa.gov/products/weather-balloon/integrated-global-radiosonde-archive), NOAA NCEI: Antofagasta, Santo Domingo | Public domain (US government) | One cited value |
| Streamflow to 2018 | [CAMELS-CL](https://doi.org/10.1594/PANGAEA.894885), Alvarez-Garreton et al. 2018 | CC BY 4.0 | No |
| Optical imagery, 2015 | Landsat 7 and 8 Collection 2 (USGS) via Microsoft Planetary Computer | Public domain | Derived change mask |
| Radar imagery, 2023 | Sentinel-1 RTC via Microsoft Planetary Computer | CC BY 4.0; contains modified Copernicus Sentinel data 2023 | No |
| Soil parameters | Rawls, Brakensiek & Miller 1983, table 2 | Published values, cited | In code |
| 2015 flood peak, about 1000 m3/s | [Wilcox et al. 2016](https://doi.org/10.1002/2016GL069751) | Cited figure | In the scene |

Elevation attribution: © DLR e.V. 2010-2014 and © Airbus Defence and Space GmbH
2014-2018 provided under COPERNICUS by the European Union and ESA; all rights
reserved.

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
