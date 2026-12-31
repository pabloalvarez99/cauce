//! `cauce-scene <prepared dir> <out dir>`: the scene of a past flood. The name
//! of the prepared directory picks the event.

mod causes;
mod footprint;
mod hypothesis;
mod io;
mod licanten;
mod observed;
mod score;
#[cfg(test)]
mod tests;
mod towns;

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use cauce_basin::route::Hydrograph;
use cauce_basin::{GreenAmpt, Grid, Texture, closed_basins, drain, utm_south_to_lonlat};
use cauce_rain::liquid_fraction;
use io::Result;

struct Frame {
    nx: usize,
    ny: usize,
    cell: f64,
    west: f64,
    north: f64,
}

impl Frame {
    fn centre(&self, k: usize) -> (f64, f64) {
        (
            self.west + ((k % self.nx) as f64 + 0.5) * self.cell,
            self.north - ((k / self.nx) as f64 + 0.5) * self.cell,
        )
    }

    fn index(&self, east: f64, north: f64) -> Option<usize> {
        let i = ((east - self.west) / self.cell).floor();
        let j = ((self.north - north) / self.cell).floor();
        (i >= 0.0 && j >= 0.0 && i < self.nx as f64 && j < self.ny as f64)
            .then(|| j as usize * self.nx + i as usize)
    }
}

const BASIN: Frame = Frame {
    nx: 2222,
    ny: 1778,
    cell: 90.0,
    west: 325_080.0,
    north: 7_170_030.0,
};
const SCENE: Frame = Frame {
    nx: 500,
    ny: 300,
    cell: 30.0,
    west: 336_000.0,
    north: 7_086_500.0,
};

/// Antofagasta radiosonde (IGRA CIM00085442): 4265 m on 24 March 2015 at 12 UTC
/// and 4283 m on 27 March; nothing on the two days in between.
const FREEZING_LEVEL_M: f64 = 4300.0;
/// Depressions at least this deep and wide keep their water (salt flats).
const CLOSED_DEPTH_M: f64 = 30.0;
const CLOSED_CELLS: usize = 500;
/// Flow speeds, m/s, and the catchment area where a channel starts, m2. The
/// speeds are not measured: they were chosen so that the peak falls on 25 March,
/// the date the sources give for the flood in Chañaral.
const HILLSLOPE_SPEED: f64 = 0.3;
const CHANNEL_SPEED: f64 = 3.0;
const CHANNEL_AREA_M2: f64 = 1.0e6;
/// Peak of the Salado flood estimated by Wilcox et al. (2016), m3/s.
const PUBLISHED_PEAK: f64 = 1000.0;
/// Ground steeper than this (15 degrees) is left out of the satellite layer.
const STEEP_SLOPE: f64 = 0.268;
/// Routing interval, s, counted from 2015-03-23 00:00 UTC.
/// Hillslope and channel speed, m/s, as fitted on Atacama 2015.
const SPEEDS: (f64, f64) = (HILLSLOPE_SPEED, CHANNEL_SPEED);
const DT: f64 = 600.0;
const HOURS: usize = 144;
/// Length of the animated window, hours.
const WINDOW_H: usize = 48;

struct Routed {
    /// What would arrive if all the rain ran off.
    gross: Hydrograph,
    /// Precipitation and its liquid part over the catchment, m3.
    fallen: f64,
    liquid: f64,
}

