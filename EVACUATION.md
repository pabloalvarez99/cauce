# Official evacuation plans for mudflows

Checked on 30 December 2026. **SENAPRED's library has mudflow evacuation plans
that anyone can download for 13 of the 151 listed places.** The page links each
one from its town, with the sector and the edition printed on it. We do not know
whether they are still in force, and each says it is only a reference image: the
page says to check with the municipality. For the other places we found none,
which is not the same as saying none exists.

On 29 December this page said that no plan could be downloaded. That was wrong.

Two of these plans draw a route. **Before opening either one:**

- **Islón (9209): do not cross the Santa Gracia ravine, by the ford of road D-305
  or anywhere else, even if it looks dry, and not even to reach the Meeting Point.**
  The route drawn crosses it, and a debris flow came down it in July 2026.
- **Cruz de Caña (9210): do not use its stretch along Cruz de Caña street in an
  emergency, even if it looks dry.** A deadly debris flow came down there in July 2026.

| Sector | Edition | Library record |
| --- | --- | --- |
| Alto del Carmen | April 2019 | [9208](https://bibliogrd.senapred.gob.cl/handle/1671/9208) |
| Antofagasta | July 2021 | [9217](https://bibliogrd.senapred.gob.cl/handle/1671/9217) |
| Quebrada Bonilla | May 2022 | [9217](https://bibliogrd.senapred.gob.cl/handle/1671/9217) |
| Chañaral | April 2019 | [9223](https://bibliogrd.senapred.gob.cl/handle/1671/9223) |
| El Salado | April 2019 | [9223](https://bibliogrd.senapred.gob.cl/handle/1671/9223) |
| Paipote | April 2019 | [9221](https://bibliogrd.senapred.gob.cl/handle/1671/9221) |
| Cruz de Caña. **Do not use its stretch along Cruz de Caña street in an emergency, even if it looks dry.** | July 2025 | [9210](https://bibliogrd.senapred.gob.cl/handle/1671/9210) |
| Diego de Almagro | April 2019 | [9224](https://bibliogrd.senapred.gob.cl/handle/1671/9224) |
| Islón. **Do not cross the Santa Gracia ravine, by the ford of road D-305 or anywhere else, even if it looks dry, and not even to reach the Meeting Point.** | July 2025 | [9209](https://bibliogrd.senapred.gob.cl/handle/1671/9209) |
| Taltal | September 2024 | [9219](https://bibliogrd.senapred.gob.cl/handle/1671/9219) |
| Los Loros | April 2019 | [9222](https://bibliogrd.senapred.gob.cl/handle/1671/9222) |
| Tierra Amarilla | April 2019 | [9222](https://bibliogrd.senapred.gob.cl/handle/1671/9222) |
| Tocopilla | November 2020 | [9230](https://bibliogrd.senapred.gob.cl/handle/1671/9230) |
| Quebrada Reverso | May 2022 | [9220](https://bibliogrd.senapred.gob.cl/handle/1671/9220) |

The same rows, by place, are in [`data/towns/plans.csv`](data/towns/plans.csv).
The plan filed under Copiapó covers Paipote only. There are also plans for
places that are not on our list: Hornitos and Michilla
([9218](https://bibliogrd.senapred.gob.cl/handle/1671/9218), May 2024).

Until 30 December this page said that Cruz de Caña was not on our list. It is,
and its sheet said that no plan had been found. That was wrong.

Only the plans of Islón and Cruz de Caña draw routes; the others mark meeting
points. **The route of Islón crosses the Santa Gracia ravine along road D-305**,
to the only meeting point. SERNAGEOMIN's [report on July
2022](https://repositorio.sernageomin.cl/items/0edebcf1-d985-4eb4-a99a-1f72b3b85521)
says (page 34 of the PDF) that the road crosses there by a ford with nothing
that shows how deep the flow is. The page says, beside the link and on paper,
not to cross it in an emergency, even if it looks dry. The plan of Cruz de Caña
draws no watercourse under its routes, but they run along streets inside the area
to evacuate. **On 19 and 20 July 2026, a year after that edition, a debris flow
came down there and killed two people.** The ministry of housing names the sector
of Cruz de Caña street among the hardest hit
([Resolución Exenta 837](https://www.minvu.gob.cl/wp-content/uploads/2026/09/Resolucion-Exenta-837-de-fecha-16.09.2026.pdf#page=19),
section 5.2), and the arrows of the plan run along that avenue. The page says so
beside the link and on paper. We do not know whether the plan was replaced since.

We opened every file and read its title, sector and edition. We do not copy its
meeting points: the file itself is the source, and it may have been replaced.

## What else was looked at

- SENAPRED's public viewer has layers of meeting points and evacuation routes
  (`CDC/PUNTO_ENCUENTRO`, `CDC/VIAS_EVAC`). Their records have no field saying
  for which hazard, and they state no licence or date. In a coastal town they may
  well be for tsunami. They must not be shown as meeting points for a mudflow.
- The SERNAGEOMIN maps of 2015 in [QUEBRADAS.md](QUEBRADAS.md) show areas
  proposed then. They are not a current plan.

## What SENAPRED says to do

Our words, before theirs: «Un Punto de Encuentro de tsunami no es para
aluviones.» In English: "A tsunami Meeting Point is not for mudflows."

From <https://senapred.cl/aluviones/>, read on 29 December 2026, in Spanish:
«Si debes evacuar, hazlo hacia lugares que la autoridad haya definido como
Puntos de Encuentro. Si no existen, aléjate del curso de ríos, esteros y
quebradas.»

In English (our translation): "If you must evacuate, do so to places designated
by authorities as Meeting Points. If none are indicated, move away from river
courses, streams, and ravines."

For someone who cannot get out in time, it says: «Si el aluvión se está
acercando y no puedes evacuar hacia un Punto de Encuentro, evacua hacia zonas
superiores de casas, techos, edificios u otra estructura.» No te quedes en un
puente ni en un badén. (That last sentence is ours: "Do not stay on a bridge or
at a ford.") In its [English
leaflet](https://bibliogrd.senapred.gob.cl/bitstream/handle/1671/8861/04_get_ready_with_senapred_mudslides_eng.pdf):
"If the mudslide is approaching and you cannot evacuate to a Meeting Point,
evacuate to higher areas—such as rooftops, upper floors, or sturdy elevated
structures." Nobody should wait for the way to be cut before going up.

On going back: «Vuelve a tu hogar cuando las autoridades indiquen que es seguro
hacerlo.» In the leaflet: "Return to your home only when authorities declare it
safe to do so."

For drivers, the same page says: «Si estás conduciendo y llegas a un área
afectada por el aluvión, evita cruzarla y aléjate del lugar.» In English (our
translation): "If you are driving and reach an area affected by the mudflow, do
not cross it, and move away."

## What this project adds

This is our own advice, not SENAPRED's: "If you have to leave and do not know of
a Meeting Point for mudflows, or cannot get to it, do not wait: move away now
from rivers, streams and ravines, and from streets where water or mud is coming
down."

In Spanish: «Si tienes que salir y no conoces un Punto de Encuentro para
aluviones, o no puedes llegar a él, no esperes: aléjate ya de ríos, esteros y
quebradas, y de las calles por donde baje agua o barro.»

And for everybody, whether or not they know their Meeting Point:

«No cruces ríos, esteros ni quebradas, ni calles con agua, barro o escombros,
aunque ya no se muevan: ni a pie ni en auto, ni siquiera para llegar a un Punto
de Encuentro. Si vas manejando, aléjate del lugar.»

"Do not cross rivers, streams or ravines, or streets with water, mud or debris,
even if it has stopped moving: not on foot, not by car, not even to reach a
Meeting Point. If you are driving, move away from the place."

A tsunami map or meeting point confirms neither a route nor a meeting point for
mudflows.

A draft request for the plans, not sent: [SOLICITUD_PLANOS.md](SOLICITUD_PLANOS.md).
