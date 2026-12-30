# cauce

**If water or mud is coming: move away now from rivers, streams and ravines, and from streets where water or mud is coming down, without crossing them. If you cannot get away, go up now, onto something solid. Do not wait for it to cut your way.**

**Si viene agua o barro: aléjate ya de ríos, esteros y quebradas, y de las calles por donde baje agua o barro, sin cruzarlos. Si no puedes alejarte, sube ya a algo firme. No esperes a que te corte el paso.**

**In an emergency, call: 131 ambulance, 132 fire brigade (Bomberos), 133 police (Carabineros).** GitHub issues are for problems with the page; nobody reads them right away.

**Ante una emergencia, llama: 131 ambulancia, 132 Bomberos, 133 Carabineros.** Los issues de GitHub son para problemas de la página; nadie los lee al momento.

Which ravines and rivers pass near a town, and how past floods compare with a
computation.

Early development. **Past events only; this is not a hazard warning.** In an
emergency follow [SENAPRED](https://senapred.cl/).
[En español](#en-español).

## The test it failed

**The computation fell four times short, so it is no good for deciding anything
on large rivers.** For the Mataquito at Licantén, June 2023, with everything set
on another flood (Atacama 2015), it gives 1,241 m³/s. The gauge recorded at
least 5,300 m³/s before it failed. Nothing was adjusted to close the gap; why it
happens: mostly a runoff coefficient taken from a desert, which does not explain
all of it. See [LICANTEN.md](LICANTEN.md).

We tried one correction, a runoff coefficient for winter. On eight floods of
another river, the Itata, it beat the coefficient used today and lost to a method
that does not even look at the rain: the typical error was a factor of 1.48
today, 1.25 with the correction and 1.09 without rain
([HYPOTHESIS.md](HYPOTHESIS.md)). The correction is dropped. So cauce does not
compute discharges from rain to warn or forecast, and no danger level comes from
rain. The inflow of the past events shown here is an estimate, not a measurement.

How long the water took in past floods: [WARNING_TIME.md](WARNING_TIME.md).

## What works

**A recent error in the water solver:** it could create water on a slope. ENGINE 3
fixes it. For the Chañaral water computed before the fix it could not be checked
whether it held water in excess. No event water has been recomputed and checked yet, so none is published
and we make no claim about the accuracy of the solver.

- `crates/shallow`: finite volume shallow water solver. Blocks far from any water
  are skipped and bands of blocks run on several threads; a test requires the
  same bits either way.
- `crates/run`: `cauce-run`, which computes an event's frames natively.
- A page that runs that solver in the browser: lift the gate of a dam on a
  100 m channel and compare with Ritter (dry bed) or Stoker (wet bed).
- A viewer for reconstructed events. Atacama, March 2015 (Chañaral) shows the
  relief and the satellite mud footprint; its water is being recomputed.
  Its inflow was estimated, not measured, so the page says so and shows water
  only as three scenarios (half, the estimate, one and a half) next to their
  comparison with the footprint, simple methods included. The build refuses
  anything less.

## Compute an event

```sh
cargo run --release -p cauce-run -- data/events/atacama-2015-chanaral target/frames.raw
```

It takes long: on a busy 8-core desktop it wrote 18 of its 144 frames in the
first six minutes. Every cell that can change is computed. While it rains on
the whole grid that means all of them. `--film-mm 1` holds water shallower than
1 mm where it is, so that most blocks can be skipped: about six times faster over
the first 4 h of the Chañaral scene, at the price of up to 5.6 % of the visible
cells changing class. It is off by default and not used for anything published.
Measure it with `scripts/compare_frames.py exact.raw film.raw 150000`.

## Is there a watercourse near my town?

The page lists the places of Antofagasta, Atacama and Coquimbo from `data/towns`,
one region at a time. In Antofagasta only the official network is drawn: our lines
fail there too often. For each place, "What happened before here?" lists the dated
records that name it or its sector, apart from those that only speak of its
comuna; where there is none it says that this does not mean it never happened
([HISTORY.md](HISTORY.md)). Picking a place first says
how many watercourses of the official river network the computed lines find and
miss, then draws that network (Biblioteca del Congreso Nacional de Chile,
referential: a watercourse may be missing or shifted) as a solid line and our
computed line as a thinner dotted one, over the
relief. Printing a town gives one side for the door: the nearest watercourse, the
map, SENAPRED's advice on where to go and the numbers 131, 132 and 133. SENAPRED's
library has mudflow evacuation plans for 13 of the places
([EVACUATION.md](EVACUATION.md)): the page links each with its sector and edition,
and says it does not know whether it is still in force. It says how far the nearest watercourse of either layer is from the
census blocks, rounded to 100 m, and which layer it is. It also shows which of the three groups of `QUEBRADAS.md` the town is in,
in the same words, and its SERNAGEOMIN documents, next to what SENAPRED says to
do. No address or location is asked for. "Print" gives a black-and-white sheet
for that town, for a
neighbours' board or a school: map and documents on the front; on the back, SENAPRED's advice
and the national emergency numbers, each with its official source (`data/emergency.csv`). The numbers and the date they
were checked also head the page and every sheet. Every town is compared with the
official network ([CHANNEL_CHECK.md](CHANNEL_CHECK.md)), map against map and not
on the ground. It is not a hazard map, and a town that is not
listed is not thereby safe.

What the reports say about each of eighteen towns, in Spanish:
[docs/pueblos](docs/pueblos/README.md). A town that is not there is not thereby
safe.

**La línea puede estar corrida; en lo que revisamos, hasta unos 280 metros.**
The line can be off. We compared 20 official lines with Sentinel-2 images and
could not confirm their position: in the 16 where something was visible the median
offset was about 35 m and the largest about 280 m, while a reader
who had seen nothing would get about 55 m ([POSITION_CHECK.md](POSITION_CHECK.md)).

## Safety texts

Every text that protects the reader is listed in
`web/test/browser/safety-texts.ts`. A browser test fails if one is missing in
Spanish or English, cannot be seen on a phone or a desktop, or starts lower than
what it warns about; another fails if ground the satellite could not judge looks
like ground without mud.

## Keyboard, large text, slow phone

`web/test/browser/` runs the built page in headless Chromium: Tab reaches every
control, each control has a name and each slider a value in words, text at 200 %
fits a 320 px screen and keeps AA contrast. On a simulated 3G link (400 ms,
50 kB/s) with the main thread slowed six times it also requires the warning
within 5 s, the map within 20 s, under 700 kB, and a reload with the server
gone. Those 700 kB save the town maps of Atacama only; the maps of another
region are saved when it is picked. It has not been tried with a real screen reader or on a real phone.

## Run

Needs Rust with the `wasm32-unknown-unknown` target and Node 22.

```sh
cd web
npm ci
npm run dev   # http://127.0.0.1:5173
```

`./ci.sh` runs every check. How runs are scored against satellite footprints,
and the simple method they have to beat, is fixed in [SCORING.md](SCORING.md).
 Data origins and licences are in [DATA.md](DATA.md).

## How to help

[Open an issue](https://github.com/pabloalvarez99/cauce/issues/new/choose): the “Peligro / Wrong or dangerous advice” form is for anything that could harm someone. Issues are for problems with the page, not for emergencies. If you write code: [contributing guide](CONTRIBUTING.md) and [code of conduct](CODE_OF_CONDUCT.md).

## En español

**Qué quebradas y ríos pasan cerca de un pueblo, y cómo se comparan crecidas
pasadas con un cálculo.** En desarrollo temprano. **Solo eventos pasados; esto no
es una alerta de peligro.** En una emergencia sigue a
[SENAPRED](https://senapred.cl/). El cálculo falló su prueba en ríos grandes
([The test it failed](#the-test-it-failed), en inglés), así que no calcula
caudales desde la lluvia para avisar ni pronosticar. No es un mapa de peligro, y
un pueblo que no aparece no está por eso a salvo.

[Abre un issue](https://github.com/pabloalvarez99/cauce/issues/new/choose): el formulario «Peligro» es para lo que puede dañar a alguien. Los issues son para problemas de la página, no para emergencias. Si programas: [guía para aportar](CONTRIBUTING.md) y [código de conducta](CODE_OF_CONDUCT.md).

## License

Code: [MIT](LICENSE). The [code of conduct](CODE_OF_CONDUCT.md) is adapted from the
Contributor Covenant 2.1, [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).