/// Sends the rain on every cell that drains to the outlet of `travel` along its
/// flow path. `freezing_level` gives the 0 °C height for rain points and hour.
fn route_rain(
    frame: &Frame,
    dem: &Grid<f64>,
    travel: &[Option<f64>],
    rain: &io::RainTable,
    hours: usize,
    freezing_level: impl Fn(&[(usize, f64); 4], usize) -> f64,
) -> Routed {
    let mut gross = Hydrograph::new(DT, hours * (3600.0 / DT) as usize);
    let (mut fallen, mut liquid_volume) = (0.0, 0.0);
    let area = frame.cell * frame.cell;
    for (k, t) in travel.iter().enumerate() {
        let Some(t) = *t else { continue };
        let (e, north) = frame.centre(k);
        let (lon, lat) = utm_south_to_lonlat(e, north, 19);
        let near = rain.lattice.weights(lon, lat);
        for hour in 0..hours.min(rain.mm[0].len()) {
            let mm = rain.at(&near, hour);
            if mm <= 0.0 {
                continue;
            }
            fallen += mm * 1e-3 * area;
            let liquid = liquid_fraction(dem.data[k], freezing_level(&near, hour));
            let volume = mm * 1e-3 * area * liquid;
            liquid_volume += volume;
            for part in 0..6 {
                gross.add(hour as f64 * 3600.0 + f64::from(part) * DT, t, volume / 6.0);
            }
        }
    }
    Routed {
        gross,
        fallen,
        liquid: liquid_volume,
    }
}

/// Seconds from every cell down to `entry`, `None` for cells that never get there.
fn travel_times(
    frame: &Frame,
    flow: &cauce_basin::Drainage,
    upstream: &[f64],
    entry: usize,
    (hillslope, channel): (f64, f64),
) -> Vec<Option<f64>> {
    flow.distance_to(entry, |k| {
        let speed = if upstream[k] * frame.cell * frame.cell >= CHANNEL_AREA_M2 {
            channel
        } else {
            hillslope
        };
        frame.cell / speed
    })
}

fn main() -> Result<()> {
    let mut args = std::env::args_os().skip(1).map(PathBuf::from).peekable();
    if args.peek().is_some_and(|a| a.as_os_str() == "score") {
        let (Some(event), Some(frames)) = (args.nth(1), args.next()) else {
            return Err("usage: cauce-scene score <event dir> <frames.raw>".into());
        };
        return score::run(&event, &frames);
    }
    if args.peek().is_some_and(|a| a.as_os_str() == "footprint") {
        let (Some(region), Some(work), Some(out)) = (args.nth(1), args.next(), args.next()) else {
            return Err("usage: cauce-scene footprint <towns dir> <prepared dir> <out dir>".into());
        };
        return footprint::build(&region, &work, &out);
    }
    if args.peek().is_some_and(|a| a.as_os_str() == "causes") {
        let Some(work) = args.nth(1) else {
            return Err("usage: cauce-scene causes <prepared licanten dir>".into());
        };
        return causes::run(&work);
    }
    if args.peek().is_some_and(|a| a.as_os_str() == "hypothesis") {
        let Some(work) = args.nth(1) else {
            return Err("usage: cauce-scene hypothesis <prepared itata dir>".into());
        };
        return hypothesis::run(&work);
    }
    if args.peek().is_some_and(|a| a.as_os_str() == "towns") {
        let (Some(work), Some(out)) = (args.nth(1), args.next()) else {
            return Err("usage: cauce-scene towns <prepared towns dir> <out dir> [region]".into());
        };
        let region = args.next().unwrap_or_else(|| "atacama".into());
        return towns::build(&work, &out, &region.to_string_lossy());
    }
    let (Some(work), Some(out)) = (args.next(), args.next()) else {
        return Err("usage: cauce-scene <prepared dir> <out dir>".into());
    };
    match work.file_name().and_then(|n| n.to_str()) {
        Some("licanten-2023") => licanten::build(&work, &out),
        _ => build(&work, &out),
    }
}

