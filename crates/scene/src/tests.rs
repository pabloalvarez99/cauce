//! Files cut short or with holes, no rain, snow, flat ground and steps.

use std::path::PathBuf;

use cauce_basin::{Drainage, Grid, drain};

use super::*;

fn file(name: &str, content: &[u8]) -> PathBuf {
    let path = std::env::temp_dir().join(format!("cauce-scene-{name}-{}", std::process::id()));
    fs::write(&path, content).unwrap();
    path
}

#[test]
fn a_grid_file_cut_short_or_too_long_is_refused() {
    for (name, len, good) in [("short", 7, false), ("long", 9, false), ("ok", 8, true)] {
        let path = file(name, &vec![0; len]);
        assert_eq!(io::f32s(&path, 2).is_ok(), good, "f32 {len}");
        assert_eq!(io::u16s(&path, 4).is_ok(), good, "u16 {len}");
        fs::remove_file(path).unwrap();
    }
}

fn read_as(
    name: &str,
    column: &str,
    rows: &str,
    reader: fn(&std::path::Path) -> Result<io::RainTable>,
) -> Result<io::RainTable> {
    let text = format!("lat,lon,elevation_m,hour,{column}\n{rows}");
    let path = file(name, text.as_bytes());
    let table = reader(&path);
    fs::remove_file(path).unwrap();
    table
}

fn table(name: &str, rows: &str) -> Result<io::RainTable> {
    read_as(name, "precip_mm", rows, io::rain)
}

#[test]
fn neither_soil_water_nor_a_freezing_level_can_be_negative() {
    let rows = "-27,-70,0,0,-0.2\n";
    let why = read_as("soil", "m3_m3", rows, io::soil_water)
        .err()
        .unwrap()
        .to_string();
    assert!(why.contains("outside 0 to 1"), "{why}");
    let over = read_as("over", "m3_m3", "-27,-70,0,0,1.2\n", io::soil_water);
    let why = over.err().unwrap().to_string();
    assert!(why.contains("outside 0 to 1"), "{why}");
    let full = read_as("full", "m3_m3", "-27,-70,0,0,1\n", io::soil_water).unwrap();
    assert_eq!(full.mm, [[1.0]]);
    let under = read_as("level", "freezing_level_m", rows, io::freezing_level);
    let why = under.err().unwrap().to_string();
    assert!(why.contains("`-0.2` is not a number"), "{why}");
    let row = "-27,-70,0,0,4200\n";
    let level = read_as("high", "freezing_level_m", row, io::freezing_level).unwrap();
    assert_eq!(level.mm, [[4200.0]]);
}

#[test]
fn a_table_with_another_first_line_is_refused_and_says_what_it_expected() {
    type Read = fn(&std::path::Path) -> Result<()>;
    let readers: [(&str, &str, Read); 5] = [
        ("h-rain", "lat,lon,elevation_m,hour,precip_mm", |p| {
            io::rain(p).map(drop)
        }),
        (
            "h-level",
            "lat,lon,elevation_m,hour,freezing_level_m",
            |p| io::freezing_level(p).map(drop),
        ),
        ("h-soil", "lat,lon,elevation_m,hour,m3_m3", |p| {
            io::soil_water(p).map(drop)
        }),
        ("h-daily", "date,m3_s", |p| {
            crate::causes::daily(p).map(drop)
        }),
        ("h-floods", "date,peak_m3_s,six_days_before_m3_s", |p| {
            crate::hypothesis::floods(p).map(drop)
        }),
    ];
    for (name, header, read) in readers {
        let path = file(name, b"lon,lat,elevation_m,hour,mm\n-70,-27,0,0,1\n");
        let why = read(&path).unwrap_err().to_string();
        fs::remove_file(&path).unwrap();
        assert!(
            why.contains(&format!("cauce-scene-{name}-")) && why.contains(header),
            "{name}: {why}"
        );
    }
}

#[test]
fn a_discharge_that_cannot_be_stops_with_the_file_and_the_day() {
    let daily: fn(&std::path::Path) -> Result<()> = |p| crate::causes::daily(p).map(drop);
    let floods: fn(&std::path::Path) -> Result<()> = |p| crate::hypothesis::floods(p).map(drop);
    for (name, text, read) in [
        ("q-negative", "date,m3_s\n2023-06-23,-1\n", daily),
        ("q-nan", "date,m3_s\n2023-06-23,NaN\n", daily),
        (
            "q-peak",
            "date,peak_m3_s,six_days_before_m3_s\n2023-06-23,-1,2\n",
            floods,
        ),
        (
            "q-before",
            "date,peak_m3_s,six_days_before_m3_s\n2023-06-23,9,inf\n",
            floods,
        ),
    ] {
        let path = file(name, text.as_bytes());
        let why = read(&path).err().map(|e| e.to_string());
        fs::remove_file(&path).unwrap();
        let why = why.unwrap_or_else(|| panic!("{name} was accepted"));
        assert!(
            why.contains(&format!("cauce-scene-{name}-")) && why.contains("2023-06-23"),
            "{name}: {why}"
        );
    }
}

