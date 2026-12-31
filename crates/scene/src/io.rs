//! The raw files written by `scripts/prepare.py`.

use std::fs;
use std::path::Path;

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

pub fn read(path: &Path) -> Result<Vec<u8>> {
    fs::read(path).map_err(|e| format!("{}: {e}", path.display()).into())
}

pub fn f32s(path: &Path, cells: usize) -> Result<Vec<f64>> {
    let bytes = read(path)?;
    if bytes.len() != cells * 4 {
        return Err(format!("{}: unexpected size", path.display()).into());
    }
    Ok(bytes
        .as_chunks::<4>()
        .0
        .iter()
        .map(|b| f64::from(f32::from_le_bytes(*b)))
        .collect())
}

pub fn u16s(path: &Path, cells: usize) -> Result<Vec<u16>> {
    let bytes = read(path)?;
    if bytes.len() != cells * 2 {
        return Err(format!("{}: unexpected size", path.display()).into());
    }
    Ok(bytes
        .as_chunks::<2>()
        .0
        .iter()
        .map(|b| u16::from_le_bytes(*b))
        .collect())
}

/// Hourly precipitation at the points of a lattice.
pub struct RainTable {
    pub lattice: cauce_rain::Lattice,
    /// `mm[point][hour]`, point = row * cols + col with row 0 in the south.
    pub mm: Vec<Vec<f64>>,
}

impl RainTable {
    /// The value in `hour` with the given point weights.
    ///
    /// # Panics
    /// Past the end of the series: a silent 0 would read as no rain, or as a
    /// freezing level at sea level.
    pub fn at(&self, near: &[(usize, f64); 4], hour: usize) -> f64 {
        near.iter().map(|&(p, w)| w * self.mm[p][hour]).sum()
    }
}

/// An hourly table of rain, mm. A negative figure is not a dry hour: it stops
/// the program.
pub fn rain(path: &Path) -> Result<RainTable> {
    hourly(path, "precip_mm", |mm| {
        (mm < 0.0).then_some("rain is negative")
    })
}

/// Heights of the 0 °C isotherm, m. Very cold air can put it below sea level.
pub fn freezing_level(path: &Path) -> Result<RainTable> {
    hourly(path, "freezing_level_m", |_| None)
}

/// Water in the soil, m3 in each m3 of it, so from none to all.
pub fn soil_water(path: &Path) -> Result<RainTable> {
    hourly(path, "m3_m3", |v| {
        (!(0.0..=1.0).contains(&v)).then_some("soil water is outside 0 to 1")
    })
}

/// The lines under the first one, which has to be `header`: columns are taken
/// by their place, so another order would be read as other figures.
pub fn body<'a>(path: &Path, text: &'a str, header: &str) -> Result<std::str::Lines<'a>> {
    let mut lines = text.lines();
    let first = lines.next().unwrap_or("");
    if first != header {
        return Err(format!(
            "{}: the first line is `{first}`, expected `{header}`",
            path.display()
        )
        .into());
    }
    Ok(lines)
}

/// A river's flow in m3/s as written for `day`: a finite figure, not under zero.
pub fn discharge(path: &Path, day: &str, cell: &str) -> Result<f64> {
    match cell.parse::<f64>() {
        Ok(q) if q.is_finite() && q >= 0.0 => Ok(q),
        _ => Err(format!("{}: {day}: `{cell}` is not a discharge", path.display()).into()),
    }
}

/// Far more than any table of `scripts/prepare.py` holds, and small enough that
/// a wild figure in a file cannot exhaust the memory: a year of hours, and a
/// lattice of 16 by 16 degrees.
const MAX_HOURS: usize = 24 * 366;
const MAX_CELLS: i64 = 64 * 64;

/// One row, checked: its cell in quarters of a degree, its hour and its value.
fn row(
    line: &str,
    refused: fn(f64) -> Option<&'static str>,
) -> std::result::Result<((i64, i64), usize, f64), String> {
    let v: Vec<f64> = line
        .split(',')
        .map(|cell| {
            cell.parse()
                .map_err(|_| format!("`{cell}` is not a number"))
        })
        .collect::<std::result::Result<_, _>>()?;
    let [lat, lon, elevation, hour, value] = v[..] else {
        return Err("wrong number of columns".into());
    };
    // A NaN is in no range.
    if !(-90.0..=90.0).contains(&lat) {
        return Err(format!("latitude {lat} is out of range"));
    }
    if !(-180.0..=180.0).contains(&lon) {
        return Err(format!("longitude {lon} is out of range"));
    }
    if !elevation.is_finite() {
        return Err(format!("elevation {elevation} is not finite"));
    }
    if !(0.0..MAX_HOURS as f64).contains(&hour) || hour.fract() != 0.0 {
        return Err(format!(
            "hour {hour} is not a whole number from 0 to {}",
            MAX_HOURS - 1
        ));
    }
    let why = if value.is_finite() {
        refused(value)
    } else {
        Some("value is not finite")
    };
    if let Some(why) = why {
        return Err(format!("hour {hour}: {why} ({value})"));
    }
    // The service answers with its own grid point; snap to 0.25 degrees.
    let key = ((lat * 4.0).round() as i64, (lon * 4.0).round() as i64);
    Ok((key, hour as usize, value))
}

/// `column` names the figures; `refused` says why a finite one cannot be taken,
/// if it cannot.
fn hourly(
    path: &Path,
    column: &str,
    refused: fn(f64) -> Option<&'static str>,
) -> Result<RainTable> {
    let text = String::from_utf8(read(path)?)?;
    let file = path.display();
    let mut rows = Vec::new();
    // South, north, west and east of the rows so far.
    let mut ends: Option<[i64; 4]> = None;
    let mut hours = 0;
    let header = format!("lat,lon,elevation_m,hour,{column}");
    // The header is the first row of the file.
    for (number, line) in (2..).zip(body(path, &text, &header)?) {
        let at = |why: String| format!("{file}: row {number}: {why}");
        let (key, hour, value) = row(line, refused).map_err(at)?;
        let [south, north, west, east] = ends.unwrap_or([key.0, key.0, key.1, key.1]);
        let next = [
            south.min(key.0),
            north.max(key.0),
            west.min(key.1),
            east.max(key.1),
        ];
        if (next[1] - next[0] + 1) * (next[3] - next[2] + 1) > MAX_CELLS {
            return Err(at(format!("the grid passes {MAX_CELLS} points")).into());
        }
        ends = Some(next);
        hours = hours.max(hour + 1);
        rows.push((number, key, hour, value));
    }
    let [south, north, west, east] = ends.ok_or_else(|| format!("{file}: empty"))?;
    let (nrows, cols) = ((north - south + 1) as usize, (east - west + 1) as usize);
    let mut mm = vec![vec![f64::NAN; hours]; nrows * cols];
    for (number, key, hour, value) in rows {
        let cell = &mut mm[(key.0 - south) as usize * cols + (key.1 - west) as usize][hour];
        if !cell.is_nan() {
            return Err(format!("{file}: row {number}: this point has hour {hour} twice").into());
        }
        *cell = value;
    }
    if mm.iter().flatten().any(|v| v.is_nan()) {
        return Err(format!("{file}: the lattice has holes").into());
    }
    Ok(RainTable {
        lattice: cauce_rain::Lattice {
            south: south as f64 / 4.0,
            west: west as f64 / 4.0,
            step: 0.25,
            rows: nrows,
            cols,
        },
        mm,
    })
}
