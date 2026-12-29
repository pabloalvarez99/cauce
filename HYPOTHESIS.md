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
