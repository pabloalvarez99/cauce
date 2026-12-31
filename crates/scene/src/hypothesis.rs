//! The test fixed in HYPOTHESIS.md: a winter runoff coefficient against the
//! desert one and against a method with no rain, on a basin not looked at before.

use std::path::Path;

use cauce_basin::{Grid, closed_basins, drain};

use crate::io::{self, Result};
use crate::licanten::ATACAMA_COEFFICIENT;
use crate::{CLOSED_CELLS, CLOSED_DEPTH_M, DT, Frame, SPEEDS, route_rain, travel_times};

const WINTER_COEFFICIENT: f64 = 0.36;
const BASIN: Frame = Frame {
    nx: 1734,
    ny: 1308,
    cell: 90.0,
    west: 150_030.0,
    north: 5_960_070.0,
};
/// The gauge (36.65 S, 72.45 W), looked for this close, m.
const GAUGE: (f64, f64) = (191_577.0, 5_938_406.0);
const GAUGE_RADIUS_M: f64 = 1500.0;
/// CAMELS-CL catchment areas, km2.
const AREA_MATAQUITO: f64 = 5686.0;
const AREA_ITATA: f64 = 4510.0;

pub(crate) struct Flood {
    day: String,
    peak: f64,
    before: Option<f64>,
}

pub(crate) fn floods(path: &Path) -> Result<Vec<Flood>> {
    let text = String::from_utf8(io::read(path)?)?;
    (2..)
        .zip(io::body(
            path,
            &text,
            "date,peak_m3_s,six_days_before_m3_s",
        )?)
        .map(|(n, line)| {
            let mut cells = line.split(',');
            let day = cells.next().ok_or("no date")?.to_owned();
            let at = format!("{}: {day}: line {n}", path.display());
            let peak = io::amount(cells.next().ok_or("no peak")?, &at)?;
            let before = match cells.next().ok_or("three columns expected")? {
                "" => None,
                v => Some(io::amount(v, &at)?),
            };
            Ok(Flood { day, peak, before })
        })
        .collect()
}

fn median(mut values: Vec<f64>) -> f64 {
    values.sort_by(f64::total_cmp);
    let n = values.len();
    (values[(n - 1) / 2] + values[n / 2]) / 2.0
}

pub fn run(work: &Path) -> Result<()> {
    let n = BASIN.nx * BASIN.ny;
    let dem = Grid::new(
        BASIN.nx,
        BASIN.ny,
        io::f32s(&work.join("basin_dem.bin"), n)?,
    );
    let mut outlet: Vec<bool> = dem.data.iter().map(|&z| z <= 0.0).collect();
    let spilled = drain(&dem, &outlet);
    for k in closed_basins(&dem, &spilled, CLOSED_DEPTH_M, CLOSED_CELLS) {
        outlet[k] = true;
    }
    let flow = drain(&dem, &outlet);
    let upstream = flow.accumulate(&vec![1.0; n]);
    let gauge = (0..n)
        .filter(|&k| {
            let (e, north) = BASIN.centre(k);
            (e - GAUGE.0).hypot(north - GAUGE.1) <= GAUGE_RADIUS_M
        })
        .max_by(|&a, &b| upstream[a].total_cmp(&upstream[b]))
        .ok_or("gauge outside the grid")?;
    let travel = travel_times(&BASIN, &flow, &upstream, gauge, SPEEDS);
    println!(
        "area above the gauge {:.0} km2 (CAMELS-CL: {AREA_ITATA:.0})",
        upstream[gauge] * BASIN.cell * BASIN.cell / 1e6
    );

    let unit = median(
        floods(&work.join("mataquito_floods.csv"))?
            .iter()
            .map(|f| f.peak / AREA_MATAQUITO)
            .collect(),
    );
    let simple = unit * AREA_ITATA;
    let names = ["0.161", "0.36", "no rain"];
    let mut errors = [const { Vec::new() }; 3];
    println!("day | measured | 0.161 | 0.36 | no rain | needs coefficient");
    for Flood { day, peak, before } in floods(&work.join("floods.csv"))? {
        let Some(before) = before else {
            println!("{day}: skipped, no flow six days before");
            continue;
        };
        let rain = io::rain(&work.join(format!("rain_{day}.csv")))?;
        let hours = rain.mm[0].len();
        // All precipitation is rain: a freezing level above every cell.
        let q = route_rain(&BASIN, &dem, &travel, &rain, hours, |_, _| 1.0e6)
            .gross
            .discharge();
        let per_day = (86_400.0 / DT) as usize;
        let all = q
            .chunks_exact(per_day)
            .map(|d| d.iter().sum::<f64>() / per_day as f64)
            .fold(0.0, f64::max);
        let predicted = [
            all * ATACAMA_COEFFICIENT + before,
            all * WINTER_COEFFICIENT + before,
            simple,
        ];
        for (error, p) in errors.iter_mut().zip(predicted) {
            error.push((p / peak).ln().abs());
        }
        println!(
            "{day} | {peak:.0} | {:.0} | {:.0} | {:.0} | {:.2}",
            predicted[0],
            predicted[1],
            predicted[2],
            (peak - before) / all
        );
    }
    let medians: Vec<f64> = errors.into_iter().map(median).collect();
    for (name, m) in names.iter().zip(&medians) {
        println!(
            "{name}: median |ln(predicted/measured)| {m:.3}, a factor of {:.2}",
            m.exp()
        );
    }
    let accepted = medians[1] < medians[0] && medians[1] < medians[2];
    println!("0.36 {}", if accepted { "ACCEPTED" } else { "REJECTED" });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lost_flood_flow_is_refused_and_its_line_named() {
        let path = std::env::temp_dir().join(format!("cauce-floods-{}.csv", std::process::id()));
        let read = |row: String| {
            let head = "date,peak_m3_s,six_days_before_m3_s";
            let text = format!("{head}\n2001-01-07,90,3\n{row}\n");
            std::fs::write(&path, text).unwrap();
            floods(&path)
        };
        // An empty "before" is a gauge with no record that day, and stays so.
        let good = read("2002-01-07,80,".into()).unwrap();
        assert_eq!((good[1].peak, good[1].before), (80.0, None));
        for value in ["-9999", "-0.1", "NaN", "inf"] {
            for row in [
                format!("2002-01-07,{value},3"),
                format!("2002-01-07,80,{value}"),
            ] {
                let error = read(row).err().expect(value).to_string();
                let want = format!("line 3: `{value}` is not a number of zero or more");
                assert!(error.ends_with(&want), "{error}");
            }
        }
        std::fs::remove_file(path).unwrap();
    }
}
