//! Which places of the census of a region lie next to the drainage line of a large
//! catchment. This is topography only: no rain, no flood depth, no danger level.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use cauce_basin::{Drainage, Grid, closed_basins, drain};

use crate::io::{self, Result};
use crate::{CLOSED_CELLS, CLOSED_DEPTH_M, Frame};

/// The grid of `scripts/prepare.py` (`TOWNS_GRID`).
pub const REGION: Frame = Frame {
    nx: 3890,
    ny: 5556,
    cell: 90.0,
    west: 249_930.0,
    north: 7_219_980.0,
};
const ANTOFAGASTA: Frame = Frame {
    nx: 4398,
    ny: 7019,
    cell: 90.0,
    west: 317_700.0,
    north: 7_704_540.0,
};
const COQUIMBO: Frame = Frame {
    nx: 2195,
    ny: 4222,
    cell: 90.0,
    west: 231_930.0,
    north: 6_797_340.0,
};

/// The grids of `scripts/prepare.py` (`TOWNS_GRIDS`), by region.
fn frame_of(region: &str) -> Result<&'static Frame> {
    match region {
        "atacama" => Ok(&REGION),
        "antofagasta" => Ok(&ANTOFAGASTA),
        "coquimbo" => Ok(&COQUIMBO),
        _ => Err(format!("unknown region {region}").into()),
    }
}
/// Regions whose computed lines are published. Antofagasta's missed more than half
/// of the official watercourses: only the official network is shown there.
fn publishes_lines(region: &str) -> bool {
    region != "antofagasta"
}
/// The computed layer: a drainage line counts from this catchment area up, km2.
/// It comes second to the official network (CHANNEL_CHECK.md).
const CHANNEL_KM2: f64 = 1.0;
/// Rural census areas are only said to be crossed by larger lines, km2.
const RURAL_KM2: f64 = 10.0;
/// Distances from the point of a block to the drainage line, m.
const NEAR_M: [f64; 2] = [200.0, 500.0];
const SENSITIVITY_KM2: [f64; 4] = [1.0, 10.0, 100.0, 1000.0];
/// Margin of a town map around the points of its blocks, and its largest side, cells.
const MARGIN: usize = 17;
const MAX_SIDE: usize = 200;
/// Last column of every row, so that a file opened on its own says what it is.
/// No commas or quotes: it goes into the CSV as it is.
const NOTE: &str = "Distancia a un cauce del mapa oficial (referencial: puede faltar o estar \
    corrido) o calculado con el relieve (puede fallar): no es nivel de peligro y 0 no significa \
    seguro / Distance to an official (reference only) or computed watercourse: not a hazard \
    level and 0 does not mean safe. Biblioteca del Congreso Nacional de Chile; INE Censo 2024 \
    (CC BY-SA 4.0); Copernicus DEM: see TOWNS.md";
/// The same for the rural table, which only uses computed lines.
const RURAL_NOTE: &str = "Solo cauces calculados con el relieve: no es nivel de peligro y vacio \
    no significa seguro / Computed drainage lines only: not a hazard level and empty does not \
    mean safe. INE Censo 2024 (CC BY-SA 4.0); Copernicus DEM: see TOWNS.md";
/// The same where only the official network is used.
const OFFICIAL_NOTE: &str = "Distancia a un cauce del mapa oficial (referencial: puede faltar o \
    estar corrido): no es nivel de peligro y 0 no significa seguro / Distance to an official \
    watercourse (reference only): not a hazard level and 0 does not mean safe. Biblioteca del \
    Congreso Nacional de Chile; INE Censo 2024 (CC BY-SA 4.0): see TOWNS.md";

/// The largest catchment, km2, among the cells with their centre within
/// `radius` of a point, and the cell that has it.
fn largest_near(
    frame: &Frame,
    km2: &[f64],
    (east, north): (f64, f64),
    radius: f64,
) -> Option<(f64, usize)> {
    let steps = (radius / frame.cell).ceil() as i64;
    let mut best: Option<(f64, usize)> = None;
    for dj in -steps..=steps {
        for di in -steps..=steps {
            let at = (
                east + di as f64 * frame.cell,
                north + dj as f64 * frame.cell,
            );
            let Some(k) = frame.index(at.0, at.1) else {
                continue;
            };
            let (e, n) = frame.centre(k);
            if (e - east).hypot(n - north) <= radius && best.is_none_or(|(a, _)| km2[k] > a) {
                best = Some((km2[k], k));
            }
        }
    }
    best
}

