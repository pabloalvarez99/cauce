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
    hourly(path, |mm| (mm < 0.0).then_some("rain is negative"))
}

/// An hourly table of anything else, such as freezing levels or soil water.
pub fn table(path: &Path) -> Result<RainTable> {
    hourly(path, |_| None)
}

/// `refused` says why a finite figure cannot be taken, if it cannot.
fn hourly(path: &Path, refused: fn(f64) -> Option<&'static str>) -> Result<RainTable> {
    let text = String::from_utf8(read(path)?)?;
    let mut rows = Vec::new();
    for line in text.lines().skip(1) {
        let v: Vec<f64> = line
            .split(',')
            .map(str::parse)
            .collect::<std::result::Result<_, _>>()?;
        let [lat, lon, _elevation, hour, mm] = v[..] else {
            return Err("rain.csv: wrong number of columns".into());
        };
        let why = if mm.is_finite() {
            refused(mm)
        } else {
            Some("value is not finite")
        };
        if let Some(why) = why {
            return Err(format!("{}: hour {hour}: {why} ({mm})", path.display()).into());
        }
        // The service answers with its own grid point; snap to 0.25 degrees.
        let key = ((lat * 4.0).round() as i64, (lon * 4.0).round() as i64);
        rows.push((key, hour as usize, mm));
    }
    let span = |f: fn(&(i64, i64)) -> i64| {
        let low = rows.iter().map(|r| f(&r.0)).min().unwrap_or(0);
        let high = rows.iter().map(|r| f(&r.0)).max().unwrap_or(0);
        (low, (high - low) as usize + 1)
    };
    let (south, nrows) = span(|k| k.0);
    let (west, cols) = span(|k| k.1);
    let hours = rows.iter().map(|r| r.1).max().ok_or("rain.csv: empty")? + 1;
    let mut mm = vec![vec![f64::NAN; hours]; nrows * cols];
    for (key, hour, value) in rows {
        mm[(key.0 - south) as usize * cols + (key.1 - west) as usize][hour] = value;
    }
    if mm.iter().flatten().any(|v| v.is_nan()) {
        return Err("rain.csv: the lattice has holes".into());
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
