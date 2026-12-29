# Why the Licantén peak falls short

Computed from rain: **1,241 m³/s**. Recorded before the gauge failed: **at least
5,300 m³/s**. This is an investigation; no number in any scene was changed by it.
Reproduce it with `python3 scripts/fetch.py`, `python3 scripts/prepare.py` and
`cauce-scene causes <CAUCE_DATA>/work/licanten-2023`.

"Needs" is the runoff coefficient that would reach 5,300 m³/s; the one used,
0.161, was fitted on a desert flood.

| Suspected cause | Test | Peak at 0.161, m³/s | Needs | Verdict |
|---|---|---|---|---|
| as published | | 1241 | 0.69 | |
| rain total | ERA5 basin mean 326 mm; gauge average 320 mm (CIGIDEN) | | | not the cause |
| rain intensity | highest basin hour: ERA5 7.4 mm, gauges 12 mm | | | may add; not quantified |
| snow line | freezing level 3000 m (CIGIDEN) | 1215 | 0.70 | not the cause |
| snow | no snow at all | 1330 | 0.64 | at most +7 % |
| snowmelt | no snow, plus 30 mm/day from 1500–3000 m (a generous assumption) | 1438 | 0.59 | at most +16 % |
| travel time | hillslope 0.1–1 m/s, channel 1–5 m/s | 1016–1332 | 0.64–0.84 | not the cause |
| catchment size | 5533 km²; CAMELS-CL gives 5686 km² | | | not the cause |

## The coefficient

The same method on the eight largest floods of 2000–2017 at the same gauge (all
precipitation counted as rain, which lowers the coefficient needed):

| Peak day | Gauge, daily mean | Computed at 0.161 | Needs |
|---|---|---|---|
| 2000-07-01 | 3331 | 862 | 0.26 |
| 2002-08-25 | 2672 | 930 | 0.40 |
| 2002-08-07 | 2435 | 969 | 0.38 |
| 2006-07-12 | 2053 | 994 | 0.31 |
| 2001-08-30 | 1999 | 781 | 0.39 |
| 2005-06-30 | 1895 | 584 | 0.44 |
| 2008-06-05 | 1869 | 715 | 0.34 |
| 2001-07-19 | 1565 | 905 | 0.09 |

"Needs" subtracts the flow six days before the peak. In 2001-07-19 that day was
already high, so its 0.09 says little.

**The desert coefficient is the main error:** seven of eight earlier winter
floods need 1.6 to 2.7 times more. The soil was also wet before June 2023:
226 mm from 1 May to 19 June, 58 mm of it in the last two weeks, and ERA5 soil
water near 0.4 m³/m³.

**It does not explain everything.** 2023 needs 0.59 to 0.70, more than any of
those floods (0.44 at most). At 0.44, even with no snow and the melt above, the
peak would be about 3900 m³/s. The rest is open: a wetter catchment than in any
of them, more rain in the mountains than ERA5 and the few gauges show, its
higher hourly intensity, or the difference between daily means (table) and the
highest reading (5,300).

The comparison is not like for like: the values for the earlier floods subtract
the base flow, and the 0.59 to 0.70 of 2023 does not, because we have no gauge
record for 2023. Subtracting it would lower those figures and narrow the gap.

## What could not be checked

- Rain gauge by rain gauge: we have no DGA or DMC station series for June 2023
  that we may use. The daily record of Curicó in NOAA GHCN-Daily comes from
  summaries of weather messages and gives 28 mm for the whole of June 2023,
  which cannot be right; we discarded it.
- The eight floods have no freezing level, and daily means hide the peak.
- Only one basin and one gauge. A winter coefficient taken from this table is a
  fit to this river. It was tested on another river and rejected
  ([HYPOTHESIS.md](HYPOTHESIS.md)): the median error was a factor of 1.48 with
  0.161, 1.25 with 0.36 and 1.09 with a method that uses no rain. It improved on
  0.161 and lost to the method with no rain.