/// Distance from a point to the closest centre of a cell that is `on`, if any is
/// within `radius`.
fn nearest(
    frame: &Frame,
    (east, north): (f64, f64),
    radius: f64,
    on: impl Fn(usize) -> bool,
) -> Option<f64> {
    let steps = (radius / frame.cell).ceil() as i64;
    let mut best: Option<f64> = None;
    for dj in -steps..=steps {
        for di in -steps..=steps {
            let at = (
                east + di as f64 * frame.cell,
                north + dj as f64 * frame.cell,
            );
            let Some(k) = frame.index(at.0, at.1) else {
                continue;
            };
            let (e, n) = frame.centre(k);
            let d = (e - east).hypot(n - north);
            if d <= radius && on(k) && best.is_none_or(|b| d < b) {
                best = Some(d);
            }
        }
    }
    best
}

/// Which layer holds the closest line of a place, and how far it is, m.
fn closest(official: Option<f64>, computed: Option<f64>) -> (&'static str, Option<f64>) {
    match (official, computed) {
        // The page says «under 100 m» there: it cannot tell the two apart.
        (Some(o), Some(c)) if o == c || o.max(c) < 100.0 => ("both", Some(o.min(c))),
        (Some(o), Some(c)) if o < c => ("official", Some(o)),
        (_, Some(c)) => ("computed", Some(c)),
        (Some(o), None) => ("official", Some(o)),
        (None, None) => ("", None),
    }
}

fn shorter(a: Option<f64>, b: Option<f64>) -> Option<f64> {
    a.into_iter().chain(b).reduce(f64::min)
}

#[derive(Default)]
struct Place {
    people: u32,
    near: [u32; 2],
    largest_km2: f64,
    cut: bool,
    official_m: Option<f64>,
    computed_m: Option<f64>,
}

/// The first line `scripts/prepare.py` writes in each table: columns are taken by their place.
const BLOCKS_HEADER: &str = "comuna\tlocality\tplace\tcategory\tpeople\teast_m\tnorth_m";
const AREAS_HEADER: &str = "id\tcomuna\tlocality\tplace\tcategory\tpeople";

fn rows(path: &Path, header: &str) -> Result<Vec<Vec<String>>> {
    let columns = header.split('\t').count();
    let text = String::from_utf8(io::read(path)?)?;
    io::body(path, &text, header)?
        .map(|line| {
            let row: Vec<String> = line.split('\t').map(str::to_owned).collect();
            if row.len() == columns {
                Ok(row)
            } else {
                Err(format!("{}: bad row {line:?}", path.display()).into())
            }
        })
        .collect()
}

/// A CSV field; census names have no quotes or line breaks.
fn field(name: &str) -> String {
    if name.contains([',', '"']) {
        format!("\"{}\"", name.replace('"', "\"\""))
    } else {
        name.to_owned()
    }
}

/// A folder name: lower case ASCII, words joined by hyphens.
fn slug(name: &str) -> String {
    let plain: String = name
        .chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'á' => 'a',
            'é' => 'e',
            'í' => 'i',
            'ó' => 'o',
            'ú' | 'ü' => 'u',
            'ñ' => 'n',
            c if c.is_ascii_alphanumeric() => c,
            _ => ' ',
        })
        .collect();
    plain.split_whitespace().collect::<Vec<_>>().join("-")
}

/// First cell and length of a map side that holds the block cells `at` plus the
/// margin, inside a grid of `n` cells. A town wider than the largest side is cut
/// around its mean block.
fn side(at: &[usize], n: usize) -> (usize, usize, bool) {
    let low = at.iter().min().map_or(0, |&v| v.saturating_sub(MARGIN));
    let high = at.iter().max().map_or(0, |&v| (v + MARGIN + 1).min(n));
    if high - low <= MAX_SIDE {
        return (low, high - low, false);
    }
    let mean = at.iter().sum::<usize>() / at.len();
    let from = mean.saturating_sub(MAX_SIDE / 2).min(n - MAX_SIDE);
    (from, MAX_SIDE, true)
}

