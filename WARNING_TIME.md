# How long the water took

Emergency numbers: **131** ambulance, **132** firefighters, **133** police
(read on 2026-12-29; [data/emergency.csv](data/emergency.csv)).

**This is not a forecast.** It is how long it took in two past floods. The next
one can be much faster, above all in a small ravine. If it is raining hard
upstream or an authority says to leave, leave; do not count hours. In an
emergency follow [SENAPRED](https://senapred.cl/).

*En simple: en 2015 el agua llegó a Chañaral cerca de un día después de que
empezó a llover fuerte en la cordillera. En 2023, unos dos días después de que
empezó a llover fuerte, Bomberos avisó que Licantén se iba a inundar; ya con
agua en las calles, en menos de una hora casi toda la comuna quedó bajo el agua,
según La Tercera. No es un pronóstico.*

"Heavy rain" here means the first hour in which the ERA5 reanalysis averages
1 mm or more over the area upstream (`scripts/rain_onset.py`). Local time.

## Chañaral, March 2015

*Así fue esa vez; otra vez puede ser mucho menos.* La próxima vez puede haber
mucho menos tiempo. That is how it went that time; next time there can be far
less time.

Heavy rain upstream from about **09:00 on 24 March**; half of the rain had fallen
by 07:00 on the 25th.

| Place, going downstream | Water arrived | Hours after the heavy rain began | Source |
|---|---|---|---|
| Diego de Almagro | 23:00, 24 March | about 14 | [1] |
| El Salado | 04:00, 25 March | about 19 | [1] |
| Chañaral | large flow under the bridge by 09:30; a first surge photographed about 11:45; the flood after noon, 25 March | about 24 to 28 | [1], [2] |

## Licantén, June 2023

*Así fue esa vez; otra vez puede ser mucho menos.* La próxima vez puede haber
mucho menos tiempo. That is how it went that time; next time there can be far
less time.

Heavy rain upstream from about **03:00 on 22 June**; its strongest hour was
17:00 that day.

| What happened | When | Hours after the heavy rain began | Source |
|---|---|---|---|
| The hospital was already working from a school, moved there beforehand | 04:30, 24 June | about 50 | [3] |
| Firefighters announced that flooding was imminent | 06:40, 24 June | about 52 | [3] |

The same report says that, with water already in the streets (people were moving
by boat), less than an hour later 90% of the commune was under water. About the
**hospital**, not the town, it quotes a nurse who was there in the 2008 flood:
then the water took about two hours to get in; in 2023 everything was flooded in
20 minutes [3]. We found no measured hour for the water entering the town.

## How wrong this can be

- The rain is a reanalysis on a grid of about 25 km, not rain gauges. The hour it
  crosses 1 mm can be off by several hours, and another threshold gives another
  hour. Take every figure as **plus or minus 6 hours** at least. This margin is
  our judgement; it has not been measured.
- The arrival hours come from newspaper accounts and a dated photograph, not from
  instruments.
- Two floods, both on long rivers. They say nothing about short ravines, where
  water can arrive within the hour.
- Copiapó, March 2015: [4] says the river overflowed into the centre in the early
  hours of the 25th. We could not open a source that gives the hour, so no time
  is given.

## Sources (read on 2026-12-29)

1. La Tercera, [El puente que inundó Chañaral](https://www.latercera.com/noticia/el-puente-que-inundo-chanaral/).
2. CR2, [Aluviones y resiliencia en Atacama](https://www.cr2.cl/wp-content/uploads/2019/01/Aluviones-y-resiliencia-en-Atacama.pdf), photographs of 25 March.
3. La Tercera, [Licantén: los médicos que no se rindieron frente al río](https://www.latercera.com/la-tercera-domingo/noticia/licanten-los-medicos-que-no-se-rindieron-frente-al-rio/O3WSTF42WNCXLAVTNQEDK5JBQE/), 2 July 2023.
4. El Dínamo, [report of 25 March 2015](https://www.eldinamo.cl/pais/2015/03/25/fotos-videos-desborde-de-rio-y-clases-suspendidas-por-precipitaciones-en-la-region-de-atacama/).

Rain: contains modified Copernicus Climate Change Service information; weather
data by [Open-Meteo.com](https://open-meteo.com/), CC BY 4.0.