#[test]
fn a_rain_table_with_an_hour_or_a_column_missing_is_refused() {
    let whole = "-27,-70,0,0,1\n-27,-70,0,1,2\n-27,-69.75,0,0,3\n-27,-69.75,0,1,4\n";
    assert_eq!(table("whole", whole).unwrap().mm, [[1.0, 2.0], [3.0, 4.0]]);
    for (name, rows) in [
        ("hole", "-27,-70,0,0,1\n-27,-70,0,2,2\n"),
        ("columns", "-27,-70,0,0\n"),
        ("blank", "-27,-70,0,0,\n"),
        ("empty", ""),
    ] {
        assert!(table(name, rows).is_err(), "{name}");
    }
}

#[test]
fn negative_or_infinite_rain_stops_with_the_file_and_the_hour() {
    for (name, value) in [("negative", "-0.1"), ("infinite", "inf"), ("nan", "NaN")] {
        let rows = format!("-27,-70,0,0,1\n-27,-70,0,1,{value}\n");
        let why = table(name, &rows)
            .err()
            .unwrap_or_else(|| panic!("{name} was accepted"))
            .to_string();
        assert!(
            why.contains(&format!("cauce-scene-{name}-")) && why.contains("hour 1:"),
            "{why}"
        );
    }
}

#[test]
fn a_row_that_cannot_be_placed_is_refused_with_the_file_the_row_and_the_reason() {
    // Each is the second row of the file, after a good one for the hour before.
    for (name, row, reason) in [
        ("hour-nan", "-27,-70,0,NaN,1", "hour"),
        ("hour-under", "-27,-70,0,-1,1", "hour"),
        ("hour-part", "-27,-70,0,1.5,1", "hour"),
        ("hour-huge", "-27,-70,0,1e15,1", "hour"),
        ("lat-nan", "NaN,-70,0,1,1", "latitude"),
        ("lat-huge", "1e18,-70,0,1,1", "latitude"),
        ("lon-inf", "-27,inf,0,1,1", "longitude"),
        ("lon-out", "-27,-181,0,1,1", "longitude"),
        ("height-nan", "-27,-70,NaN,1,1", "elevation"),
        ("twice", "-27,-70,0,0,2", "twice"),
        ("same-cell", "-27.01,-70,0,0,1", "twice"),
        ("far", "40,100,0,1,1", "grid"),
        ("letters", "-27,-70,0,one,1", "number"),
        ("short", "-27,-70,0,1", "columns"),
    ] {
        let why = table(name, &format!("-27,-70,0,0,1\n{row}\n"))
            .err()
            .unwrap_or_else(|| panic!("{name} was accepted"))
            .to_string();
        assert!(
            why.contains(&format!("cauce-scene-{name}-"))
                && why.contains(": line 3")
                && why.contains(reason),
            "{name}: {why}"
        );
    }
}

#[test]
fn a_table_holds_the_hours_of_a_leap_year_and_no_more() {
    let rows: String = (0..8784).map(|h| format!("-27,-70,0,{h},1\n")).collect();
    assert_eq!(table("year", &rows).unwrap().mm[0].len(), 8784);
    let why = table("over-year", &format!("{rows}-27,-70,0,8784,1\n"))
        .err()
        .unwrap()
        .to_string();
    assert!(why.contains("from 0 to 8783"), "{why}");
}

#[test]
fn a_table_holds_64_by_64_points_in_their_places_and_no_more() {
    let grid = |rows: u32, cols: u32| -> String {
        (0..rows)
            .flat_map(|i| (0..cols).map(move |j| (i, j)))
            .map(|(i, j)| {
                let lat = -30.0 + f64::from(i) * 0.25;
                let lon = -75.0 + f64::from(j) * 0.25;
                format!("{lat},{lon},0,0,{}\n", i * 100 + j)
            })
            .collect()
    };
    let full = table("grid", &grid(64, 64)).unwrap();
    let l = &full.lattice;
    assert_eq!((l.south, l.west, l.rows, l.cols), (-30.0, -75.0, 64, 64));
    assert_eq!(full.mm[2 * 64 + 3], [203.0]);
    for (name, rows, cols) in [("wide", 64, 65), ("tall", 65, 64)] {
        let why = table(name, &grid(rows, cols)).err().unwrap().to_string();
        assert!(why.contains("passes 4096 points"), "{why}");
    }
}

#[test]
fn a_run_without_its_files_stops_and_names_the_first_one() {
    let none = std::env::temp_dir().join(format!("cauce-scene-none-{}", std::process::id()));
    for run in [
        crate::causes::run(&none),
        crate::licanten::build(&none, &none),
    ] {
        let why = run.unwrap_err().to_string();
        assert!(why.contains("basin_dem.bin"), "{why}");
    }
}

#[test]
#[should_panic(expected = "index out of bounds")]
fn an_hour_past_the_table_is_not_read_as_dry() {
    let t = table("past", "-27,-70,0,0,1\n").unwrap();
    t.at(&t.lattice.weights(-70.0, -27.0), 1);
}