fn build(work: &Path, out: &Path) -> Result<()> {
    let n = BASIN.nx * BASIN.ny;
    let dem = Grid::new(
        BASIN.nx,
        BASIN.ny,
        io::f32s(&work.join("basin_dem.bin"), n)?,
    );
    let mut outlet: Vec<bool> = dem.data.iter().map(|&z| z <= 0.0).collect();
    let spilled = drain(&dem, &outlet);
    let area_spilled = spilled.accumulate(&vec![1.0; n]);
    let sinks = closed_basins(&dem, &spilled, CLOSED_DEPTH_M, CLOSED_CELLS);
    for &k in &sinks {
        outlet[k] = true;
    }
    let flow = drain(&dem, &outlet);
    let upstream = flow.accumulate(&vec![1.0; n]);

    let entry = scene_entry(&BASIN, &SCENE, &upstream)?;
    let km2 = BASIN.cell * BASIN.cell / 1e6;
    println!(
        "closed basins: {}; area draining into the scene: {:.0} km2 ({:.0} km2 if they spilled)",
        sinks.len(),
        upstream[entry] * km2,
        area_spilled[entry] * km2
    );

    // Route the rain that falls on the catchment to the entry point.
    let rain = io::rain(&work.join("rain.csv"))?;
    let travel = travel_times(&BASIN, &flow, &upstream, entry, SPEEDS);
    let routed = route_rain(&BASIN, &dem, &travel, &rain, HOURS, |_, _| FREEZING_LEVEL_M);
    let (gross, fallen, liquid_volume) = (routed.gross, routed.fallen, routed.liquid);
    let gross_q = gross.discharge();
    let gross_peak = gross_q.iter().copied().fold(0.0, f64::max);
    if gross_peak <= 0.0 {
        return Err("no runoff reaches the scene".into());
    }
    let coefficient = PUBLISHED_PEAK / gross_peak;
    println!(
        "precipitation {:.0} Mm3, of it rain {:.0} Mm3; peak if all rain ran off {:.0} m3/s; runoff coefficient {:.3}",
        fallen / 1e6,
        liquid_volume / 1e6,
        gross_peak,
        coefficient
    );
    if coefficient > 1.0 {
        return Err("the published peak needs more water than fell".into());
    }

    report_green_ampt(work, &dem, &travel, &rain)?;

    // The window starts when the river reaches 2 % of its peak.
    let first = gross_q
        .iter()
        .position(|&q| q >= 0.02 * gross_peak)
        .ok_or("no onset")?;
    let start_hour = first / (3600.0 / DT) as usize;
    let per_hour = (3600.0 / DT) as usize;
    let peak_step = gross_q
        .iter()
        .position(|&q| q == gross_peak)
        .ok_or("no peak")?;
    println!(
        "onset at hour {start_hour}, peak at hour {:.1} after 2015-03-23 00 UTC",
        peak_step as f64 * DT / 3600.0
    );

    write_scene(
        work,
        out,
        &SceneInput {
            dem: &dem,
            flow: &flow,
            upstream: &upstream,
            entry,
            rain: &rain,
            gross_q: &gross_q,
            coefficient,
            start_hour,
            per_hour,
        },
    )
}

/// What Green-Ampt with textbook parameters and SoilGrids texture would let run
/// off, for comparison with the fitted coefficient. Printed, not used.
fn report_green_ampt(
    work: &Path,
    dem: &Grid<f64>,
    travel: &[Option<f64>],
    rain: &io::RainTable,
) -> Result<()> {
    let n = dem.data.len();
    let mut texture = Vec::new();
    for prop in ["sand", "clay"] {
        // Mean of the top 30 cm, weighted by thickness, from g/kg to percent.
        let mut mean = vec![0.0; n];
        for (depth, weight) in [("0-5cm", 5.0), ("5-15cm", 10.0), ("15-30cm", 15.0)] {
            let layer = io::f32s(&work.join(format!("basin_{prop}_{depth}.bin")), n)?;
            for (m, v) in mean.iter_mut().zip(layer) {
                *m += v * weight / 30.0 / 10.0;
            }
        }
        texture.push(mean);
    }
    let (sand, clay) = (&texture[0], &texture[1]);
    for saturation in [0.1, 0.5, 0.9] {
        let (mut liquid, mut runoff, mut blank, mut total) = (0.0, 0.0, 0u64, 0u64);
        for k in (0..n).filter(|&k| travel[k].is_some()) {
            total += 1;
            if sand[k] + clay[k] <= 0.0 {
                blank += 1;
                continue;
            }
            let mut soil = GreenAmpt::new(Texture::classify(sand[k], clay[k]).soil(), saturation);
            let (e, north) = BASIN.centre(k);
            let (lon, lat) = utm_south_to_lonlat(e, north, 19);
            let near = rain.lattice.weights(lon, lat);
            let fraction = liquid_fraction(dem.data[k], FREEZING_LEVEL_M);
            for hour in 0..HOURS {
                let depth = rain.at(&near, hour) * 1e-3 * fraction;
                liquid += depth;
                runoff += depth - soil.step(depth / 3600.0, 3600.0);
            }
        }
        println!(
            "Green-Ampt, initial saturation {saturation}: runoff coefficient {:.4} ({:.0} % of cells without soil data)",
            runoff / liquid,
            100.0 * blank as f64 / total as f64
        );
    }
    Ok(())
}

