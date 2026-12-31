//! Licantén, June 2023: the test event. Every hydrological number is the one
//! fixed on Atacama 2015; nothing here was fitted to this flood.

use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use cauce_basin::{Drainage, Grid, closed_basins, drain, utm_south_to_lonlat};
use cauce_rain::liquid_fraction;

use super::{
    CLOSED_CELLS, CLOSED_DEPTH_M, DT, Frame, SPEEDS, inflow_cells, route_rain, scene_entry,
    steep_cells, travel_times, write_height, write_terrain,
};
use crate::io::{self, Result};
use crate::observed;

/// The runoff coefficient fitted on Atacama 2015, used as it is.
pub const ATACAMA_COEFFICIENT: f64 = 0.161;

pub const BASIN: Frame = Frame {
    nx: 2223,
    ny: 1556,
    cell: 90.0,
    west: 199_980.0,
    north: 6_180_030.0,
};
const SCENE: Frame = Frame {
    nx: 500,
    ny: 300,
    cell: 30.0,
    west: 219_000.0,
    north: 6_129_000.0,
};
/// Licantén's hospital, flooded in 2023 (OpenStreetMap: 34.98194 S, 71.98605 W).
const HOSPITAL: (f64, f64) = (219_000.0 + 280.5 * 30.0, 6_129_000.0 - 137.5 * 30.0);
/// Animated window: 96 h from 23 June 00:00 UTC, around the predicted peak and
/// reaching the radar pass of 26 June 23:36. It changes no hydrology.
const START_HOUR: usize = 72;
const WINDOW_H: usize = 96;
/// Highest discharge the gauge recorded before it failed (CIGIDEN 2023), m3/s:
/// a lower bound of the peak. Used only by the second, labelled scene.
const GAUGED_PEAK: f64 = 5300.0;
/// The town of Licantén (72.000 W, 34.986 S).
const TOWN: (f64, f64) = (226_155.0, 6_124_397.0);
/// The river gauge is looked for this close to the town, m.
const GAUGE_RADIUS_M: f64 = 1500.0;
/// 20 to 27 June 2023, from 00:00 UTC.
pub const HOURS: usize = 192;

/// The terrain that drains to the gauge at the town.
pub struct Catchment {
    pub dem: Grid<f64>,
    pub flow: Drainage,
    pub upstream: Vec<f64>,
    pub gauge: usize,
    pub closed: usize,
}

pub fn catchment(work: &Path) -> Result<Catchment> {
    let n = BASIN.nx * BASIN.ny;
    let dem = Grid::new(
        BASIN.nx,
        BASIN.ny,
        io::f32s(&work.join("basin_dem.bin"), n)?,
    );
    let mut outlet: Vec<bool> = dem.data.iter().map(|&z| z <= 0.0).collect();
    let spilled = drain(&dem, &outlet);
    let sinks = closed_basins(&dem, &spilled, CLOSED_DEPTH_M, CLOSED_CELLS);
    for &k in &sinks {
        outlet[k] = true;
    }
    let flow = drain(&dem, &outlet);
    let upstream = flow.accumulate(&vec![1.0; n]);
    let gauge = (0..n)
        .filter(|&k| {
            let (e, north) = BASIN.centre(k);
            (e - TOWN.0).hypot(north - TOWN.1) <= GAUGE_RADIUS_M
        })
        .max_by(|&a, &b| upstream[a].total_cmp(&upstream[b]))
        .ok_or("town outside the basin grid")?;
    Ok(Catchment {
        dem,
        closed: sinks.len(),
        flow,
        upstream,
        gauge,
    })
}

