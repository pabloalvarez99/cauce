//! The committed scene must stay consistent with what the contract promises.

use std::fs;
use std::path::PathBuf;

const EVENTS: [&str; 2] = ["atacama-2015-chanaral", "licanten-2023"];

fn file(event: &str, name: &str) -> Vec<u8> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../data/events")
        .join(event);
    fs::read(dir.join(name)).unwrap()
}

#[test]
fn grids_agree_with_each_other() {
    EVENTS.into_iter().for_each(check_grids);
}

fn check_grids(event: &str) {
    let cells = 500 * 300;
    assert!(cells <= 150_000);
    let (terrain, bed, observed) = (
        file(event, "terrain.u16"),
        file(event, "bed.f32"),
        file(event, "observed.u8"),
    );
    assert_eq!(
        (terrain.len(), bed.len(), observed.len()),
        (2 * cells, 4 * cells, cells)
    );
    let json = String::from_utf8(file(event, "scene.json")).unwrap();
    let offset: f64 = json
        .split("\"offset_m\": ")
        .nth(1)
        .and_then(|s| s.split(',').next())
        .unwrap()
        .parse()
        .unwrap();
    for (t, b) in terrain
        .as_chunks::<2>()
        .0
        .iter()
        .zip(bed.as_chunks::<4>().0)
    {
        let height = offset + f64::from(u16::from_le_bytes(*t)) * 0.1;
        assert!((height - f64::from(f32::from_le_bytes(*b))).abs() < 1e-3);
    }
    assert!(observed.iter().all(|&v| v == 0 || v == 1 || v == 255));
    assert_eq!(file(event, "height.u16").len(), 2 * cells);
}

/// Total inflow of a scene at its highest, m3/s.
fn peak_inflow(json: &str) -> f64 {
    let mut total: Vec<f64> = Vec::new();
    for series in json.split("\"series\":[").skip(1) {
        let series = series.split(']').next().unwrap();
        for (i, point) in series.split("\"m3_s\":").skip(1).enumerate() {
            let q: f64 = point.split('}').next().unwrap().parse().unwrap();
            if i == total.len() {
                total.push(0.0);
            }
            total[i] += q;
        }
    }
    total.into_iter().fold(0.0, f64::max)
}

/// The untuned Licantén test must keep saying how far short it falls.
#[test]
fn licanten_peaks_are_what_the_texts_say() {
    let read = |name| String::from_utf8(file("licanten-2023", name)).unwrap();
    let (untuned, gauged) = (read("scene.json"), read("scene-gauged.json"));
    let (short, recorded) = (peak_inflow(&untuned), peak_inflow(&gauged));
    assert!((recorded - 5300.0).abs() < 1.0, "{recorded}");
    assert!(untuned.contains(&format!("{short:.0} m3/s")), "{short}");
    assert!(short < 0.25 * recorded);
    // Only the river is scaled: the rain on the terrain is the untuned one.
    let rain = |j: &str| {
        j.split("\"inflows\"")
            .next()
            .unwrap()
            .split("\"rain\"")
            .nth(1)
            .unwrap()
            .to_owned()
    };
    assert_eq!(rain(&untuned), rain(&gauged));
}

const REGIONS: [&str; 3] = ["atacama", "antofagasta", "coquimbo"];

/// Places known to sit on the large rivers of their region must come out that
/// way, and the block totals must add up to what the census map holds.
#[test]
fn town_tables_match_known_places() {
    let known: [(&str, u32, &[&str]); 3] = [
        (
            "atacama",
            270_103,
            &[
                "CHAÑARAL",
                "DIEGO DE ALMAGRO",
                "EL SALADO",
                "COPIAPÓ",
                "VALLENAR",
            ],
        ),
        ("antofagasta", 606_180, &[]),
        ("coquimbo", 696_722, &["LA SERENA", "OVALLE"]),
    ];
    for (region, total, on_rivers) in known {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join(format!("../../data/towns/{region}-places.csv"));
        let csv = fs::read_to_string(path).unwrap();
        let rows: Vec<Vec<&str>> = csv
            .lines()
            .skip(1)
            .map(|l| l.split(',').collect())
            .collect();
        let people = |r: &[&str], i: usize| r[i].parse::<u32>().unwrap();
        assert_eq!(rows.iter().map(|r| people(r, 4)).sum::<u32>(), total);
        assert!(
            rows.iter()
                .all(|r| { people(r, 5) <= people(r, 6) && people(r, 6) <= people(r, 4) })
        );
        // A place with no line of either layer has nobody counted near one.
        assert!(rows.iter().all(|r| r[7].is_empty() == (people(r, 6) == 0)));
        // Antofagasta publishes no computed lines and nothing measured from them.
        if region == "antofagasta" {
            assert!(!csv.contains("largest_catchment") && !csv.contains(",computed,"));
            assert!(rows.iter().all(|r| ["", "official"].contains(&r[7])));
        }
        for name in on_rivers {
            let row = rows.iter().find(|r| r[2] == *name).unwrap();
            assert!(row[9].parse::<f64>().unwrap() > 1000.0, "{name}: {row:?}");
            assert_eq!(row[10], "no", "{name}: {row:?}");
        }
    }
}

