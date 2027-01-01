// =============================================================================
// EH3D-ISOCAM - tests/safety.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! What must not be written: copper left joined, a hole read back with another size, a cutout that would not be cut, an outline that does not close, a board cut loose before its
//! cutouts, lines that are not moved with the job, a table higher than the safe height, a program with another origin and a build that fails in silence.

use eh3d_gerberviewer::scene::Bounds;
use eh3d_isocam::board::{drills_job, route_job};
use eh3d_isocam::config::Settings;
use eh3d_isocam::drill::{read_drills, write_drills, Hole};
use eh3d_isocam::gcode::{write, Job as GcodeJob};
use eh3d_isocam::hpgl::write_holes;
use eh3d_isocam::isolate::Pass;
use eh3d_isocam::lang::Lang;
use eh3d_isocam::machine::{check_program, Limits};
use eh3d_isocam::window::{Job, Status, Window};
use std::path::Path;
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
        .split([';', '\n'])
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

#[test]
fn a_file_that_is_there_is_written_over_only_with_replace() {
    let layer = file("replace.gtl", &gerber("0.4", &[&[(0.0, 0.0), (10.0, 0.0)]]));
    let nc = file("replace.nc", "kept\n");
    let (ok, _, err) = run(&["isolate", &layer, &nc]);
    assert!(!ok && err.contains("--replace"), "{err}");
    assert_eq!(std::fs::read_to_string(&nc).unwrap(), "kept\n");
    let (ok, _, err) = run(&["isolate", &layer, &nc, "--replace"]);
    assert!(ok, "{err}");
    assert!(std::fs::read_to_string(&nc).unwrap().contains("G21"));
}

#[test]
fn a_file_of_a_kind_that_is_not_written_is_refused() {
    let layer = file("kind.gtl", &gerber("0.4", &[&[(0.0, 0.0), (10.0, 0.0)]]));
    let svg = out("kind.svg");
    let (ok, _, err) = run(&["isolate", &layer, &svg]);
    assert!(!ok && err.contains("kind of file"), "{err}");
    assert!(!Path::new(&svg).exists());
    let drills = file("kind.drl", "M48\nMETRIC\nT01C0.8\n%\nT01\nX1.0Y1.0\nM30\n");
    let nc = out("kind_drills.nc");
    let (ok, _, err) = run(&["drills", &drills, &nc]);
    assert!(!ok && err.contains("kind of file"), "{err}");
    assert!(!Path::new(&nc).exists());
}

#[test]
fn the_window_asks_before_it_writes_over_a_file() {
    let layer = file("ask.gtl", &gerber("0.4", &[&[(1.0, 1.0), (10.0, 1.0)]]));
    let nc = file("ask.nc", "kept\n");
    let mut w = Window::new(Lang::En);
    assert!(w.open(Path::new(&layer)));
    w.run_job(Job::ExportPaths, Path::new(&nc));
    assert_eq!(std::fs::read_to_string(&nc).unwrap(), "kept\n");
    assert!(matches!(w.status, Status::Exists(_)), "{:?}", w.status);
    w.cancel_overwrite();
    assert!(!w.confirm_overwrite());
    assert_eq!(std::fs::read_to_string(&nc).unwrap(), "kept\n");
    w.run_job(Job::ExportPaths, Path::new(&nc));
    assert!(w.confirm_overwrite(), "{:?}", w.status);
    assert!(std::fs::read_to_string(&nc).unwrap().contains("G21"));
}

#[test]
fn the_window_says_that_a_plot_is_moved() {
    let layer = file("moved.gtl", &gerber("0.4", &[&[(0.0, 0.0), (10.0, 0.0)]]));
    let plot = out("moved.plt");
    let mut w = Window::new(Lang::En);
    assert!(w.open(Path::new(&layer)));
    assert!(w.export(Path::new(&plot)), "{:?}", w.status);
    assert!(
        w.notes.iter().any(|n| n.contains("are moved by")),
        "{:?}",
        w.notes
    );
}

fn square_board(from: f64) -> Bounds {
    Bounds {
        min_x: from,
        min_y: from,
        max_x: from + 20.0,
        max_y: from + 10.0,
    }
}

#[test]
fn the_shared_shift_of_the_plots_leaves_room_for_the_tool_and_the_alignment_holes() {
    let holes = vec![Hole {
        tool: 1,
        x_mm: 2.0,
        y_mm: 5.0,
        diameter_mm: 0.8,
    }];
    let job = drills_job(holes, &square_board(0.0), &Settings::default(), true, true).unwrap();
    assert!(!job.text.contains('-'), "{}", job.text);

    let mut s = Settings::default();
    s.set("route_tool_mm", "3").unwrap();
    s.set("tab_count", "0").unwrap();
    let outline = vec![vec![
        (0.0, 0.0),
        (20.0, 0.0),
        (20.0, 10.0),
        (0.0, 10.0),
        (0.0, 0.0),
    ]];
    let r = route_job(&outline, &square_board(0.0), &s, true).unwrap();
    assert!(!r.text.contains('-'), "{}", r.text);
}

#[test]
fn the_table_is_checked_where_a_plot_puts_the_holes() {
    let mut s = Settings::default();
    s.set("machine_x_mm", "100").unwrap();
    s.set("machine_y_mm", "100").unwrap();
    let holes = vec![Hole {
        tool: 1,
        x_mm: -25.0,
        y_mm: -25.0,
        diameter_mm: 0.8,
    }];
    let plot = drills_job(holes.clone(), &square_board(-30.0), &s, false, true).unwrap();
    assert_eq!(plot.outside_table, None);
    let file = drills_job(holes, &square_board(-30.0), &s, false, false).unwrap();
    assert!(file.outside_table.is_some());
}

#[test]
fn one_pen_is_not_two_drills() {
    let holes: Vec<Hole> = [0.8, 3.2]
        .iter()
        .enumerate()
        .map(|(i, &d)| Hole {
            tool: i as u8 + 1,
            x_mm: 10.0 * i as f64,
            y_mm: 5.0,
            diameter_mm: d,
        })
        .collect();
    let err = write_holes(&holes, &[(1, 2), (2, 2)]).unwrap_err();
    assert!(err.contains("share pen 2"), "{err}");
    assert!(write_holes(&holes, &[(1, 2), (2, 3)]).is_ok());
}

#[test]
fn the_tool_is_up_before_the_spindle_starts_again() {
    let pass = |x: f64, diameter_mm: f64| Pass {
        paths: vec![vec![(x, 0.0), (x + 5.0, 0.0), (x + 5.0, 5.0)]],
        diameter_mm,
        ..Pass::default()
    };
    let g = write(&[pass(0.0, 0.2), pass(10.0, 0.8)], &GcodeJob::default()).unwrap();
    assert!(g.contains("(first tool: 0.2 mm)"), "{g}");
    assert!(g.contains("M0\nG0 Z2\nM3 S24000\n"), "{g}");
}

#[test]
fn rings_are_counted_in_the_message() {
    let nc = out("rings.nc");
    let (ok, said, err) = run(&[
        "rubout-area",
        &nc,
        "--area",
        "0,0,10,10",
        "--rubout-style",
        "rings",
    ]);
    assert!(ok, "{err}");
    assert!(
        said.contains(" rings of ") && !said.starts_with("0 "),
        "{said}"
    );
}
