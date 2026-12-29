# Is the official river network where it says?

BCN's network is the base of every town map and is "referential". This checks 20
of its lines against a free satellite image. Written and committed, with the
seed, **before any point was drawn or any image was looked at**.

## Sample

- Universe: the lines of the network that pass within 500 m of a census block of
  the 151 listed places.
- 20 of them at random without repeating, then one point on each, uniform along
  the part within 500 m of a block. Seed `20261229`.
- No point is replaced, whatever it shows.

## Image

Sentinel-2 L2A at 10 m (contains modified Copernicus Sentinel data 2026), from
the Earth Search catalogue of Element 84: the least cloudy scene of 1 January to
1 December 2026 over the point, under 5 % cloud, the latest on a tie. Each chip
of 800 m shows true colour and near infrared side by side, each band stretched
between its 2nd and 98th percentile.

## Reading, blind to the official line

The official line is **not drawn**. A dashed transect is, perpendicular to it,
600 m long, marked in metres from a middle that is moved by a random hidden
distance of up to 150 m from the line. The reader writes where the most evident
channel bed crosses the transect, and how sure they are: `claro`, `dudoso` or
`no` (nothing to be seen). Only then is it compared with the line.

## Limits, known beforehand

- The reader is the AI model that wrote the script, not a photo interpreter, and
  nobody has been on the ground.
- At 10 m a reading is good to about 20 m, and a narrow dry gully does not show:
  `no` does not mean there is no watercourse.
- A channel moved by works or floods since BCN drew it counts as distance.
- 20 lines describe these 20; they are not a measure of the whole network.

    scripts/position_check.py chips
    scripts/position_check.py report

## Result (29 December 2026)

**This does not show that the network is where it says, nor that it is not.**
Read `data/checks/position.csv`; readings were committed before the comparison.

| Reading | Lines | Median distance | Within 30 m | Within 100 m | Largest |
| --- | --- | --- | --- | --- | --- |
| `claro` | 5 | 36 m | 2 | 5 | 90 m |
| `dudoso` | 11 | 34 m | 5 | 8 | 278 m |
| all seen | 16 | 35 m | 7 | 13 | 278 m |
| nothing seen | 4 | | | | |

A control added **after** seeing this: pairing the same readings with the hidden
shifts of other chips, as a reader who saw nothing would, gives a median of 55 m,
and 35 m or less in about 6 % of pairings. So the agreement is only a little
better than chance. The five `claro` readings all fall within 100 m; five lines
are too few to say more. Most readings were doubtful: at 10 m, a dry gully among
roads, fields and houses is hard to tell apart. A check that can settle this
needs a finer image with a licence that allows it, or a visit.