pub fn build(work: &Path, out: &Path) -> Result<()> {
    let Catchment {
        dem,
        flow,
        upstream,
        gauge,
        closed,
    } = catchment(work)?;
    let km2 = BASIN.cell * BASIN.cell / 1e6;
    let rain = io::rain(&work.join("rain.csv"))?;
    let freezing = io::freezing_level(&work.join("freezing.csv"))?;
    let travel = travel_times(&BASIN, &flow, &upstream, gauge, SPEEDS);
    let routed = route_rain(&BASIN, &dem, &travel, &rain, HOURS, |near, hour| {
        freezing.at(near, hour)
    });
    let q = routed.gross.discharge();
    let peak = q.iter().copied().fold(0.0, f64::max);
    let at = q.iter().position(|&v| v == peak).ok_or("no peak")?;
    let area = upstream[gauge] * km2;
    println!(
        "speeds {} and {} m/s, coefficient {ATACAMA_COEFFICIENT}",
        SPEEDS.0, SPEEDS.1
    );
    println!(
        "area above Licanten {area:.0} km2 ({} closed basins); rain {:.0} mm, liquid {:.0} mm",
        closed,
        routed.fallen / (area * 1e6) * 1e3,
        routed.liquid / (area * 1e6) * 1e3
    );
    println!(
        "predicted peak {:.0} m3/s (all liquid rain running off: {peak:.0} m3/s) at hour {:.1} after 2023-06-20 00 UTC",
        peak * ATACAMA_COEFFICIENT,
        at as f64 * DT / 3600.0
    );

    // The same calculation where the river enters the scene.
    let entry = scene_entry(&BASIN, &SCENE, &upstream)?;
    let travel = travel_times(&BASIN, &flow, &upstream, entry, SPEEDS);
    let inflow = route_rain(&BASIN, &dem, &travel, &rain, HOURS, |near, hour| {
        freezing.at(near, hour)
    })
    .gross
    .discharge();

    let cells = SCENE.nx * SCENE.ny;
    let bed = io::f32s(&work.join("scene_dem.bin"), cells)?;
    let (offset, scale) = write_terrain(out, &bed)?;
    write_height(out, &SCENE, &BASIN, &bed, &flow, &dem, &upstream)?;
    let hidden: Vec<bool> = bed
        .iter()
        .zip(steep_cells(&SCENE, &bed))
        .map(|(&z, steep)| steep || z <= 0.0)
        .collect();
    let mask = observed::new_water(work, "20230614", "20230626", SCENE.nx, &hidden)?;
    fs::write(out.join("observed.u8"), &mask)?;
    // The same rule between two dry dates: what it marks is noise.
    let control = observed::new_water(work, "20230602", "20230614", SCENE.nx, &hidden)?;
    for (name, m) in [("flood", &mask), ("dry control", &control)] {
        let count = |v: u8| m.iter().filter(|&&x| x == v).count();
        println!(
            "radar {name}: {} new water, {} unchanged, {} unseen",
            count(1),
            count(0),
            count(observed::UNKNOWN)
        );
    }

    let (col, channel) = inflow_cells(&SCENE, &bed, BASIN.centre(entry).1);
    let (lon, lat) = utm_south_to_lonlat(
        SCENE.west + SCENE.nx as f64 * SCENE.cell / 2.0,
        SCENE.north - SCENE.ny as f64 * SCENE.cell / 2.0,
        19,
    );
    let near = rain.lattice.weights(lon, lat);
    let town = SCENE
        .index(TOWN.0, TOWN.1)
        .ok_or("town outside the scene")?;
    let hospital = SCENE
        .index(HOSPITAL.0, HOSPITAL.1)
        .ok_or("hospital outside the scene")?;
    println!("ground at the hospital: {:.1} m", bed[hospital]);

    let per_hour = (3600.0 / DT) as usize;
    let window = &inflow[START_HOUR * per_hour..(START_HOUR + WINDOW_H) * per_hour];
    let top = window.iter().copied().fold(0.0, f64::max);
    for (file, factor, gauged) in [
        ("scene.json", ATACAMA_COEFFICIENT, false),
        ("scene-gauged.json", GAUGED_PEAK / top, true),
    ] {
        let mut inflows = String::new();
        for (i, &row) in channel.iter().enumerate() {
            let mut series = String::new();
            for (t, q) in window.iter().enumerate() {
                let share = q * factor / channel.len() as f64;
                let comma = if t == 0 { "" } else { "," };
                write!(
                    series,
                    "{comma}{{\"t_s\":{},\"m3_s\":{share:.2}}}",
                    t * DT as usize
                )?;
            }
            let comma = if i == 0 { "" } else { ",\n    " };
            write!(
                inflows,
                "{comma}{{\"col\":{col},\"row\":{row},\"series\":[{series}]}}"
            )?;
        }
        // Rain on the scene itself: the same in both, only the river is scaled.
        let fall: Vec<String> = (0..WINDOW_H)
            .map(|h| {
                let z = bed[town];
                let mm = rain.at(&near, START_HOUR + h)
                    * liquid_fraction(z, freezing.at(&near, START_HOUR + h));
                format!(
                    "{{\"t_s\":{},\"mm_h\":{:.3}}}",
                    h * 3600,
                    mm * ATACAMA_COEFFICIENT
                )
            })
            .collect();
        let text = Text::new(gauged, top * factor, GAUGED_PEAK / top);
        let json = format!(
            r#"{{
  "schema": 1,
  "id": "{id}",
  "title": {{"es": "{title_es}", "en": "{title_en}"}},
  "start_utc": "2023-06-23T00:00:00Z",
  "duration_s": {duration},
  "grid": {{"nx": {nx}, "ny": {ny}, "cell_m": 30, "epsg": 32719, "west_m": {west}, "north_m": {north}}},
  "terrain": {{"file": "terrain.u16", "offset_m": {offset}, "scale_m": {scale}}},
  "manning": 0.04,
  "edges": {{"north": "wall", "south": "wall", "west": "open", "east": "wall"}},
  "rain": [{fall}],
  "inflows": [
    {inflows}
  ],
  "places": [{{"name": "Hospital de Licantén", "col": {tcol}, "row": {trow}}}],
  "observed": {{"file": "observed.u8", "source": 2}},
  "sources": [
    {{"name": "Copernicus DEM GLO-30, produced using Copernicus WorldDEM-30 © DLR e.V. 2010-2014 and © Airbus Defence and Space GmbH 2014-2018 provided under COPERNICUS by the European Union and ESA; all rights reserved. The organisations in charge of the Copernicus programme by law or by delegation do not incur any liability for any use of the Copernicus WorldDEM-30", "url": "https://registry.opendata.aws/copernicus-dem/", "license": "Copernicus DEM licence (free, with attribution)", "retrieved": "2026-12-28"}},
    {{"name": "ERA5 hourly precipitation (ECMWF / Copernicus Climate Change Service) and forecast-model freezing level, via Open-Meteo", "url": "https://open-meteo.com/", "license": "CC BY 4.0", "retrieved": "2026-12-28"}},
    {{"name": "Contains modified Copernicus Sentinel data 2023 (Sentinel-1 RTC via Microsoft Planetary Computer)", "url": "https://planetarycomputer.microsoft.com/dataset/sentinel-1-rtc", "license": "CC BY 4.0", "retrieved": "2026-12-28"}},
    {{"name": "CIGIDEN 2023, Informe post desastre, inundaciones 21-26 junio 2023: at least 5300 m3/s at Licantén", "url": "https://cigiden.cl/wp-content/uploads/2026/08/CIGIDEN_Informe2023_Inundaciones_v02-1.pdf", "license": "Cited figure, © CIGIDEN", "retrieved": "2026-12-28"}},
    {{"name": "Hospital location © OpenStreetMap contributors", "url": "https://www.openstreetmap.org/copyright", "license": "ODbL 1.0", "retrieved": "2026-12-28"}}
  ],
  "limits": {{"es": "{limits_es}", "en": "{limits_en}"}},
  "limits_detail": {{"es": "{detail_es}", "en": "{detail_en}"}}
}}
"#,
            id = text.id,
            title_es = text.title[0],
            title_en = text.title[1],
            duration = WINDOW_H * 3600,
            nx = SCENE.nx,
            ny = SCENE.ny,
            west = SCENE.west,
            north = SCENE.north,
            fall = fall.join(","),
            tcol = hospital % SCENE.nx,
            trow = hospital / SCENE.nx,
            limits_es = text.limits[0],
            limits_en = text.limits[1],
            detail_es = text.detail[0],
            detail_en = text.detail[1],
        );
        fs::write(out.join(file), json)?;
        println!("{file}: peak inflow {:.0} m3/s", top * factor);
    }
    Ok(())
}