/// Each of these files may be downloaded and opened on its own.
#[test]
fn every_town_row_says_it_is_not_a_hazard_level() {
    let files = REGIONS
        .iter()
        .flat_map(|r| [format!("{r}-places.csv"), format!("{r}-rural.csv")])
        .filter(|f| f != "antofagasta-rural.csv");
    for file in files {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/towns");
        let csv = fs::read_to_string(path.join(&file)).unwrap();
        let mut lines = csv.lines();
        assert!(lines.next().unwrap().ends_with(",read_this"), "{file}");
        assert!(
            lines.all(|l| l.contains("no es nivel de peligro") && l.contains("not a hazard level")),
            "{file}"
        );
    }
}

/// The counts of the Copiapó footprint are the ones DATA.md states.
#[test]
fn copiapo_footprint_is_the_documented_one() {
    let dir =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/events/atacama-2015-copiapo");
    let seen = fs::read(dir.join("observed.u8")).unwrap();
    let count = |v: u8| seen.iter().filter(|&&m| m == v).count();
    assert_eq!((count(1), count(0), count(255)), (5_173, 69_108, 75_719));
    assert_eq!(
        fs::read(dir.join("height.u16")).unwrap().len(),
        2 * seen.len()
    );
}

/// Every place is compared with the official network, and the counts add up.
#[test]
fn every_place_says_how_many_official_watercourses_were_found() {
    let towns = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/towns");
    for (prefix, region) in [
        ("", "atacama"),
        ("antofagasta-", "antofagasta"),
        ("coquimbo-", "coquimbo"),
    ] {
        let read = |name: String| fs::read_to_string(towns.join(name)).unwrap();
        let all = read(format!("{prefix}channel-all.csv"));
        let places = read(format!("{region}-places.csv"));
        assert_eq!(all.lines().count(), places.lines().count(), "{region}");
        for line in all.lines().skip(1) {
            let row: Vec<_> = line.split(',').collect();
            let n = |i: usize| row[i].parse::<u32>().unwrap();
            assert_eq!(n(3), n(4) + n(5), "{line}");
        }
    }
}

/// Each town map has the size it says, and its blocks sit where the table says
/// they sit: with a drainage line close by, or without one.
#[test]
fn town_maps_agree_with_the_table() {
    let towns = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/towns");
    // The three tables, one after the other; their header lines match no map.
    let table: String = REGIONS
        .iter()
        .map(|r| fs::read_to_string(towns.join(format!("{r}-places.csv"))).unwrap())
        .collect();
    let text = |meta: &str, key: &str| {
        let rest = meta.split(&format!("\"{key}\": ")).nth(1).unwrap();
        rest.split(['\n', ','])
            .next()
            .unwrap()
            .trim_matches('"')
            .to_owned()
    };
    let mut maps = 0;
    let dirs = ["maps", "maps-antofagasta", "maps-coquimbo"];
    for dir in dirs
        .iter()
        .flat_map(|d| fs::read_dir(towns.join(d)).unwrap())
    {
        let dir = dir.unwrap().path();
        let meta = fs::read_to_string(dir.join("meta.json")).unwrap();
        let nx: usize = text(&meta, "nx").parse().unwrap();
        let ny: usize = text(&meta, "ny").parse().unwrap();
        let read = |name: &str| fs::read(dir.join(name)).unwrap();
        let blocks = read("blocks.u8");
        // Every place shows the official network.
        let official = read("official.u8");
        assert!(
            official.len() == nx * ny && official.iter().all(|&v| v <= 1),
            "{dir:?}"
        );
        assert!(nx <= 200 && ny <= 200, "{dir:?}");
        assert_eq!(
            (read("terrain.u16").len(), blocks.len()),
            (2 * nx * ny, nx * ny),
            "{dir:?}"
        );
        // The lines of both layers; Antofagasta has only the official one.
        let mut near = official.clone();
        if dir.parent().unwrap().ends_with("maps-antofagasta") {
            assert!(!dir.join("lines.u8").exists(), "{dir:?}");
        } else {
            let lines = read("lines.u8");
            assert_eq!(lines.len(), nx * ny, "{dir:?}");
            near.iter_mut().zip(lines).for_each(|(a, b)| *a |= b);
        }
        // Distance in cells from the closest block to the closest line cell.
        let cells = |v: &[u8]| -> Vec<(f64, f64)> {
            (0..v.len())
                .filter(|&k| v[k] == 1)
                .map(|k| ((k % nx) as f64, (k / nx) as f64))
                .collect()
        };
        let line = cells(&near);
        let closest = cells(&blocks)
            .iter()
            .flat_map(|b| line.iter().map(move |l| (b.0 - l.0).hypot(b.1 - l.1)))
            .fold(f64::MAX, f64::min);
        let row: Vec<_> = table
            .lines()
            .map(|l| l.split(',').collect::<Vec<_>>())
            .find(|r| {
                r[0] == text(&meta, "comuna")
                    && r[1] == text(&meta, "locality")
                    && r[2] == text(&meta, "place")
            })
            .unwrap();
        // 500 m is 5.6 cells; a block point is up to 0.7 cells from its cell centre.
        if row[6] == "0" {
            assert!(closest > 4.8, "{dir:?}: {closest}");
        } else {
            assert!(closest < 6.3, "{dir:?}: {closest}");
        }
        maps += 1;
    }
    assert_eq!(maps, table.lines().count() - REGIONS.len());
}

