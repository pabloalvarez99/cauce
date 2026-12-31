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

/// A rain or a flow: a number of zero or more. A lost value is written `None` or as a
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

pub fn rain(path: &Path) -> Result<RainTable> {
    let text = String::from_utf8(read(path)?)?;
    let mut rows = Vec::new();
    for (n, line) in text.lines().enumerate().skip(1) {
        let at = format!("{}: line {}", path.display(), n + 1);
        let v: Vec<&str> = line.split(',').collect();
        let [lat, lon, elevation, hour, value] = v[..] else {
            return Err(format!("{at}: wrong number of columns").into());
        };
        let (lat, lon, hour): (f64, f64, f64) = (lat.parse()?, lon.parse()?, hour.parse()?);
        // Not used, but a row with anything else there is not a row of this table.
        if elevation.parse::<f64>().is_err() {
            return Err(format!("{at}: elevation `{elevation}` is not a number").into());
        }
        // Rain, freezing level and soil water: none is negative.
        let mm = amount(value, &at)?;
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