/// `terrain.u16`, `blocks.u8`, `meta.json` and, if `lines`, `lines.u8` of one place.
fn map(
    frame: &Frame,
    out: &Path,
    [comuna, locality, name]: [&str; 3],
    cells: &[usize],
    dem: &Grid<f64>,
    km2: &[f64],
    lines_too: bool,
) -> Result<()> {
    let columns: Vec<usize> = cells.iter().map(|&k| k % frame.nx).collect();
    let lines: Vec<usize> = cells.iter().map(|&k| k / frame.nx).collect();
    let (i0, nx, cut_x) = side(&columns, frame.nx);
    let (j0, ny, cut_y) = side(&lines, frame.ny);
    let window: Vec<usize> = (j0..j0 + ny)
        .flat_map(|j| (i0..i0 + nx).map(move |i| j * frame.nx + i))
        .collect();
    let offset = window
        .iter()
        .fold(f64::MAX, |m, &k| m.min(dem.data[k]))
        .floor()
        - 1.0;
    let terrain: Vec<u8> = window
        .iter()
        .flat_map(|&k| {
            let v = ((dem.data[k] - offset) / 0.1).round();
            (v.clamp(0.0, f64::from(u16::MAX)) as u16).to_le_bytes()
        })
        .collect();
    let line: Vec<u8> = window
        .iter()
        .map(|&k| u8::from(km2[k] >= CHANNEL_KM2))
        .collect();
    let block: Vec<u8> = window.iter().map(|k| u8::from(cells.contains(k))).collect();
    fs::create_dir_all(out)?;
    fs::write(out.join("terrain.u16"), terrain)?;
    if lines_too {
        fs::write(out.join("lines.u8"), line)?;
    }
    fs::write(out.join("blocks.u8"), block)?;
    let text = |s: &str| s.replace('\\', "\\\\").replace('"', "\\\"");
    let meta = format!(
        r#"{{
  "place": "{}",
  "locality": "{}",
  "comuna": "{}",
  "nx": {nx},
  "ny": {ny},
  "cell_m": {cell},
  "epsg": 32719,
  "west_m": {west},
  "north_m": {north},
  "terrain": {{"file": "terrain.u16", "offset_m": {offset}, "scale_m": 0.1}},
{channel}  "cropped": {cropped},
  "read_this": "{NOTE}"
}}
"#,
        text(name),
        text(locality),
        text(comuna),
        cell = frame.cell,
        channel = if lines_too {
            format!("  \"channel_km2\": {CHANNEL_KM2},\n")
        } else {
            String::new()
        },
        west = frame.west + i0 as f64 * frame.cell,
        north = frame.north - j0 as f64 * frame.cell,
        cropped = cut_x || cut_y,
    );
    fs::write(out.join("meta.json"), meta)?;
    Ok(())
}

/// The region's elevation, its drainage and how many closed basins it has.
pub fn drainage(frame: &Frame, work: &Path) -> Result<(Grid<f64>, Drainage, usize)> {
    let n = frame.nx * frame.ny;
    let dem = Grid::new(frame.nx, frame.ny, io::f32s(&work.join("dem.bin"), n)?);
    let mut outlet: Vec<bool> = dem.data.iter().map(|&z| z <= 0.0).collect();
    let spilled = drain(&dem, &outlet);
    let sinks = closed_basins(&dem, &spilled, CLOSED_DEPTH_M, CLOSED_CELLS);
    for &k in &sinks {
        outlet[k] = true;
    }
    let flow = drain(&dem, &outlet);
    Ok((dem, flow, sinks.len()))
}

pub fn build(work: &Path, out: &Path, region: &str) -> Result<()> {
    build_on(frame_of(region)?, work, out, region)
}