struct SceneInput<'a> {
    dem: &'a Grid<f64>,
    flow: &'a cauce_basin::Drainage,
    upstream: &'a [f64],
    entry: usize,
    rain: &'a io::RainTable,
    gross_q: &'a [f64],
    coefficient: f64,
    start_hour: usize,
    per_hour: usize,
}

/// Height of each basin cell above the channel it drains to.
fn above_drainage(
    frame: &Frame,
    dem: &Grid<f64>,
    flow: &cauce_basin::Drainage,
    upstream: &[f64],
) -> Vec<f64> {
    let channel_cells = CHANNEL_AREA_M2 / (frame.cell * frame.cell);
    let n = dem.data.len();
    let mut base = vec![0.0; n];
    for &k in flow.order.iter().rev() {
        let k = k as usize;
        base[k] = match flow.down[k] {
            Some(d) if upstream[k] < channel_cells => base[d as usize],
            _ => dem.data[k],
        };
    }
    (0..n).map(|k| (dem.data[k] - base[k]).max(0.0)).collect()
}

/// Writes `terrain.u16` and `bed.f32`; returns their offset and scale, m.
fn write_terrain(out: &Path, bed: &[f64]) -> Result<(f64, f64)> {
    let lowest = bed.iter().copied().fold(f64::INFINITY, f64::min);
    let offset = lowest.min(0.0).floor();
    let scale = 0.1;
    let quantized: Vec<u16> = bed
        .iter()
        .map(|&z| ((z - offset) / scale).round() as u16)
        .collect();
    fs::create_dir_all(out)?;
    fs::write(
        out.join("terrain.u16"),
        quantized
            .iter()
            .flat_map(|v| v.to_le_bytes())
            .collect::<Vec<u8>>(),
    )?;
    fs::write(
        out.join("bed.f32"),
        quantized
            .iter()
            .flat_map(|&v| ((offset + f64::from(v) * scale) as f32).to_le_bytes())
            .collect::<Vec<u8>>(),
    )?;
    Ok((offset, scale))
}

/// Writes `height.u16`, the height above the river in decimetres that the
/// simple methods of SCORING.md flood by.
fn write_height(
    out: &Path,
    scene: &Frame,
    basin: &Frame,
    bed: &[f64],
    flow: &cauce_basin::Drainage,
    dem: &Grid<f64>,
    upstream: &[f64],
) -> Result<()> {
    let river = score::RIVER_AREA_M2 / (basin.cell * basin.cell);
    let mut base = vec![0.0; dem.data.len()];
    for &k in flow.order.iter().rev() {
        let k = k as usize;
        base[k] = match flow.down[k] {
            Some(d) if upstream[k] < river => base[d as usize],
            _ => dem.data[k],
        };
    }
    let height: Vec<u8> = (0..bed.len())
        .flat_map(|k| {
            let (e, north) = scene.centre(k);
            let h = basin
                .index(e, north)
                .map_or(f64::from(u16::MAX), |b| (bed[k] - base[b]) * 10.0);
            (h.round().clamp(0.0, f64::from(u16::MAX)) as u16).to_le_bytes()
        })
        .collect();
    fs::write(out.join("height.u16"), height)?;
    Ok(())
}

