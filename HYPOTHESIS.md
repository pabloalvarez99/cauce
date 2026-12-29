# Hypothesis: a winter runoff coefficient

Written and committed before any discharge of the test basin was opened and
before its terrain or rain were downloaded. The result goes at the end; nothing
above it changes afterwards.

## Hypothesis

The Licantén peak falls short mainly because the runoff coefficient, 0.161, was
fitted on a desert flood ([LICANTEN.md](LICANTEN.md)). For winter storms in
central Chile the coefficient is **0.36**: the median of what the eight largest
floods of 2000–2017 at Licantén need. All eight count, including the one that
says little.

Nothing else changes: same routing, speeds and terrain resolution.

## Test basin

Chosen from the CAMELS-CL attribute table by a rule, without reading flows or
runoff ratios: between 35.7° S and 37.5° S, 2,000 to 8,000 km², no large dam,
record covering 2000 to mid 2017, and the largest of those. That is **Itata at
Balsa Nueva Aldea** (gauge 8135002, 4,510 km²). It is not part of the Mataquito.

## Test

The eight largest daily mean discharges of 2000–2017 at that gauge, at least 15
days apart, as for Licantén. For each, ERA5 rain from six days before to one day
after, all precipitation counted as rain. The prediction is the highest computed
daily mean in that window plus the gauge's flow six days before the peak day.
Days without data are skipped and listed.

Three predictions per flood:

1. coefficient 0.161 (what is used today);
2. coefficient 0.36 (the hypothesis);
3. **a simple method with no rain at all:** the median over the eight Licantén
   floods of discharge per km² (CAMELS-CL area 5,686), times 4,510 km².

The error of a flood is |ln(predicted / measured)|.

## Verdict rule

0.36 is accepted only if its median error over the floods is lower than that of
0.161 **and** lower than that of the simple method. Otherwise it is rejected and
published as rejected.

Accepting it would not change the Licantén result already published, would not
tune anything on 2023, and would not allow any danger level computed from rain.

## Result (2026-12-29): rejected

Run once. `python3 scripts/fetch.py`, `python3 scripts/prepare.py`, then
`cauce-scene hypothesis <CAUCE_DATA>/work/itata`. The computed area above the
gauge is 4,553 km² (CAMELS-CL: 4,510). No flood was skipped. Flows in m³/s,
daily means.

| Peak day | Measured | 0.161 | 0.36 | No rain | Needs |
|---|---|---|---|---|---|
| 2006-07-12 | 2929 | 1179 | 2470 | 1607 | 0.43 |
| 2005-07-02 | 1670 | 1023 | 2013 | 1607 | 0.29 |
| 2000-07-01 | 1643 | 1454 | 2275 | 1607 | 0.21 |
| 2002-08-25 | 1593 | 1343 | 2611 | 1607 | 0.20 |
| 2001-05-29 | 1588 | 1222 | 2070 | 1607 | 0.25 |
| 2001-07-17 | 1416 | 875 | 1548 | 1607 | 0.32 |
| 2008-05-21 | 1251 | 928 | 2055 | 1607 | 0.22 |
| 2006-06-08 | 1172 | 568 | 1146 | 1607 | 0.37 |

| | Median error | As a factor |
|---|---|---|
| 0.161 | 0.390 | 1.48 |
| 0.36 | 0.226 | 1.25 |
| no rain | **0.082** | **1.09** |

0.36 is closer than 0.161, but **the method with no rain beats both, so the
hypothesis is rejected**. Nothing in the engine or in any scene changes.

Read with care: the simple method gives the same figure for every flood, and
wins because most of these eight are alike. On the largest, 2006, it gives 55 %
of what was measured, and 0.36 gives 84 %. That was not the rule written
beforehand, so it decides nothing. Itata also needs less than Mataquito (median
about 0.27): one coefficient for central Chile is not supported.

The correction is dropped. It will not be tried on more basins and the verdict
rule will not be changed.