/// The same on any grid, so that a test can give it a small one.
fn build_on(frame: &Frame, work: &Path, out: &Path, region: &str) -> Result<()> {
    let n = frame.nx * frame.ny;
    let (dem, flow, sinks) = drainage(frame, work)?;
    let cell_km2 = frame.cell * frame.cell / 1e6;
    let km2 = flow.accumulate(&vec![cell_km2; n]);
    // For scripts/channel_check.py: how much drains through each cell.
    let bytes: Vec<u8> = km2.iter().flat_map(|&v| (v as f32).to_le_bytes()).collect();
    fs::write(work.join("km2.bin"), bytes)?;
    // Catchments that reach the edge of the grid may be larger than computed.
    let edge: Vec<f64> = (0..n)
        .map(|k| f64::from(u8::from(dem.on_edge(k) && dem.data[k] > 0.0)))
        .collect();
    let edge = flow.accumulate(&edge);
    // The official network on the same grid: `scripts/channel_check.py --raster`.
    let raster = work
        .parent()
        .ok_or("the work folder has no parent")?
        .join(format!("hydro/bcn-{region}.bin"));
    let official = io::read(&raster)?;
    if official.len() != n {
        return Err(format!("{}: {} cells, not {n}", raster.display(), official.len()).into());
    }
    let ours = publishes_lines(region);

    // How much the answer depends on what counts as a drainage line.
    let mut by_threshold = [0u32; SENSITIVITY_KM2.len()];
    let mut in_blocks = 0;
    let mut places: BTreeMap<[String; 4], Place> = BTreeMap::new();
    // The cells that hold the point of a block, one list per place.
    let mut blocks: BTreeMap<[String; 4], Vec<usize>> = BTreeMap::new();
    for row in rows(&work.join("blocks.tsv"), BLOCKS_HEADER)? {
        let people: u32 = row[4].parse()?;
        let point = (row[5].parse()?, row[6].parse()?);
        let Some(cell) = frame.index(point.0, point.1) else {
            return Err(format!("block outside the grid: {row:?}").into());
        };
        let key = [0, 1, 2, 3].map(|i| row[i].clone());
        blocks.entry(key.clone()).or_default().push(cell);
        let place = places.entry(key).or_default();
        place.people += people;
        in_blocks += people;
        let widest = largest_near(frame, &km2, point, NEAR_M[1]).map_or(0.0, |v| v.0);
        for (total, &threshold) in by_threshold.iter_mut().zip(&SENSITIVITY_KM2) {
            if widest >= threshold {
                *total += people;
            }
        }
        let theirs = nearest(frame, point, NEAR_M[1], |k| official[k] > 0);
        let computed = nearest(frame, point, NEAR_M[1], |k| km2[k] >= CHANNEL_KM2).filter(|_| ours);
        place.official_m = shorter(place.official_m, theirs);
        place.computed_m = shorter(place.computed_m, computed);
        let either = shorter(theirs, computed);
        for (i, radius) in NEAR_M.iter().enumerate() {
            if either.is_some_and(|d| d <= *radius) {
                place.near[i] += people;
            }
        }
        if let Some((area, k)) = largest_near(frame, &km2, point, NEAR_M[1])
            && ours
            && area >= CHANNEL_KM2
        {
            place.largest_km2 = place.largest_km2.max(area);
            place.cut |= edge[k] > 0.0;
        }
    }
    // The maps of Atacama keep the folder the page was built with.
    let maps = if region == "atacama" {
        out.join("maps")
    } else {
        out.join(format!("maps-{region}"))
    };
    let mut folders = std::collections::BTreeSet::new();
    for ([comuna, locality, name, _], cells) in &blocks {
        // Two villages of a comuna may share a name: then the locality tells them apart.
        let shared = blocks
            .keys()
            .filter(|k| &k[0] == comuna && &k[2] == name)
            .count()
            > 1;
        let folder = if shared {
            slug(&format!("{comuna} {name} {locality}"))
        } else {
            slug(&format!("{comuna} {name}"))
        };
        if !folders.insert(folder.clone()) {
            return Err(format!("two places would share the map {folder}").into());
        }
        let names = [comuna.as_str(), locality, name];
        map(frame, &maps.join(folder), names, cells, &dem, &km2, ours)?;
    }
    let mut places: Vec<_> = places.into_iter().collect();
    places.sort_by(|a, b| b.1.near[1].cmp(&a.1.near[1]).then_with(|| a.0.cmp(&b.0)));
    let mut csv = format!(
        "comuna,locality,place,category,people,people_within_{:.0}_m,people_within_{:.0}_m,\
         nearest_line,nearest_m",
        NEAR_M[0], NEAR_M[1]
    );
    if ours {
        csv.push_str(",largest_catchment_km2,catchment_cut_by_grid");
    }
    csv.push_str(",read_this\n");
    for ([comuna, locality, name, category], p) in &places {
        let (line, distance) = closest(p.official_m, p.computed_m);
        write!(
            csv,
            "{},{},{},{},{},{},{},{line},{}",
            field(comuna),
            field(locality),
            field(name),
            field(category),
            p.people,
            p.near[0],
            p.near[1],
            distance.map_or(String::new(), |d| format!("{d:.0}"))
        )?;
        if ours {
            let largest = if p.largest_km2 > 0.0 {
                format!("{:.0}", p.largest_km2)
            } else {
                String::new()
            };
            let cut = if p.cut { "yes" } else { "no" };
            writeln!(csv, ",{largest},{cut},{NOTE}")?;
        } else {
            writeln!(csv, ",{OFFICIAL_NOTE}")?;
        }
    }
    fs::create_dir_all(out)?;
    fs::write(out.join(format!("{region}-places.csv")), csv)?;

    if !ours {
        println!("{} places; computed lines not published", places.len());
        return Ok(());
    }

    // Rural census areas: only whether a drainage line crosses them.
    let ids = io::u16s(&work.join("areas.bin"), n)?;
    let mut crossed: BTreeMap<u16, (f64, f64, bool)> = BTreeMap::new();
    for (k, &id) in ids.iter().enumerate() {
        if id > 0 {
            let a = crossed.entry(id).or_insert((0.0, 0.0, false));
            a.0 += cell_km2;
            a.1 = a.1.max(km2[k]);
            a.2 |= km2[k] >= RURAL_KM2 && edge[k] > 0.0;
        }
    }
    let (mut rural, mut rural_crossed) = (0, 0);
    let mut areas = Vec::new();
    for row in rows(&work.join("areas.tsv"), AREAS_HEADER)? {
        let found = crossed.get(&row[0].parse()?).copied();
        let people: u32 = row[5].parse()?;
        rural += people;
        if found.is_some_and(|f| f.1 >= RURAL_KM2) {
            rural_crossed += people;
        }
        areas.push((row, found));
    }
    areas.sort_by(|a, b| {
        let largest = |x: &Option<(f64, f64, bool)>| x.map_or(-1.0, |v| v.1);
        largest(&b.1)
            .total_cmp(&largest(&a.1))
            .then_with(|| a.0.cmp(&b.0))
    });
    let mut csv = String::from(
        "comuna,locality,place,category,people,census_area_km2,largest_catchment_km2,\
         catchment_cut_by_grid,read_this\n",
    );
    for (row, found) in &areas {
        let (size, largest, cut) = match found {
            Some((size, largest, cut)) => (
                format!("{size:.1}"),
                format!("{largest:.0}"),
                if *cut { "yes" } else { "no" },
            ),
            None => (String::new(), String::new(), ""),
        };
        writeln!(
            csv,
            "{},{},{},{},{},{size},{largest},{cut},{RURAL_NOTE}",
            field(&row[1]),
            field(&row[2]),
            field(&row[3]),
            field(&row[4]),
            row[5]
        )?;
    }
    fs::write(out.join(format!("{region}-rural.csv")), csv)?;
    println!(
        "{} closed basins; {} places, {} rural areas",
        sinks,
        places.len(),
        areas.len()
    );
    println!("people in urban and village blocks: {in_blocks}");
    for (total, threshold) in by_threshold.iter().zip(&SENSITIVITY_KM2) {
        println!(
            "  within {:.0} m of a line draining {threshold:.0} km2 or more: {total}",
            NEAR_M[1]
        );
    }
    println!(
        "people in rural areas: {rural}; in areas crossed by a line draining \
         {RURAL_KM2:.0} km2 or more: {rural_crossed}"
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_town_map_holds_its_blocks_and_has_a_largest_side() {
        assert_eq!(side(&[100, 120], 1000), (83, 55, false));
        assert_eq!(side(&[3], 1000), (0, 21, false));
        assert_eq!(side(&[100, 500], 1000), (200, 200, true));
        assert_eq!(slug("CHAÑARAL EL SALADO"), "chanaral-el-salado");
    }

    #[test]
    fn the_closer_layer_wins_and_is_named() {
        assert_eq!(closest(Some(90.0), Some(180.0)), ("official", Some(90.0)));
        assert_eq!(closest(Some(180.0), Some(90.0)), ("computed", Some(90.0)));
        assert_eq!(closest(Some(90.0), Some(90.0)), ("both", Some(90.0)));
        assert_eq!(closest(Some(99.0), Some(10.0)), ("both", Some(10.0)));
        assert_eq!(closest(Some(100.0), Some(10.0)), ("computed", Some(10.0)));
        assert_eq!(closest(Some(90.0), None), ("official", Some(90.0)));
        assert_eq!(closest(None, None), ("", None));
    }

    #[test]
    fn only_cells_inside_the_radius_count() {
        let frame = Frame {
            nx: 9,
            ny: 1,
            cell: 90.0,
            west: 0.0,
            north: 90.0,
        };
        let km2 = [50.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 20.0, 0.0];
        let point = frame.centre(4);
        assert_eq!(largest_near(&frame, &km2, point, 200.0), Some((1.0, 4)));
        assert_eq!(largest_near(&frame, &km2, point, 270.0), Some((20.0, 7)));
        assert_eq!(largest_near(&frame, &km2, point, 360.0), Some((50.0, 0)));
    }

    /// A valley that falls to the west, 60 by 41 cells of 90 m: its floor is row
    /// 20, column `i` of which drains 39 cells of each column from `i` to 58.
    /// The official line is row 10.
    const VALLEY: Frame = Frame {
        nx: 60,
        ny: 41,
        cell: 90.0,
        west: 0.0,
        north: 3690.0,
    };

    /// A block at a cell centre: place, locality, people, column, row.
    const BLOCKS: [(&str, &str, u32, usize, usize); 8] = [
        ("BAJO", "UNO", 10, 30, 20),
        ("BAJO", "UNO", 5, 30, 23),
        ("ENTRE", "DOS", 7, 30, 15),
        ("GEMELO", "SUR", 6, 30, 22),
        ("ARRIBA", "TRES", 3, 30, 11),
        ("GEMELO", "NORTE", 2, 30, 8),
        ("BOCA", "CUATRO", 1, 2, 20),
        ("LEJOS", "CINCO", 4, 30, 32),
    ];

    fn little_endian<const N: usize>(values: impl Iterator<Item = [u8; N]>) -> Vec<u8> {
        values.flatten().collect()
    }

    /// Writes the inputs of the valley and runs the build. Returns the root folder.
    fn built(region: &str) -> std::path::PathBuf {
        let root =
            std::env::temp_dir().join(format!("cauce-towns-{region}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let work = root.join("work/towns");
        fs::create_dir_all(&work).unwrap();
        fs::create_dir_all(root.join("work/hydro")).unwrap();
        let cells = || (0..VALLEY.ny).flat_map(|j| (0..VALLEY.nx).map(move |i| (i, j)));
        let height = |(i, j): (usize, usize)| (2 * (i + 1) + 10 * j.abs_diff(20)) as f32;
        let dem = little_endian(cells().map(|c| height(c).to_le_bytes()));
        fs::write(work.join("dem.bin"), dem).unwrap();
        let official: Vec<u8> = cells().map(|(_, j)| u8::from(j == 10)).collect();
        fs::write(root.join(format!("work/hydro/bcn-{region}.bin")), official).unwrap();
        let mut blocks = format!("{BLOCKS_HEADER}\n");
        for (place, locality, people, i, j) in BLOCKS {
            let (east, north) = VALLEY.centre(j * VALLEY.nx + i);
            writeln!(
                blocks,
                "C\t{locality}\t{place}\tAldea\t{people}\t{east}\t{north}"
            )
            .unwrap();
        }
        fs::write(work.join("blocks.tsv"), blocks).unwrap();
        // Area 1 holds the valley floor, area 2 a hillside; area 3 has no cell.
        let areas = little_endian(cells().map(|(i, j)| {
            let id: u16 = match j {
                18..=22 if (10..=30).contains(&i) => 1,
                30..=35 if (10..=30).contains(&i) => 2,
                _ => 0,
            };
            id.to_le_bytes()
        }));
        fs::write(work.join("areas.bin"), areas).unwrap();
        fs::write(
            work.join("areas.tsv"),
            format!(
                "{AREAS_HEADER}\n3\tC\tL\tSIN CELDAS\tFundo\t30\n2\tC\tL\tLADERA\tFundo\t20\n\
                 1\tC\tL\tFONDO\tFundo\t10\n"
            ),
        )
        .unwrap();
        build_on(&VALLEY, &work, &root.join("out"), region).unwrap();
        root
    }

    /// The rows of a table without the header and without the note.
    fn table(path: &Path, note: &str) -> Vec<String> {
        let text = fs::read_to_string(path).unwrap();
        text.lines()
            .skip(1)
            .map(|l| l.strip_suffix(&format!(",{note}")).unwrap().to_owned())
            .collect()
    }

    #[test]
    fn the_build_of_a_small_valley_gives_the_distances_worked_by_hand() {
        let root = built("coquimbo");
        let out = root.join("out");
        // Distances are rows times 90 m; catchments are cells times 0.0081 km2.
        assert_eq!(
            table(&out.join("coquimbo-places.csv"), NOTE),
            [
                "C,UNO,BAJO,Aldea,15,10,15,computed,0,11,no",
                "C,DOS,ENTRE,Aldea,7,0,7,both,450,10,no",
                "C,SUR,GEMELO,Aldea,6,6,6,computed,180,11,no",
                "C,TRES,ARRIBA,Aldea,3,3,3,official,90,,no",
                "C,NORTE,GEMELO,Aldea,2,2,2,official,180,,no",
                "C,CUATRO,BOCA,Aldea,1,1,1,computed,0,18,yes",
                "C,CINCO,LEJOS,Aldea,4,0,0,,,,no",
            ]
        );
        assert_eq!(
            table(&out.join("coquimbo-rural.csv"), RURAL_NOTE),
            [
                "C,L,FONDO,Fundo,10,0.9,15,no",
                "C,L,LADERA,Fundo,20,1.0,0,no",
                "C,L,SIN CELDAS,Fundo,30,,,",
            ]
        );
        // Two villages called GEMELO: the locality tells their maps apart.
        let maps = out.join("maps-coquimbo");
        for folder in ["c-gemelo-norte", "c-gemelo-sur", "c-entre"] {
            assert!(maps.join(folder).join("meta.json").is_file(), "{folder}");
        }
        // The map of BAJO: columns 13 to 47, rows 3 to 40.
        let bajo = maps.join("c-bajo");
        let meta = fs::read_to_string(bajo.join("meta.json")).unwrap();
        for part in [
            "\"nx\": 35,",
            "\"ny\": 38,",
            "\"west_m\": 1170,",
            "\"north_m\": 3420,",
            "\"offset_m\": 27,",
            "\"channel_km2\": 1,",
            "\"cropped\": false,",
        ] {
            assert!(meta.contains(part), "{part} in {meta}");
        }
        let terrain = fs::read(bajo.join("terrain.u16")).unwrap();
        assert_eq!(terrain.len(), 35 * 38 * 2);
        assert_eq!(u16::from_le_bytes([terrain[0], terrain[1]]), 1710);
        let lines = fs::read(bajo.join("lines.u8")).unwrap();
        let floor: Vec<u8> = (0..35 * 38).map(|k| u8::from(k / 35 == 17)).collect();
        assert_eq!(lines, floor);
        let blocks = fs::read(bajo.join("blocks.u8")).unwrap();
        let marked: Vec<usize> = (0..blocks.len()).filter(|&k| blocks[k] == 1).collect();
        assert_eq!(marked, [17 * 35 + 17, 20 * 35 + 17]);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn where_lines_are_not_published_only_the_official_network_counts() {
        let root = built("antofagasta");
        let out = root.join("out");
        assert_eq!(
            table(&out.join("antofagasta-places.csv"), OFFICIAL_NOTE),
            [
                "C,DOS,ENTRE,Aldea,7,0,7,official,450",
                "C,TRES,ARRIBA,Aldea,3,3,3,official,90",
                "C,NORTE,GEMELO,Aldea,2,2,2,official,180",
                "C,CINCO,LEJOS,Aldea,4,0,0,,",
                "C,CUATRO,BOCA,Aldea,1,0,0,,",
                "C,SUR,GEMELO,Aldea,6,0,0,,",
                "C,UNO,BAJO,Aldea,15,0,0,,",
            ]
        );
        assert!(!out.join("antofagasta-rural.csv").exists());
        let map = out.join("maps-antofagasta/c-bajo");
        assert!(map.join("blocks.u8").is_file());
        assert!(!map.join("lines.u8").exists());
        let meta = fs::read_to_string(map.join("meta.json")).unwrap();
        assert!(!meta.contains("channel_km2"));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_table_of_places_with_another_header_is_refused() {
        let path = std::env::temp_dir().join(format!("cauce-header-{}.tsv", std::process::id()));
        // Easting and northing swapped: the block would be read somewhere else.
        let swapped = "comuna\tlocality\tplace\tcategory\tpeople\tnorth_m\teast_m";
        fs::write(&path, format!("{swapped}\nC\tL\tP\tAldea\t3\t1\t2\n")).unwrap();
        let error = rows(&path, BLOCKS_HEADER).unwrap_err().to_string();
        assert!(
            error.contains(swapped) && error.contains("expected"),
            "{error}"
        );
        // A file with no header would lose its first row.
        fs::write(&path, "1\tC\tL\tP\tFundo\t10\n").unwrap();
        assert!(rows(&path, AREAS_HEADER).is_err());
        fs::write(&path, format!("{AREAS_HEADER}\n1\tC\tL\tP\tFundo\t10\n")).unwrap();
        assert_eq!(rows(&path, AREAS_HEADER).unwrap().len(), 1);
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn prepare_names_the_columns_the_build_expects() {
        let script = include_str!("../../../scripts/prepare.py");
        let towns = &script[script.find("def towns(region)").unwrap()..];
        for (table, header) in [("blocks.tsv", BLOCKS_HEADER), ("areas.tsv", AREAS_HEADER)] {
            let query = &towns[..towns.find(&format!("work / \"{table}\"")).unwrap()];
            let query = &query[query.rfind("census_table(").unwrap()..];
            // The names both queries share are in `names`, written once above them.
            let names = towns
                .split("names = \"")
                .nth(1)
                .unwrap()
                .lines()
                .next()
                .unwrap();
            let query = query.replace("{names}", names);
            let written: Vec<&str> = query
                .split(" AS ")
                .skip(1)
                .map(|rest| {
                    rest.split(|c: char| !c.is_alphanumeric() && c != '_')
                        .next()
                        .unwrap()
                })
                .filter(|name| !name.is_empty() && *name != "INTEGER")
                .collect();
            assert_eq!(written.join("\t"), header, "{table}");
        }
    }

    #[test]
    fn the_shortest_distance_matches_a_search_of_every_cell() {
        let frame = Frame {
            nx: 23,
            ny: 17,
            cell: 90.0,
            west: 1000.0,
            north: 5000.0,
        };
        // A fixed linear congruential sequence: the same cases on every run.
        let mut state = 1u64;
        let mut random = move || {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1);
            (state >> 33) as f64 / f64::from(1u32 << 31)
        };
        let mut found = 0;
        for _ in 0..2000 {
            let on: Vec<bool> = (0..frame.nx * frame.ny).map(|_| random() < 0.03).collect();
            // Also points outside the grid, close enough to reach into it.
            let point = (700.0 + random() * 2700.0, 3200.0 + random() * 2100.0);
            let radius = 50.0 + random() * 600.0;
            let brute = (0..on.len())
                .filter(|&k| on[k])
                .map(|k| {
                    let (e, n) = frame.centre(k);
                    (e - point.0).hypot(n - point.1)
                })
                .filter(|&d| d <= radius)
                .min_by(f64::total_cmp);
            assert_eq!(nearest(&frame, point, radius, |k| on[k]), brute);
            found += usize::from(brute.is_some());
        }
        assert!((500..1900).contains(&found), "{found} of 2000 reach a line");
    }
}
