# How an event is scored against the satellite

Written and committed before any finished run was compared with either
footprint. Changes after a score exists must be listed at the end with their
reason.

What had already been seen when this was written: partial Chañaral frames from
an earlier solver (with a bug, since withdrawn) drawn over the 2015 footprint,
and a picture of the 2023 radar footprint alone. No model output has been seen
over the 2023 footprint, and no score has been computed for either event.

## What is compared

- **Model footprint:** every cell that reaches water class 1 or more (0.1 m) in
  any frame. Only complete runs (145 frames) are scored.
- **Satellite footprint:** `observed.u8`, 1 marked, 0 not marked.
- **Scored cells:** satellite 0 or 1, ground above sea level. Cells the satellite
  could not see (255) are never scored; how many of them each method floods is
  printed next to the score.

With H hits (both), M misses (satellite only) and F false alarms (method only):
hit rate H/(H+M), false alarm ratio F/(H+F), critical success index
CSI = H/(H+M+F). H, M and F are always published with them.

## The simple methods to beat

Both flood every cell whose height above the river is at most h. The height is
the 30 m terrain minus the 90 m elevation of the first cell along its flow path
that drains at least 100 km², so only the river counts, not hillside gullies.
It is in `height.u16` (decimetres). No rain, no discharge, no physics.

- **Fitted height:** h chosen once, to give the best CSI on Chañaral 2015, in
  steps of 0.5 m up to 30 m, then used unchanged on every other event.
- **Equal area:** h chosen per event so that it floods as many scored cells as
  the model (the smallest such h). It uses no footprint at all, and tells
  whether the model puts its water in better places than height alone.

The empty map and the all-flooded map are printed too.

## Verdict

The model **beats the simple method** on an event only if its CSI is higher than
both. Otherwise the result is published as the simple method winning.

On Chañaral the fitted height has seen the answer, so it has the advantage
there; the model's runoff coefficient and speeds were fitted to published peak
and date, not to the footprint. Chañaral is the development event and Licantén
the test.

## What each footprint cannot tell

- **2015** marks changed ground, mostly mud, seen weeks later. Water that left no
  trace is missed.
- **2023** is water still standing at one radar pass, 26 June 23:36 UTC, two days
  after the peak and after the 48 h the model computes (which end 25 June 00:00
  UTC). A model cell that flooded and drained counts here as a false alarm. So
  for Licantén the false alarm ratio and CSI are lower bounds of skill, and the
  figure to read is the **hit rate at equal area**, the model against height
  alone. Both scenes are scored: the untuned one is the test; the gauged one
  only judges the hydraulics.

One footprint per event, from our own processing, is not ground truth.

## Changes made before any score or finished run existed

- **Licantén window, 48 h to 96 h** (23 to 27 June, a frame every 40 min), so
  that the computation reaches the radar pass. Raised by the review of the
  engine role. No hydrological number changed.
- **Licantén is scored twice:** the water in the frame nearest the radar pass
  (frame 143, 26 June 23:20 UTC) against the radar, which is the figure to read
  and where false alarms mean something; and the maximum footprint, as above,
  whose false alarms include water that drained before the pass. At the radar
  time the equal-area method floods as many scored cells as that frame.
- **Local rain in the gauged scene** is the same as in the untuned one
  (coefficient 0.161); only the river is scaled.

## Running it

    cauce-scene score data/events/<id> <frames.raw>

## A third event: Copiapó, March 2015

Written and committed before its footprint was produced or looked at, and
before any computation of this place existed.

It is the same storm as Chañaral in another river basin, so that Atacama does
not rest on one place. It was not used to fit anything.

- **Window:** 500 × 300 cells of 30 m, EPSG:32719, west 363 210, south
  6 965 970, centred on the census blocks of the city of Copiapó and Paipote.
- **Satellite footprint:** the rule of 2015 with its thresholds and its dates
  unchanged: Landsat on 20 February against 9 and 25 April, 3 May and 24
  September 2015, path 001 row 079; slopes over 15 degrees not evaluated.
- **Simple methods:** the fitted height is the one chosen on Chañaral; equal
  area as above. Same scoring, same verdict.
- **Inflow:** none yet, and no score can be computed until one is written here.
  The daily gauges in CAMELS-CL read at most 19.7 m³/s in the river at Pastillo,
  some 75 km upstream (25 March); the gauge in the city has no data, and no
  gauge on Quebrada Paipote is in the set. Whoever chooses the inflow does so
  without using the footprint.

A city is a harder target than the Chañaral window: streets cleared of mud
before the later images read as unchanged, and building work reads as change.

## A score that was seen and then voided (2026-12-29)

The first finished Chañaral run (factor 1, 48 h, ENGINE 2) was scored before the
error of the water solver was known: hit rate **0.891**, false alarm ratio
**0.457**, CSI **0.509**, above both simple methods. ENGINE 2 can create water on
a step of the bed, and with thin sheets on rough, nearly flat ground, so **this
score is void**: it is not a result of cauce and is not to be quoted as one.

It is written here because we have seen it. The rule above does not change
because of it: same footprint, scored cells, simple methods, fitted height and
verdict for the run with the corrected engine, whether its figures come out
better or worse.

Whether that ENGINE 2 run held more water than it should **could not be
checked**: its frames keep depth classes and no outflow.

## The run with the corrected engine

Written while that run was still computing, before any of its frames was looked
at or scored by this role. The rule above is unchanged, and `cauce-scene score`
is the same program that gave the void figures. The run scored is the scenario of
factor 1. It is run with

    scripts/score_run.py data/events/atacama-2015-chanaral <frames.raw>

which first refuses a run that is incomplete or older than ENGINE 3, or whose
water does not close within 0.01 % of what came in: rain and river counted from
the scene, stored water summed from the final depths, plus what the program says
left through the edges or soaked in (that last part cannot be checked from
outside). A run refused for its water gets no score, and that is what is
published.

### Result, factor 1 (2026-12-29, ENGINE 3)

The run passed: same scene inputs, 145 frames, 89,136,945 m³ in, 5,915,624 m³
stored, 83,221,321 m³ out by the program's count, closing within 0.001 m³.

| Maximum footprint | Hits | Misses | False | Hit rate | False alarm ratio | CSI |
|---|---|---|---|---|---|---|
| model | 2849 | 348 | 2396 | **0.891** | **0.457** | **0.509** |
| height <= 3.0 m (fitted) | 2249 | 948 | 3387 | 0.703 | 0.601 | 0.342 |
| height <= 2.7 m (equal area) | 2159 | 1038 | 3142 | 0.675 | 0.593 | 0.341 |
| empty map | 0 | 3197 | 0 | 0.000 | 0.000 | 0.000 |
| all flooded | 3197 | 0 | 51524 | 1.000 | 0.942 | 0.058 |

By the rule above, the model beats both simple methods on this scenario. It also
floods 629 cells that could not be evaluated.

What this does not say: the river inflow is assumed, not measured, with its peak
fitted through a runoff coefficient; the footprint is our own reading of satellite
images; about 46 of every 100 cells the model floods showed no change. Factors 0.5
and 1.5 are still computing, and the page shows nothing until the three are scored.

The frames are **byte for byte those of the voided ENGINE 2 run**, so the figures
are the same. The scene inputs match and the engine sources differ. The motor
role reported why: the new run redid no step in any of the 145 frames, ENGINE 3
departs from ENGINE 2 only when a step is redone, and step counts and volume
errors agree frame by frame. So the fault did not act on this scene with factor
1; that says nothing about other scenes.