fn steep_cells(frame: &Frame, bed: &[f64]) -> Vec<bool> {
    let slopes = Grid::new(frame.nx, frame.ny, bed.to_vec());
    (0..bed.len())
        .map(|k| {
            slopes
                .neighbours(k)
                .map(|(m, dist)| (bed[k] - bed[m]).abs() / (dist * frame.cell))
                .fold(0.0, f64::max)
                > STEEP_SLOPE
        })
        .collect()
}

/// Where the river comes in: the low cells of the channel two columns in from
/// the east edge, near `entry_north`.
fn inflow_cells(frame: &Frame, bed: &[f64], entry_north: f64) -> (usize, Vec<usize>) {
    let col = frame.nx - 3;
    let around = ((frame.north - entry_north) / frame.cell) as usize;
    let rows = around.saturating_sub(15)..(around + 16).min(frame.ny - 1);
    let floor = rows
        .clone()
        .map(|j| bed[j * frame.nx + col])
        .fold(f64::INFINITY, f64::min);
    let channel: Vec<usize> = rows
        .filter(|j| bed[j * frame.nx + col] <= floor + 3.0)
        .collect();
    println!("inflow rows {channel:?} at {floor:.0} m");
    (col, channel)
}

/// Where the largest drainage crosses the east side of `scene`.
fn scene_entry(basin: &Frame, scene: &Frame, upstream: &[f64]) -> Result<usize> {
    let east = scene.west + scene.nx as f64 * scene.cell - 60.0;
    (0..scene.ny)
        .filter_map(|j| basin.index(east, scene.centre(j * scene.nx).1))
        .max_by(|&a, &b| upstream[a].total_cmp(&upstream[b]))
        .ok_or_else(|| "scene outside the basin grid".into())
}

