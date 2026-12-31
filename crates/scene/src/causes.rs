//! Why the untuned Licantén peak falls short: one suspected cause at a time.
//! An investigation; nothing here changes what any scene contains.

use std::collections::HashMap;
use std::path::Path;

use cauce_basin::route::Hydrograph;
use cauce_basin::utm_south_to_lonlat;

use crate::io::{self, RainTable, Result};
use crate::licanten::{ATACAMA_COEFFICIENT, BASIN, Catchment, HOURS, catchment};
use crate::{DT, SPEEDS, route_rain, travel_times};

const RECORDED: f64 = 5300.0;
const PAST: [&str; 8] = [
    "2000-07-01",
    "2002-08-25",
    "2002-08-07",
    "2006-07-12",
    "2001-08-30",
    "2005-06-30",
    "2008-06-05",
    "2001-07-19",
];
/// Snowmelt bound, an assumption made generous on purpose: this much water a
/// day from every cell between these heights, during the three storm days.
const MELT_MM_DAY: f64 = 30.0;
const MELT_BAND: (f64, f64) = (1500.0, 3000.0);
const MELT_HOURS: (usize, usize) = (24, 96);

/// Peak discharge at the gauge if all liquid precipitation ran off, m3/s.
fn peak(q: &[f64]) -> f64 {
    q.iter().copied().fold(0.0, f64::max)
}

/// Basin mean of a table summed (or sampled at `hour`) over the given points.
fn basin_mean(
    points: &[[(usize, f64); 4]],
    table: &RainTable,
    hours: std::ops::Range<usize>,
) -> f64 {
    let total: f64 = points
        .iter()
        .map(|near| hours.clone().map(|h| table.at(near, h)).sum::<f64>())
        .sum();
    total / points.len() as f64
}

pub(crate) fn daily(path: &Path) -> Result<HashMap<String, f64>> {
    let text = String::from_utf8(io::read(path)?)?;
    (2..)
        .zip(io::body(path, &text, "date,m3_s")?)
        .map(|(n, line)| {
            let (day, value) = line.split_once(',').ok_or("two columns expected")?;
            let at = format!("{}: {day}: line {n}", path.display());
            Ok((day.to_owned(), io::amount(value, &at)?))
        })
        .collect()
}

/// The value `days` records before `day`.
fn days_before(day: &str, days: u32, series: &HashMap<String, f64>) -> Option<f64> {
    let mut all: Vec<&String> = series.keys().collect();
    all.sort();
    let at = all.iter().position(|d| *d == day)?;
    all.get(at.checked_sub(days as usize)?).map(|d| series[*d])
}

