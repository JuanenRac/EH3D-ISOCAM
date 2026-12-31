// =============================================================================
// EH3D-ISOCAM - tests/safety.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! What must not be written: copper left joined, a hole read back with another size, a cutout that would not be cut, an outline that does not close, a board cut loose before its
//! cutouts, lines that are not moved with the job, a table higher than the safe height, a program with another origin and a build that fails in silence.

use eh3d_isocam::config::Settings;
use eh3d_isocam::drill::{read_drills, write_drills, Hole};
use eh3d_isocam::machine::{check_program, Limits};
use std::process::Command;

fn run(args: &[&str]) -> (bool, String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_eh3d-isocam"))
        .args(args)
        .output()
        .expect("the program starts");
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

/// A file of this run in a folder of its own.
fn file(name: &str, text: &str) -> String {
    let dir = format!(
        "{}/safety-{}",
        env!("CARGO_TARGET_TMPDIR"),
        std::process::id()
    );
    std::fs::create_dir_all(&dir).unwrap();
    let path = format!("{dir}/{name}");
    std::fs::write(&path, text).unwrap();
    path
}

fn out(name: &str) -> String {
    let path = file(name, "");
    std::fs::remove_file(&path).unwrap();
    path
}

/// A Gerber layer of outlines in millimetres, one closed or open run for each list of points (in mm).
fn gerber(width: &str, runs: &[&[(f64, f64)]]) -> String {
    let mut text = format!("%FSLAX24Y24*%\n%MOMM*%\n%ADD10C,{width}*%\nD10*\nG01*\n");
    for run in runs {
        for (i, (x, y)) in run.iter().enumerate() {
            let d = if i == 0 { "D02" } else { "D01" };
            text.push_str(&format!(
                "X{}Y{}{d}*\n",
                (x * 10_000.0).round() as i64,
                (y * 10_000.0).round() as i64
            ));
        }
    }
    text.push_str("M02*\n");
    text
}

const BOARD: &[(f64, f64)] = &[
    (0.0, 0.0),
    (40.0, 0.0),
    (40.0, 30.0),
    (0.0, 30.0),
    (0.0, 0.0),
];

#[test]
fn voronoi_paths_that_leave_two_tracks_joined_are_not_written() {
    let layer = file(
        "two_tracks.gtl",
        &gerber(
            "0.4",
            &[&[(0.0, 0.0), (20.0, 0.0)], &[(0.0, 1.0), (20.0, 1.0)]],
        ),
    );
    let cfg = file("voronoi.cfg", "voronoi = yes\nvoronoi_max_gap_mm = 1\n");
    let nc = out("voronoi.nc");
    let (ok, _, err) = run(&["isolate", &layer, &nc, "--config", &cfg]);
    assert!(!ok, "{err}");
    assert!(err.contains("stay joined"), "{err}");
    assert!(!std::path::Path::new(&nc).exists());
    let (ok, _, err) = run(&["isolate", &layer, &nc, "--config", &cfg, "--force"]);
    assert!(ok, "{err}");
}

#[test]
fn a_large_hole_written_in_inches_is_read_back_with_its_size() {
    let holes: Vec<Hole> = [5.0, 5.08, 6.0, 6.4]
        .iter()
        .enumerate()
        .map(|(i, &d)| Hole {
            tool: i as u8 + 1,
            x_mm: 10.0 * i as f64,
            y_mm: 5.0,
            diameter_mm: d,
        })
        .collect();
    let back = read_drills(&write_drills(&holes).unwrap()).unwrap();
    for (a, b) in holes.iter().zip(&back.holes) {
        assert!(
            (a.diameter_mm - b.diameter_mm).abs() < 0.01,
            "{} came back as {}",
            a.diameter_mm,
            b.diameter_mm
        );
    }
}

#[test]
fn a_cutout_narrower_than_the_tool_stops_the_route() {
    let slot: &[(f64, f64)] = &[
        (10.0, 10.0),
        (20.0, 10.0),
        (20.0, 11.5),
        (10.0, 11.5),
        (10.0, 10.0),
    ];
    let outline = file("slot.gko", &gerber("0.1", &[BOARD, slot]));
    let nc = out("slot.ncd");
    let (ok, _, err) = run(&["route", &outline, &nc, "--route-tool-mm", "2"]);
    assert!(!ok, "{err}");
    assert!(err.contains("narrower than the routing tool"), "{err}");
    assert!(!std::path::Path::new(&nc).exists());
}

#[test]
fn an_outline_that_does_not_close_is_not_routed() {
    let open: &[(f64, f64)] = &[
        (0.0, 0.0),
        (40.0, 0.0),
        (40.0, 30.0),
        (0.0, 30.0),
        (0.0, 2.0),
    ];
    let inner: &[(f64, f64)] = &[
        (10.0, 10.0),
        (20.0, 10.0),
        (20.0, 20.0),
        (10.0, 20.0),
        (10.0, 10.0),
    ];
    let outline = file("open.gko", &gerber("0.1", &[open, inner]));
    let nc = out("open.ncd");
    let (ok, _, err) = run(&["route", &outline, &nc]);
    assert!(!ok, "{err}");
    assert!(err.contains("does not close from"), "{err}");
}

#[test]
fn the_cutouts_are_routed_before_the_outside_of_the_board() {
    // the cutout is far from where the tool starts, so the nearest path first would cut the outside first
    let cutout: &[(f64, f64)] = &[
        (25.0, 15.0),
        (35.0, 15.0),
        (35.0, 25.0),
        (25.0, 25.0),
        (25.0, 15.0),
    ];
    let outline = file("order.gko", &gerber("0.1", &[BOARD, cutout]));
    let plot = out("order.plt");
    let (ok, _, err) = run(&["route", &outline, &plot]);
    assert!(ok, "{err}");
    let text = std::fs::read_to_string(&plot).unwrap();
    // the outside goes beyond 35 mm (1400 units) in X; nothing does before the cutout is done
    let xs: Vec<i64> = text
        .split(|c: char| c == ';' || c == '\n')
        .filter_map(|l| l.trim().strip_prefix("PD").or(l.trim().strip_prefix("PA")))
        .filter_map(|l| l.split(',').next()?.trim().parse().ok())
        .collect();
    let (min, max) = (
        *xs.iter().min().expect("moves in the plot"),
        *xs.iter().max().unwrap(),
    );
    assert!(
        xs[0] > min + (max - min) / 2 && xs[0] < max - 80,
        "the plot starts on the outside of the board: {} of {min}..{max}",
        xs[0]
    );
}

#[test]
fn the_board_is_held_by_bridges_unless_they_are_taken_off() {
    assert!(Settings::default().tab_count > 0);
}

#[test]
fn rubout_area_is_refused_when_the_job_is_moved() {
    let nc = out("rubout.nc");
    let (ok, _, err) = run(&[
        "rubout-area",
        &nc,
        "--area",
        "0,0,10,10",
        "--offset-x-mm",
        "5",
    ]);
    assert!(!ok, "{err}");
    assert!(err.contains("rubout-area does not move"), "{err}");
}

#[test]
fn a_height_map_higher_than_the_safe_height_stops_the_program() {
    let map = file(
        "high.map",
        "levelling 1\ngrid -5 -5 45 45 2 2\n0 0\n0 1.5\n",
    );
    let layer = file(
        "one_track.gtl",
        &gerber("0.4", &[&[(0.0, 0.0), (10.0, 0.0)]]),
    );
    let cfg = file(
        "high.cfg",
        &format!("heightmap_file = {map}\nheightmap_max_range_mm = 5\nsafe_z_mm = 1\n"),
    );
    let nc = out("high.nc");
    let (ok, _, err) = run(&["isolate", &layer, &nc, "--config", &cfg]);
    assert!(!ok, "{err}");
    assert!(err.contains("the height map goes up to"), "{err}");
}

#[test]
fn a_program_that_changes_its_origin_is_not_judged_to_fit() {
    let limits = Limits {
        table_mm: Some((100.0, 60.0)),
        ..Limits::default()
    };
    for code in ["G55", "G59", "G92.1"] {
        let program = format!("G21\nG90\n{code}\nG0 X10 Y10\nM2\n");
        assert!(check_program(&program, &limits).is_err(), "{code}");
    }
    assert!(check_program("G21\nG90\nG54\nG0 X10 Y10\nM2\n", &limits).is_ok());
}

#[cfg(windows)]
#[test]
fn a_build_that_fails_ends_with_an_error() {
    let script =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/build.bat")).unwrap();
    assert!(script.contains("cargo build --release"));
    let copy = file(
        "failing_build.bat",
        &script.replace("cargo build --release", "cmd /c exit 101"),
    );
    let status = Command::new("cmd")
        .args(["/d", "/c", &copy])
        .env("NOPAUSE", "1")
        .env("PRETTY_RUN", "1")
        .status()
        .unwrap();
    assert!(!status.success());
}