/// A phone number without its official source and date is not published.
#[test]
fn every_emergency_number_has_an_official_source_and_a_date() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/emergency.csv");
    let csv = fs::read_to_string(path).unwrap();
    let mut lines = csv.lines();
    assert_eq!(lines.next(), Some("number,name,source_url,consulted"));
    let mut numbers = Vec::new();
    for line in lines {
        let row: Vec<_> = line.split(',').collect();
        assert_eq!(row.len(), 4, "{line}");
        let host = row[2].strip_prefix("https://").unwrap();
        let host = host.split('/').next().unwrap();
        assert!(
            host.ends_with(".cl") && !row[1].is_empty() && row[3].len() == 10,
            "{line}"
        );
        numbers.push(row[0]);
    }
    assert!(["131", "132", "133"].iter().all(|n| numbers.contains(n)));
}

/// Hours from past floods may be read only inside the story of each flood: next
/// to a list of towns they would suggest there is always a day to leave.
#[test]
fn past_arrival_times_stay_out_of_the_town_documents() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let read = |name: &str| fs::read_to_string(root.join(name)).unwrap();
    let story = read("WARNING_TIME.md");
    assert_eq!(
        story
            .matches("Así fue esa vez. La próxima puede haber mucho menos tiempo")
            .count(),
        2
    );
    for name in [
        "README.md",
        "QUEBRADAS.md",
        "TOWNS.md",
        "data/towns/atacama-places.csv",
    ] {
        let text = read(name);
        for hours in [
            "24 to 28",
            "24 a 28",
            "about 50",
            "about 52",
            "unas 52",
            "Hours after",
        ] {
            assert!(!text.contains(hours), "{name}: {hours}");
        }
    }
    for number in ["**131**", "**132**", "**133**", "consultados el 29-12-2026"] {
        assert!(read("QUEBRADAS.md").contains(number), "{number}");
    }
}

/// No place may be said to have no watercourse near when the official network
/// has one within 500 m of it.
#[test]
fn no_place_is_told_none_where_the_official_map_has_one() {
    let towns = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/towns");
    let mut checked = 0;
    for (prefix, region) in [
        ("", "atacama"),
        ("antofagasta-", "antofagasta"),
        ("coquimbo-", "coquimbo"),
    ] {
        let read = |name: String| fs::read_to_string(towns.join(name)).unwrap();
        let places = read(format!("{region}-places.csv"));
        let head: Vec<_> = places.lines().next().unwrap().split(',').collect();
        let at = |name: &str| head.iter().position(|&h| h == name).unwrap();
        let (within, line) = (at("people_within_500_m"), at("nearest_line"));
        for seen in read(format!("{prefix}channel-all.csv")).lines().skip(1) {
            let seen: Vec<_> = seen.split(',').collect();
            let row: Vec<_> = places
                .lines()
                .map(|l| l.split(',').collect::<Vec<_>>())
                .find(|r| r[..3] == seen[..3])
                .unwrap();
            if seen[3] != "0" {
                assert!(row[within] != "0" && !row[line].is_empty(), "{row:?}");
            }
            checked += 1;
        }
    }
    assert_eq!(checked, 151);
}