pub fn run(work: &Path) -> Result<()> {
    let Catchment {
        dem,
        flow,
        upstream,
        gauge,
        ..
    } = catchment(work)?;
    let travel = travel_times(&BASIN, &flow, &upstream, gauge, SPEEDS);
    let cells: Vec<usize> = (0..travel.len()).filter(|&k| travel[k].is_some()).collect();
    let area = cells.len() as f64 * BASIN.cell * BASIN.cell;
    let rain = io::rain(&work.join("rain.csv"))?;
    let forecast = io::freezing_level(&work.join("freezing.csv"))?;
    // Every 20th cell is enough for a basin mean.
    let points: Vec<_> = cells
        .iter()
        .step_by(20)
        .map(|&k| {
            let (e, north) = BASIN.centre(k);
            let (lon, lat) = utm_south_to_lonlat(e, north, 19);
            rain.lattice.weights(lon, lat)
        })
        .collect();

    println!("== baseline: {:.0} km2 above the gauge", area / 1e6);
    let routed = route_rain(&BASIN, &dem, &travel, &rain, HOURS, |near, h| {
        forecast.at(near, h)
    });
    let base = peak(&routed.gross.discharge());
    let report = |name: &str, all: f64| {
        println!(
            "{name:<44} peak {:>5.0} m3/s at 0.161 | {all:>5.0} if all ran off | needs coefficient {:.2}",
            all * ATACAMA_COEFFICIENT,
            RECORDED / all
        );
    };
    report("forecast freezing level (as published)", base);

    println!("== rain: ERA5 against gauges, 20-27 June");
    println!(
        "basin mean {:.0} mm (CIGIDEN from gauges, 21-26 June: 320 mm)",
        basin_mean(&points, &rain, 0..HOURS)
    );
    let hourly = (0..HOURS)
        .map(|h| basin_mean(&points, &rain, h..h + 1))
        .fold(0.0, f64::max);
    println!("highest basin-mean hour {hourly:.1} mm (CIGIDEN: 12 mm)");
    println!("== snow line and snowmelt");
    let at_3000 = route_rain(&BASIN, &dem, &travel, &rain, HOURS, |_, _| 3000.0);
    report(
        "freezing level 3000 m (CIGIDEN)",
        peak(&at_3000.gross.discharge()),
    );
    let no_snow = route_rain(&BASIN, &dem, &travel, &rain, HOURS, |_, _| 1.0e6);
    report("no snow at all", peak(&no_snow.gross.discharge()));
    let mut melted = Hydrograph::new(DT, HOURS * (3600.0 / DT) as usize);
    let per_step = MELT_MM_DAY / 86_400.0 * 1e-3 * BASIN.cell * BASIN.cell * DT;
    let mut band = 0;
    for &k in &cells {
        if (MELT_BAND.0..MELT_BAND.1).contains(&dem.data[k]) {
            band += 1;
            let t = travel[k].unwrap_or(0.0);
            for step in MELT_HOURS.0 * 6..MELT_HOURS.1 * 6 {
                melted.add(step as f64 * DT, t, per_step);
            }
        }
    }
    let both: Vec<f64> = no_snow
        .gross
        .discharge()
        .iter()
        .zip(melted.discharge())
        .map(|(a, b)| a + b)
        .collect();
    println!(
        "{:.0} % of the basin lies at {:.0}-{:.0} m",
        100.0 * f64::from(band) / cells.len() as f64,
        MELT_BAND.0,
        MELT_BAND.1
    );
    report("no snow, plus 30 mm/day of melt there", peak(&both));

    println!("== travel time (hillslope, channel m/s)");
    for speeds in [
        (0.1, 1.0),
        (0.3, 1.0),
        (0.3, 2.0),
        SPEEDS,
        (1.0, 3.0),
        (1.0, 5.0),
    ] {
        let travel = travel_times(&BASIN, &flow, &upstream, gauge, speeds);
        let q = route_rain(&BASIN, &dem, &travel, &rain, HOURS, |near, h| {
            forecast.at(near, h)
        });
        report(
            &format!("speeds {} and {}", speeds.0, speeds.1),
            peak(&q.gross.discharge()),
        );
    }

    println!("== soil before the storm");
    let before = io::rain(&work.join("before.csv"))?;
    let hours = before.mm[0].len();
    println!(
        "rain 1 May to 19 June, basin mean: {:.0} mm; last 14 days: {:.0} mm",
        basin_mean(&points, &before, 0..hours),
        basin_mean(&points, &before, hours - 14 * 24..hours)
    );
    for depth in ["0_to_7", "7_to_28", "28_to_100"] {
        let soil = io::soil_water(&work.join(format!("soil_{depth}cm.csv")))?;
        println!(
            "ERA5 soil water {depth} cm, m3/m3: 1 May {:.2}, 19 June {:.2}",
            basin_mean(&points, &soil, 0..1),
            basin_mean(&points, &soil, hours - 1..hours)
        );
    }

    println!("== earlier floods at the same gauge (daily means, all precipitation as rain)");
    let discharge = daily(&work.join("discharge.csv"))?;
    for day in PAST {
        let table = io::rain(&work.join(format!("past_{day}.csv")))?;
        let hours = table.mm[0].len();
        let q = route_rain(&BASIN, &dem, &travel, &table, hours, |_, _| 1.0e6)
            .gross
            .discharge();
        let per_day = (86_400.0 / DT) as usize;
        let all = q
            .chunks_exact(per_day)
            .map(|d| d.iter().sum::<f64>() / per_day as f64)
            .fold(0.0, f64::max);
        let observed = *discharge.get(day).ok_or("no discharge that day")?;
        let base = days_before(day, 6, &discharge).ok_or("no discharge before")?;
        println!(
            "{day}: rain {:>3.0} mm | gauge {observed:>5.0} m3/s ({base:>4.0} six days before) | computed at 0.161 {:>5.0} | needs coefficient {:.2}",
            basin_mean(&points, &table, 0..hours),
            all * ATACAMA_COEFFICIENT,
            (observed - base) / all
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lost_discharge_is_refused_and_its_line_named() {
        let path = std::env::temp_dir().join(format!("cauce-flow-{}.csv", std::process::id()));
        let read = |value: &str| {
            let text = format!("date,m3_s\n2001-01-01,12.5\n2001-01-02,{value}\n");
            std::fs::write(&path, text).unwrap();
            daily(&path)
        };
        assert_eq!(read("0").unwrap()["2001-01-02"], 0.0);
        for value in ["-9999", "-0.1", "NaN", "inf", "NA", ""] {
            let error = read(value).expect_err(value).to_string();
            let want = format!("line 3: `{value}` is not a number of zero or more");
            assert!(error.ends_with(&want), "{error}");
        }
        std::fs::remove_file(path).unwrap();
    }
}
