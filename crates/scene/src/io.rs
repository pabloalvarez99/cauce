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

/// A rain, a flow or a freezing level: a number of zero or more. A lost value is written `None` or as a
/// number such as -9999, and neither may pass for a measurement.
pub fn amount(text: &str, at: &str) -> Result<f64> {
    match text.parse::<f64>() {
        Ok(v) if v.is_finite() && v >= 0.0 => Ok(v),
        _ => Err(format!("{at}: `{text}` is not a number of zero or more").into()),
    }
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

/// An hourly table of rain, mm.
pub fn rain(path: &Path) -> Result<RainTable> {
    hourly(path, "precip_mm", amount)
}

/// Heights of the 0 °C isotherm, m. None is negative: -9999 is a lost value.
pub fn freezing_level(path: &Path) -> Result<RainTable> {
    hourly(path, "freezing_level_m", amount)
}

/// Water in the soil, m3 in each m3 of it, so from none to all.
pub fn soil_water(path: &Path) -> Result<RainTable> {
    hourly(path, "m3_m3", |text, at| match text.parse::<f64>() {
        Ok(v) if (0.0..=1.0).contains(&v) => Ok(v),
        _ => Err(format!("{at}: soil water is outside 0 to 1 (`{text}`)").into()),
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

/// Far more than any table of `scripts/prepare.py` holds, and small enough that
/// a wild figure in a file cannot exhaust the memory: a year of hours, and a
/// lattice of 16 by 16 degrees.
const MAX_HOURS: usize = 24 * 366;
const MAX_CELLS: i64 = 64 * 64;

/// Reads one figure, or says at `at` why it cannot be taken.
type Figure = fn(&str, &str) -> Result<f64>;

/// One row, checked: its cell in quarters of a degree, its hour and its value.
/// `at` is the file and the line.
fn row(line: &str, file: &str, number: usize, figure: Figure) -> Result<((i64, i64), usize, f64)> {
    let at = format!("{file}: line {number}");
    let cells: Vec<&str> = line.split(',').collect();
    let [lat, lon, elevation, hour, value] = cells[..] else {
        return Err(format!("{at}: wrong number of columns").into());
    };
    let parse = |name: &str, cell: &str| {
        cell.parse::<f64>()
            .map_err(|_| format!("{at}: {name} `{cell}` is not a number"))
    };
    let (lat, lon) = (parse("latitude", lat)?, parse("longitude", lon)?);
    // Not used, but a row with anything else there is not a row of this table.
    let elevation = parse("elevation", elevation)?;
    let hour = parse("hour", hour)?;
    // A NaN is in no range.
    if !(-90.0..=90.0).contains(&lat) {
        return Err(format!("{at}: latitude {lat} is out of range").into());
    }
    if !(-180.0..=180.0).contains(&lon) {
        return Err(format!("{at}: longitude {lon} is out of range").into());
    }
    if !elevation.is_finite() {
        return Err(format!("{at}: elevation {elevation} is not finite").into());
    }
    if !(0.0..MAX_HOURS as f64).contains(&hour) || hour.fract() != 0.0 {
        return Err(format!(
            "{at}: hour {hour} is not a whole number from 0 to {}",
            MAX_HOURS - 1
        )
        .into());
    }
    let value = figure(value, &format!("{file}: hour {hour}: line {number}"))?;
    // The service answers with its own grid point; snap to 0.25 degrees.
    let key = ((lat * 4.0).round() as i64, (lon * 4.0).round() as i64);
    Ok((key, hour as usize, value))
}

/// `column` names the figures and `figure` reads them.
fn hourly(path: &Path, column: &str, figure: Figure) -> Result<RainTable> {
    let text = String::from_utf8(read(path)?)?;
    let file = path.display().to_string();
    let mut rows = Vec::new();
    // South, north, west and east of the rows so far.
    let mut ends: Option<[i64; 4]> = None;
    let mut hours = 0;
    let header = format!("lat,lon,elevation_m,hour,{column}");
    // The header is the first line of the file.
    for (number, line) in (2..).zip(body(path, &text, &header)?) {
        let (key, hour, value) = row(line, &file, number, figure)?;
        let [south, north, west, east] = ends.unwrap_or([key.0, key.0, key.1, key.1]);
        let next = [
            south.min(key.0),
            north.max(key.0),
            west.min(key.1),
            east.max(key.1),
        ];
        if (next[1] - next[0] + 1) * (next[3] - next[2] + 1) > MAX_CELLS {
            return Err(
                format!("{file}: line {number}: the grid passes {MAX_CELLS} points").into(),
            );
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
            return Err(format!("{file}: line {number}: this point has hour {hour} twice").into());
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lost_value_is_refused_and_its_line_named() {
        let path = std::env::temp_dir().join(format!("cauce-rain-{}.csv", std::process::id()));
        let table = |value: &str| {
            let text = format!(
                "lat,lon,elevation_m,hour,precip_mm\n-27,-70,5,0,1.5\n-27,-70,5,1,{value}\n"
            );
            fs::write(&path, text).unwrap();
            rain(&path)
        };
        assert_eq!(table("0").unwrap().mm, [[1.5, 0.0]]);
        assert_eq!(table("-0.0").unwrap().mm, [[1.5, 0.0]]);
        for value in ["-9999", "-0.1", "None", "", "NaN", "inf"] {
            let error = table(value).err().expect(value).to_string();
            let want = format!("line 3: `{value}` is not a number of zero or more");
            assert!(error.ends_with(&want), "{error}");
        }
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn an_elevation_that_is_not_a_number_is_refused_and_its_line_named() {
        let path = std::env::temp_dir().join(format!("cauce-height-{}.csv", std::process::id()));
        let table = |elevation: &str| {
            let text = format!("lat,lon,elevation_m,hour,precip_mm\n-27,-70,{elevation},0,1.5\n");
            fs::write(&path, text).unwrap();
            rain(&path)
        };
        // Ground below the sea is ground all the same.
        assert_eq!(table("-12.5").unwrap().mm, [[1.5]]);
        for elevation in ["None", "", "high"] {
            let error = table(elevation).err().expect(elevation).to_string();
            let want = format!("line 2: elevation `{elevation}` is not a number");
            assert!(error.ends_with(&want), "{error}");
        }
        fs::remove_file(path).unwrap();
    }
}