fn write_scene(work: &Path, out: &Path, input: &SceneInput) -> Result<()> {
    let cells = SCENE.nx * SCENE.ny;
    let bed = io::f32s(&work.join("scene_dem.bin"), cells)?;
    let sea: Vec<bool> = bed.iter().map(|&z| z <= 0.0).collect();

    let (offset, scale) = write_terrain(out, &bed)?;
    write_height(
        out,
        &SCENE,
        &BASIN,
        &bed,
        input.flow,
        input.dem,
        input.upstream,
    )?;

    let height = above_drainage(&BASIN, input.dem, input.flow, input.upstream);
    let scene_height: Vec<f64> = (0..cells)
        .map(|k| {
            let (e, north) = SCENE.centre(k);
            BASIN.index(e, north).map_or(0.0, |b| height[b])
        })
        .collect();
    let seen = observed::change(
        work,
        "20150220_LC08",
        &[
            "20150409_LC08",
            "20150425_LC08",
            "20150503_LE07",
            "20150924_LE07",
        ],
        &scene_height,
        &sea,
    )?;
    let mut seen = seen;
    // Shadows and vegetation on hillsides change too, and no flood stays there.
    for (m, steep) in seen.mask.iter_mut().zip(steep_cells(&SCENE, &bed)) {
        if steep {
            *m = observed::UNKNOWN;
        }
    }
    fs::write(out.join("observed.u8"), &seen.mask)?;
    let count = |v: u8| seen.mask.iter().filter(|&&m| m == v).count();
    println!(
        "observed: {} changed, {} unchanged, {} unseen; thresholds {:?}",
        count(1),
        count(0),
        count(observed::UNKNOWN),
        seen.threshold
    );

    let (col, channel) = inflow_cells(&SCENE, &bed, BASIN.centre(input.entry).1);

    let seconds = |step: usize| step * DT as usize;
    let begin = input.start_hour * input.per_hour;
    let end = (begin + WINDOW_H * input.per_hour).min(input.gross_q.len());
    let mut inflows = String::new();
    for (i, &row) in channel.iter().enumerate() {
        let mut series = String::new();
        for (t, q) in input.gross_q[begin..end].iter().enumerate() {
            let share = q * input.coefficient / channel.len() as f64;
            let comma = if t == 0 { "" } else { "," };
            write!(
                series,
                "{comma}{{\"t_s\":{},\"m3_s\":{share:.2}}}",
                seconds(t)
            )?;
        }
        let comma = if i == 0 { "" } else { ",\n    " };
        write!(
            inflows,
            "{comma}{{\"col\":{col},\"row\":{row},\"series\":[{series}]}}"
        )?;
    }

    // Net rain over the scene itself, uniform, as seen from its centre.
    let (lon, lat) = utm_south_to_lonlat(
        SCENE.west + SCENE.nx as f64 * SCENE.cell / 2.0,
        SCENE.north - SCENE.ny as f64 * SCENE.cell / 2.0,
        19,
    );
    let near = input.rain.lattice.weights(lon, lat);
    let rain_series: Vec<String> = (0..WINDOW_H)
        .map(|h| {
            let mm = input.rain.at(&near, input.start_hour + h);
            format!(
                "{{\"t_s\":{},\"mm_h\":{:.3}}}",
                h * 3600,
                mm * input.coefficient
            )
        })
        .collect();

    let (day, hour) = (23 + input.start_hour / 24, input.start_hour % 24);
    let place = |name: &str, east: f64, north: f64| {
        let k = SCENE.index(east, north).unwrap_or(0);
        format!(
            "{{\"name\":\"{name}\",\"col\":{},\"row\":{}}}",
            k % SCENE.nx,
            k / SCENE.nx
        )
    };
    let json = format!(
        r#"{{
  "schema": 1,
  "id": "atacama-2015-chanaral",
  "title": {{"es": "Chañaral, marzo de 2015: el río Salado", "en": "Chañaral, March 2015: the Salado River"}},
  "start_utc": "2015-03-{day:02}T{hour:02}:00:00Z",
  "duration_s": {duration},
  "grid": {{"nx": {nx}, "ny": {ny}, "cell_m": 30, "epsg": 32719, "west_m": {west}, "north_m": {north}}},
  "terrain": {{"file": "terrain.u16", "offset_m": {offset}, "scale_m": {scale}}},
  "manning": 0.04,
  "edges": {{"north": "wall", "south": "wall", "west": "open", "east": "wall"}},
  "rain": [{rain}],
  "inflows": [
    {inflows}
  ],
  "places": [{places}],
  "observed": {{"file": "observed.u8", "source": 2}},
  "sources": [
    {{"name": "Copernicus DEM GLO-30, produced using Copernicus WorldDEM-30 © DLR e.V. 2010-2014 and © Airbus Defence and Space GmbH 2014-2018 provided under COPERNICUS by the European Union and ESA; all rights reserved. The organisations in charge of the Copernicus programme by law or by delegation do not incur any liability for any use of the Copernicus WorldDEM-30", "url": "https://registry.opendata.aws/copernicus-dem/", "license": "Copernicus DEM licence (free, with attribution)", "retrieved": "2026-12-28"}},
    {{"name": "ERA5 hourly precipitation (ECMWF / Copernicus Climate Change Service) via Open-Meteo", "url": "https://open-meteo.com/", "license": "CC BY 4.0", "retrieved": "2026-12-28"}},
    {{"name": "Landsat 7 and 8 Collection 2 surface reflectance, USGS, via Microsoft Planetary Computer", "url": "https://planetarycomputer.microsoft.com/dataset/landsat-c2-l2", "license": "Public domain", "retrieved": "2026-12-28"}},
    {{"name": "Wilcox et al. 2016, Geophys. Res. Lett. 43, 8035: Salado flood peak of about 1000 m3/s", "url": "https://doi.org/10.1002/2016GL069751", "license": "Cited figure", "retrieved": "2026-12-28"}},
    {{"name": "IGRA 2 radiosonde, Antofagasta (NOAA NCEI)", "url": "https://www.ncei.noaa.gov/products/weather-balloon/integrated-global-radiosonde-archive", "license": "Public domain", "retrieved": "2026-12-28"}},
    {{"name": "SoilGrids 2.0 soil texture, ISRIC (tried for infiltration, not used in the inflow)", "url": "https://soilgrids.org/", "license": "CC BY 4.0", "retrieved": "2026-12-28"}}
  ],
  "limits": {{
    "es": "Reconstrucción, no un aviso. El agua que entra por el río es supuesta y no se sabe cuánto error tiene: ni el máximo ni la hora están comprobados. Que el mapa no muestre agua o barro en un lugar no significa que sea seguro.",
    "en": "A reconstruction, not a warning. The water coming down the river is assumed and its error is unknown: neither the peak nor the timing has been checked. A place showing no water or mud on the map is not thereby safe."
  }},
  "limits_detail": {{
    "es": "El caudal que entra es SUPUESTO: nadie lo midió para esta escena. El método de infiltración que probamos (Green-Ampt con suelos de SoilGrids) no predice ninguna escorrentía para esos días, así que se usó en su lugar un solo número ajustado: de la lluvia del reanálisis ERA5 escurre el {percent:.0} %, igual en toda la cuenca y todo el tiempo, para que el máximo sea cerca de 1.000 m3/s, la cifra de un estudio que solo leímos en resumen. No hay margen de error calculable: si el máximo real fue otro, el caudal cambia en la misma proporción. Por eso el máximo no valida nada, y la hora tampoco: las velocidades aguas arriba se eligieron para que caiga el 25 de marzo. El terreno es de 30 m, incluye techos y no muestra calles. La mancha del satélite marca dónde cambió el suelo (barro), no la profundidad, y puede faltar o sobrar. Donde no hay observación (nubes, laderas de más de 15°) no significa que no hubo barro. Que el cálculo no llegue a un lugar no significa que sea seguro.",
    "en": "The river inflow is ASSUMED: nobody measured it for this scene. The infiltration method we tried (Green-Ampt with SoilGrids soils) predicts no runoff at all for those days, so a single fitted number is used instead: {percent:.0} % of the ERA5 reanalysis rain runs off, the same everywhere and all the time, so that the peak is about 1000 m3/s, a figure from a study we have only read in summary. No error margin can be computed: if the real peak was different, the inflow changes in the same proportion. The peak therefore validates nothing, and neither does the timing: the upstream speeds were chosen so that it falls on 25 March. The terrain is 30 m, includes roofs and shows no streets. The satellite layer marks where the ground changed (mud), not how deep the water was, and it can miss or over-mark. Where nothing was observed (clouds, slopes over 15 degrees) does not mean there was no mud. A place the computation does not reach is not thereby safe."
  }}
}}
"#,
        duration = (end - begin) * DT as usize,
        nx = SCENE.nx,
        ny = SCENE.ny,
        west = SCENE.west,
        north = SCENE.north,
        rain = rain_series.join(","),
        places = [place("Río Salado en Chañaral", 338_415.0, 7_085_645.0),].join(","),
        percent = 100.0 * input.coefficient,
    );
    fs::write(out.join("scene.json"), json)?;
    fs::write(
        out.join("bed.json"),
        format!(
            "{{\"nx\":{},\"ny\":{},\"dx\":30,\"dy\":30,\"crs\":\"EPSG:32719\",\"west\":{},\"north\":{},\"source\":\"Copernicus DEM GLO-30\",\"licence\":\"Copernicus DEM licence, attribution required\"}}\n",
            SCENE.nx, SCENE.ny, SCENE.west, SCENE.north
        ),
    )?;
    Ok(())
}