/// Cells of 90 m in the basin's zone.
fn frame(nx: usize, ny: usize) -> Frame {
    Frame {
        nx,
        ny,
        cell: 90.0,
        west: 400_000.0,
        north: 7_080_000.0,
    }
}

/// Cells in a line, each draining to the one before it.
fn line(bed: &[f64]) -> (Grid<f64>, Drainage) {
    let n = bed.len();
    let dem = Grid::new(n, 1, bed.to_vec());
    let flow = Drainage {
        filled: dem.clone(),
        down: (0..n).map(|k| k.checked_sub(1).map(|d| d as u32)).collect(),
        order: (0..n as u32).rev().collect(),
    };
    (dem, flow)
}

/// Liquid, fallen and arrived m3 of three hours of `mm` on three cells at 1000 m.
/// The last cell does not drain to the outlet.
fn routed(name: &str, mm: f64, freezing_level: f64) -> (f64, f64, f64) {
    // A fourth, dry hour lets the last water arrive inside the record.
    let rows: String = (0..3)
        .map(|h| format!("-26.5,-70,0,{h},{mm}\n"))
        .chain(["-26.5,-70,0,3,0\n".to_owned()])
        .collect();
    let rain = table(name, &rows).unwrap();
    let dem = Grid::filled(3, 1, 1000.0);
    let travel = [Some(0.0), Some(900.0), None];
    let r = route_rain(&frame(3, 1), &dem, &travel, &rain, 4, |_, _| freezing_level);
    (r.liquid, r.fallen, r.gross.volume.iter().sum())
}

#[test]
fn what_arrives_is_the_rain_on_the_cells_that_drain() {
    // 10 mm an hour, three hours, two cells of 8100 m2.
    let (liquid, fallen, arrived) = routed("wet", 10.0, 1.0e6);
    for got in [liquid, fallen, arrived] {
        assert!((got - 486.0).abs() < 1e-9, "{liquid} {fallen} {arrived}");
    }
}

#[test]
fn snow_falls_but_does_not_run_and_no_rain_sends_nothing() {
    let (liquid, fallen, arrived) = routed("snow", 10.0, 0.0);
    assert!((fallen - 486.0).abs() < 1e-9, "{fallen}");
    assert_eq!((liquid, arrived), (0.0, 0.0));
    assert_eq!(routed("none", 0.0, 1.0e6), (0.0, 0.0, 0.0));
}

#[test]
fn water_is_faster_in_the_channel_and_only_cells_above_the_entry_have_a_time() {
    // The channel starts at 1 km2, 124 cells of 90 m.
    let (_, flow) = line(&[0.0, 1.0, 2.0, 3.0]);
    let f = frame(4, 1);
    let upstream = [200.0, 200.0, 10.0, 10.0];
    let t = travel_times(&f, &flow, &upstream, 0, (0.3, 3.0));
    assert_eq!(t, [Some(0.0), Some(30.0), Some(330.0), Some(630.0)]);
    let from_2 = travel_times(&f, &flow, &upstream, 2, (0.3, 3.0));
    assert_eq!(from_2[..3], [None, None, Some(0.0)]);
}

#[test]
fn height_above_the_river_is_zero_on_it_and_on_flat_ground() {
    let (dem, flow) = line(&[5.0, 7.0, 12.0, 20.0]);
    let upstream = [200.0, 200.0, 10.0, 1.0];
    assert_eq!(
        above_drainage(&frame(4, 1), &dem, &flow, &upstream),
        [0.0, 0.0, 5.0, 13.0]
    );
    let flat = Grid::filled(4, 4, 3.0);
    let flow = drain(&flat, &[false; 16]);
    let up = flow.accumulate(&[1.0; 16]);
    assert_eq!(above_drainage(&frame(4, 4), &flat, &flow, &up), [0.0; 16]);
}

#[test]
fn flat_ground_is_not_steep_and_both_sides_of_a_step_are() {
    let f = frame(5, 1);
    assert_eq!(steep_cells(&f, &[8.0; 5]), [false; 5]);
    // 15 degrees over 90 m is 24.1 m.
    assert_eq!(
        steep_cells(&f, &[0.0, 0.0, 25.0, 25.0, 49.0]),
        [false, true, true, false, false]
    );
}

#[test]
fn terrain_below_the_sea_survives_the_round_trip() {
    let out = std::env::temp_dir().join(format!("cauce-scene-terrain-{}", std::process::id()));
    let bed = [-12.34, 0.0, 0.06, 4321.0];
    let (offset, scale) = write_terrain(&out, &bed).unwrap();
    let back = io::u16s(&out.join("terrain.u16"), 4).unwrap();
    fs::remove_dir_all(out).unwrap();
    for (&z, &v) in bed.iter().zip(&back) {
        assert!(
            (offset + f64::from(v) * scale - z).abs() <= 0.051,
            "{z} {v}"
        );
    }
}