/// Spanish and English texts of one of the two scenes.
struct Text {
    id: &'static str,
    title: [&'static str; 2],
    limits: [String; 2],
    detail: [String; 2],
}

impl Text {
    fn new(gauged: bool, peak: f64, scale: f64) -> Self {
        let detail = [
            "La lluvia es del reanálisis ERA5 y la isoterma cero de un modelo de pronóstico, no de pluviómetros. El coeficiente de escorrentía (16 %) y las velocidades son los ajustados en Atacama 2015, sin cambios. El máximo de 5.300 m3/s es lo último que registró la estación antes de fallar (informe de CIGIDEN): el real pudo ser mayor. En el hospital este terreno marca 13,7 m y el agua medida en el pueblo llegó cerca de 10,3 m (las referencias de altura pueden no ser las mismas): el mapa puede mostrar seco un lugar que se inundó. El terreno es de 30 m, incluye techos y árboles, no muestra calles, defensas ni el fondo del río. El radar pasó dos días después del máximo: muestra solo el agua que quedaba, así que falta mucha de la zona que se inundó. No observado no significa seco. No hay margen de error calculado.",
            "Rain is from the ERA5 reanalysis and the freezing level from a forecast model, not from rain gauges. The runoff coefficient (16 %) and the flow speeds are those fitted on Atacama 2015, unchanged. The 5300 m3/s is the last the gauge recorded before it failed (CIGIDEN report): the real peak may have been higher. At the hospital this terrain reads 13.7 m while the water measured in town reached about 10.3 m (the height references may differ): the map can show dry a place that flooded. The terrain is 30 m, includes roofs and trees, and shows no streets, levees or river bed. The radar passed two days after the peak: it shows only the water still there, so much of what flooded is missing. Not observed does not mean dry. No error margin has been computed.",
        ];
        let mut detail = detail.map(String::from);
        if gauged {
            detail[0].push_str(&format!(
                " En esta escena el hidrograma del río se multiplicó por {scale:.1} para llegar a ese máximo; la lluvia sobre el terreno no se cambió."
            ));
            detail[1].push_str(&format!(
                " In this scene the river hydrograph was multiplied by {scale:.1} to reach that peak; the rain on the terrain was not changed."
            ));
            Self {
                id: "licanten-2023-gauged",
                title: [
                    "Licantén, junio de 2023: con el caudal registrado",
                    "Licantén, June 2023: with the recorded discharge",
                ],
                limits: [
                    format!(
                        "Reconstrucción, no un aviso. El río entra con un máximo de {peak:.0} m3/s, lo último que alcanzó a registrar la estación; la forma de la crecida en el tiempo es supuesta. Que el mapa no muestre agua en un lugar no significa que sea seguro."
                    ),
                    format!(
                        "A reconstruction, not a warning. The river comes in with a peak of {peak:.0} m3/s, the last the gauge managed to record; the shape of the flood in time is assumed. A place showing no water on the map is not thereby safe."
                    ),
                ],
                detail,
            }
        } else {
            Self {
                id: "licanten-2023",
                title: [
                    "Licantén, junio de 2023: la prueba sin ajustes",
                    "Licantén, June 2023: the untuned test",
                ],
                limits: [
                    format!(
                        "ESTE CÁLCULO SE QUEDA MUY CORTO. Con lo ajustado en Atacama el río llega a {peak:.0} m3/s; la estación registró al menos 5.300. La inundación real fue mucho mayor que la que muestra este mapa. No sirve para saber si un lugar es seguro."
                    ),
                    format!(
                        "THIS CALCULATION FALLS FAR SHORT. With what was fitted on Atacama the river reaches {peak:.0} m3/s; the gauge recorded at least 5300. The real flood was much larger than this map shows. It cannot tell whether a place is safe."
                    ),
                ],
                detail,
            }
        }
    }
}
