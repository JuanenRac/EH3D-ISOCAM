// =============================================================================
// EH3D-ISOCAM - tests/offset.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! Where the work goes on the table: `offset_x_mm` and `offset_y_mm` move every output (the paths of the copper, the holes and the cut round the board) by the same amount, after the
//! scale and the reference points. Nothing here has run on a machine.

use eh3d_bungard_formats::hpgl as plotter;
use eh3d_isocam::config::Settings;
use eh3d_isocam::drill::read_drills;
use eh3d_isocam::lang::Lang;
use eh3d_isocam::toolpath::{trace, Kind};
use eh3d_isocam::transform::Axis;
use eh3d_isocam::window::Window;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The flag that lets a command write over what an earlier run of the tests left.
fn again<S: AsRef<str>>(args: &[S]) -> Option<&'static str> {
    args.first()
        .map(AsRef::as_ref)
        .filter(|c| {
            [
                "isolate",
                "drills",
                "route",
                "mask",
                "silk",
                "rubout-area",
                "preview",
            ]
            .contains(c)
        })
        .map(|_| "--replace")
}

const BIN: &str = env!("CARGO_BIN_EXE_eh3d-isocam");

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// A folder of its own for one test, empty.
fn dir(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("eh3d_isocam_offset_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn run(args: &[&str]) -> (bool, String, String) {
    let out = Command::new(BIN)
        .args(args)
        .args(again(args))
        .current_dir(root())
        .output()
        .expect("the program runs");
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

/// The box of the cutting moves of a program: (min X, min Y, max X, max Y).
fn cut_box(program: &str) -> (f64, f64, f64, f64) {
    let t = trace(program);
    t.strokes
        .iter()
        .filter(|s| s.kind == Kind::Cut)
        .flat_map(|s| s.points.iter())
        .fold((f64::MAX, f64::MAX, f64::MIN, f64::MIN), |b, p| {
            (b.0.min(p.0), b.1.min(p.1), b.2.max(p.0), b.3.max(p.1))
        })
}

fn same(a: f64, b: f64) -> bool {
    (a - b).abs() < 0.005
}

/// Equal to the step of a drill file (a mil) or of a plot (a fortieth of a millimetre).
fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 0.06
}

fn write(path: &Path, extra: &[&str], cmd: &[&str]) -> String {
    let mut args: Vec<&str> = cmd.to_vec();
    args.push(path.to_str().unwrap());
    args.extend_from_slice(extra);
    let (ok, out, err) = run(&args);
    assert!(ok, "{out}{err}");
    std::fs::read_to_string(path).unwrap()
}

#[test]
fn the_settings_of_the_offset_are_read_written_and_limited() {
    let s = Settings::default();
    assert_eq!((s.offset_x_mm, s.offset_y_mm), (0.0, 0.0));
    let text = s.to_text();
    for line in ["offset_x_mm = 0\n", "offset_y_mm = 0\n"] {
        assert!(text.contains(line), "{line:?} is not in\n{text}");
    }
    let example = std::fs::read_to_string(root().join("examples").join("isocam.cfg")).unwrap();
    assert!(example.contains("offset_x_mm = 0") && example.contains("offset_y_mm = 0"));
    let mut s = Settings::default();
    s.set("offset_x_mm", "120.5").unwrap();
    s.set("offset_y_mm", "-30").unwrap();
    s.validate().unwrap();
    assert_eq!(Settings::parse(&s.to_text()).unwrap(), s);
    for (text, part) in [
        ("offset_x_mm = 20000\n", "offset_x_mm"),
        ("offset_y_mm = -20000\n", "offset_y_mm"),
        ("offset_x_mm = abc\n", "offset_x_mm"),
    ] {
        let e = Settings::parse(text)
            .and_then(|s| s.validate().map(|_| s))
            .unwrap_err();
        assert!(e.contains(part), "{text:?}: {e}");
    }
}

#[test]
fn the_paths_of_the_copper_move_by_the_offset_and_by_nothing_else() {
    let d = dir("copper");
    let base = write(&d.join("a.nc"), &[], &["isolate", "examples/sample.gtl"]);
    let moved = write(
        &d.join("b.nc"),
        &["--offset-x-mm", "100", "--offset-y-mm", "-2.5"],
        &["isolate", "examples/sample.gtl"],
    );
    let (a, b) = (cut_box(&base), cut_box(&moved));
    assert!(
        same(b.0 - a.0, 100.0) && same(b.2 - a.2, 100.0),
        "{a:?} {b:?}"
    );
    assert!(
        same(b.1 - a.1, -2.5) && same(b.3 - a.3, -2.5),
        "{a:?} {b:?}"
    );
    // the same number of moves: the offset changes where, not what
    assert_eq!(trace(&base).strokes.len(), trace(&moved).strokes.len());
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn the_holes_move_by_the_offset() {
    let d = dir("holes");
    let input = d.join("in.drl");
    std::fs::write(
        &input,
        "M48\nMETRIC\nT1C0.8\n%\nT1\nX10.0Y20.0\nX30.5Y5.25\nM30\n",
    )
    .unwrap();
    let hole_box = |extra: &[&str]| {
        let out = d.join(format!("out{}.ncd", extra.len()));
        let mut args = vec!["drills", input.to_str().unwrap()];
        args.push(out.to_str().unwrap());
        args.extend_from_slice(extra);
        let (ok, o, e) = run(&args);
        assert!(ok, "{o}{e}");
        let read = read_drills(&std::fs::read_to_string(&out).unwrap()).unwrap();
        let mut h: Vec<(f64, f64)> = read.holes.iter().map(|h| (h.x_mm, h.y_mm)).collect();
        h.sort_by(|a, b| a.partial_cmp(b).unwrap());
        h
    };
    let base = hole_box(&[]);
    let moved = hole_box(&["--offset-x-mm", "50", "--offset-y-mm", "7"]);
    assert_eq!(base.len(), 2);
    for (a, b) in base.iter().zip(&moved) {
        assert!(
            close(b.0 - a.0, 50.0) && close(b.1 - a.1, 7.0),
            "{a:?} {b:?}"
        );
    }
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn the_cut_round_the_board_moves_by_the_offset() {
    let d = dir("route");
    let outline = d.join("o.gko");
    std::fs::write(&outline, "%FSLAX24Y24*%\n%MOMM*%\n%ADD10C,0.1*%\nD10*\nG01*\nX0Y0D02*\nX300000Y0D01*\nX300000Y200000D01*\nX0Y200000D01*\nX0Y0D01*\nM02*\n").unwrap();
    let bounds = |extra: &[&str], name: &str| {
        let plt = d.join(name);
        let mut args = vec!["route", outline.to_str().unwrap(), plt.to_str().unwrap()];
        args.extend_from_slice(&["--hpgl-shift-negative", "no"]);
        args.extend_from_slice(extra);
        let (ok, o, e) = run(&args);
        assert!(ok, "{o}{e}");
        plotter::parse(&std::fs::read_to_string(&plt).unwrap())
            .bounds_mm()
            .unwrap()
    };
    let a = bounds(&[], "a.plt");
    let b = bounds(&["--offset-x-mm", "40", "--offset-y-mm", "15"], "b.plt");
    assert!(
        close(b.0 - a.0, 40.0) && close(b.2 - a.2, 40.0),
        "{a:?} {b:?}"
    );
    assert!(
        close(b.1 - a.1, 15.0) && close(b.3 - a.3, 15.0),
        "{a:?} {b:?}"
    );
    let _ = std::fs::remove_dir_all(&d);
}

/// A rectangle from (0, y0) to (30, y1) mm as an outline layer.
fn outline_layer(path: &Path, y0: i32, y1: i32) {
    let (y0, y1) = (y0 * 10_000, y1 * 10_000);
    let text = format!("%FSLAX24Y24*%\n%MOMM*%\n%ADD10C,0.1*%\nD10*\nG01*\nX0Y{y0}D02*\nX300000Y{y0}D01*\nX300000Y{y1}D01*\nX0Y{y1}D01*\nX0Y{y0}D01*\nM02*\n");
    std::fs::write(path, text).unwrap();
}

/// The box of a plot of the cut round an outline, and what the program said.
fn route_plot(outline: &Path, plt: &Path, extra: &[&str]) -> ((f64, f64, f64, f64), String) {
    let mut args = vec!["route", outline.to_str().unwrap(), plt.to_str().unwrap()];
    args.extend_from_slice(extra);
    let (ok, o, e) = run(&args);
    assert!(ok, "{o}{e}");
    let text = std::fs::read_to_string(plt).unwrap();
    (plotter::parse(&text).bounds_mm().unwrap(), e)
}

#[test]
fn a_plot_that_the_offset_made_positive_keeps_the_origin_of_the_drill_file() {
    let d = dir("shared");
    let outline = d.join("o.gko");
    // as a board exported with Y from 0 down to -20
    outline_layer(&outline, -20, 0);
    let place = ["--offset-x-mm", "5", "--offset-y-mm", "25"];
    let (b, said) = route_plot(&outline, &d.join("a.plt"), &place);
    // the tool of 1 mm runs 0.5 mm outside the board, which lies from (5, 5) to (35, 25)
    assert!(
        close(b.0, 4.5) && close(b.1, 4.5) && close(b.2, 35.5) && close(b.3, 25.5),
        "{b:?}"
    );
    assert!(!said.contains("the plot is moved"), "{said}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn a_plot_of_holes_that_the_offset_made_positive_is_not_moved() {
    let d = dir("shared_holes");
    let input = d.join("in.drl");
    std::fs::write(
        &input,
        "M48\nMETRIC\nT1C0.8\n%\nT1\nX10.0Y-20.0\nX30.0Y-5.0\nM30\n",
    )
    .unwrap();
    let out = d.join("h.plt");
    let (ok, o, e) = run(&[
        "drills",
        input.to_str().unwrap(),
        out.to_str().unwrap(),
        "--offset-x-mm",
        "5",
        "--offset-y-mm",
        "25",
    ]);
    assert!(ok, "{o}{e}");
    // 40 units to the millimetre: (15, 5) and (35, 20), where a drill file has them
    let text = std::fs::read_to_string(&out).unwrap();
    let flat: String = text.split_whitespace().collect();
    assert!(
        flat.contains("600,200") && flat.contains("1400,800"),
        "{text}"
    );
    assert!(!e.contains("the plot is moved"), "{e}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn a_plot_nearer_to_zero_than_the_margin_is_moved_and_said_so() {
    let d = dir("said");
    let outline = d.join("o.gko");
    outline_layer(&outline, 0, 20);
    let (b, said) = route_plot(&outline, &d.join("a.plt"), &[]);
    // a board that has to move makes room for the alignment holes (5 mm); the tool runs 0.5 mm outside the board
    assert!(close(b.0, 4.5) && close(b.1, 4.5), "{b:?}");
    assert!(said.contains("the plot is moved"), "{said}");
    let (b, said) = route_plot(&outline, &d.join("b.plt"), &["--hpgl-shift-negative", "no"]);
    assert!(close(b.0, -0.5) && close(b.1, -0.5), "{b:?}");
    assert!(!said.contains("the plot is moved"), "{said}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn a_board_moved_off_the_table_is_refused_with_the_machine_limits() {
    let d = dir("table");
    let nc = d.join("c.nc");
    let table = ["--machine-profile", "ccd2-mtc"];
    // on the table at the origin, off it when moved 400 mm to the right
    let mut args = vec!["isolate", "examples/sample.gtl", nc.to_str().unwrap()];
    args.extend_from_slice(&table);
    let (ok, out, err) = run(&args);
    assert!(ok, "{out}{err}");
    args.extend_from_slice(&["--offset-x-mm", "400"]);
    let (ok, _, err) = run(&args);
    assert!(!ok && err.contains("outside the table"), "{err}");
    let _ = std::fs::remove_dir_all(&d);
}

/// Two round pads of 2 mm at (10, 5) and (30, 5).
const PADS: &str =
    "%FSLAX24Y24*%\n%MOMM*%\n%ADD10C,2.0*%\nD10*\nX100000Y50000D03*\nX300000Y50000D03*\nM02*\n";

/// The files of one board in a folder: the copper, a drill file with a hole on the first pad and one beyond the second, and an outline from (0, 0) to (50, 20).
fn one_board(tag: &str, first_x: f64) -> (PathBuf, String, String, String) {
    let d = dir(tag);
    let (copper, drills, outline) = (d.join("c.gtl"), d.join("h.drl"), d.join("o.gko"));
    std::fs::write(&copper, PADS).unwrap();
    std::fs::write(
        &drills,
        format!("M48\nMETRIC\nT1C0.8\n%\nT1\nX{first_x:.1}Y5.0\nX40.0Y5.0\nM30\n"),
    )
    .unwrap();
    std::fs::write(&outline, "%FSLAX24Y24*%\n%MOMM*%\n%ADD10C,0.1*%\nD10*\nG01*\nX0Y0D02*\nX500000Y0D01*\nX500000Y200000D01*\nX0Y200000D01*\nX0Y0D01*\nM02*\n").unwrap();
    let s = |p: &Path| p.to_str().unwrap().to_string();
    let (c, h, o) = (s(&copper), s(&drills), s(&outline));
    (d, c, h, o)
}

/// The holes of a drill file, from left to right.
fn holes_x(text: &str) -> Vec<f64> {
    let read = read_drills(text).unwrap();
    let mut x: Vec<f64> = read.holes.iter().map(|h| h.x_mm).collect();
    x.sort_by(f64::total_cmp);
    x
}

/// The middle of the cut of a program, in X and in Y.
fn middle(program: &str) -> (f64, f64) {
    let b = cut_box(program);
    ((b.0 + b.2) / 2.0, (b.1 + b.3) / 2.0)
}

#[test]
fn with_an_outline_isolate_drills_and_route_use_its_box() {
    let (d, copper, drills, outline) = one_board("outline_box", 10.0);
    let turn = ["--mirror", "vertical", "--outline", outline.as_str()];
    let iso = write(&d.join("i.nc"), &turn, &["isolate", &copper]);
    let holes = write(&d.join("h.ncd"), &turn, &["drills", &drills]);
    let cut = d.join("r.plt");
    let (b, _) = route_plot(
        Path::new(&outline),
        &cut,
        &["--mirror", "vertical", "--hpgl-shift-negative", "no"],
    );
    // turned about x = 25: the pads at 10 and 30 go to 40 and 20, and so do the holes on them
    assert!(close(middle(&iso).0, 30.0), "{:?}", middle(&iso));
    let h = holes_x(&holes);
    assert!(close(h[0], 10.0) && close(h[1], 40.0), "{h:?}");
    assert!(close((b.0 + b.2) / 2.0, 25.0), "{b:?}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn with_no_outline_every_command_uses_the_union_of_the_layers_named() {
    let (d, copper, drills, _) = one_board("union_box", 10.0);
    // the union runs from 9 (the pad) to 40.4 (the hole): it is turned about 24.7, not about the copper (20) or the holes (25)
    let iso = write(
        &d.join("i.nc"),
        &["--mirror", "vertical", "--drills", &drills],
        &["isolate", &copper],
    );
    let holes = write(
        &d.join("h.ncd"),
        &["--mirror", "vertical", "--with-layer", &copper],
        &["drills", &drills],
    );
    assert!(
        close(middle(&iso).0, 2.0 * 24.7 - 20.0),
        "{:?}",
        middle(&iso)
    );
    let h = holes_x(&holes);
    assert!(
        close(h[0], 49.4 - 40.0) && close(h[1], 49.4 - 10.0),
        "{h:?}"
    );
    // the drill file alone has only its own box to turn about
    let alone = write(
        &d.join("a.ncd"),
        &["--mirror", "vertical"],
        &["drills", &drills],
    );
    assert!(close(holes_x(&alone)[0], 10.0), "{:?}", holes_x(&alone));
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn with_no_outline_the_plots_of_one_board_keep_one_origin() {
    // a hole left of zero, outside the copper: both plots are moved by it
    let (d, copper, drills, _) = one_board("union_origin", -5.0);
    let iso = write(
        &d.join("i.plt"),
        &["--drills", &drills],
        &["isolate", &copper],
    );
    let holes = write(
        &d.join("h.plt"),
        &["--with-layer", &copper],
        &["drills", &drills],
    );
    // the union starts at -5.4 and a board that moves keeps 5 mm for the alignment holes: everything moves 10.4 mm
    let b = plotter::parse(&iso).bounds_mm().unwrap();
    assert!(close((b.0 + b.2) / 2.0, 30.4), "{b:?}");
    let flat: String = holes.split_whitespace().collect();
    assert!(flat.contains("216,") && flat.contains("2016,"), "{holes}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn the_window_and_the_command_line_place_a_board_alike() {
    for with_outline in [true, false] {
        let (d, copper, drills, outline) = one_board(&format!("alike_{with_outline}"), 10.0);
        let mut w = Window::new(Lang::En);
        assert!(w.open(Path::new(&copper)), "{:?}", w.status);
        assert!(w.open_drills(Path::new(&drills)), "{:?}", w.status);
        if with_outline {
            assert!(w.open_outline(Path::new(&outline)), "{:?}", w.status);
        }
        w.set_mirror(Some(Axis::Vertical));
        let (paths, holes) = (d.join("w.nc"), d.join("w.ncd"));
        assert!(w.export(&paths), "{:?}", w.status);
        assert!(w.export_drills(&holes), "{:?}", w.status);

        let mut iso = vec!["--mirror", "vertical", "--drills", drills.as_str()];
        let mut drill = vec!["--mirror", "vertical", "--with-layer", copper.as_str()];
        if with_outline {
            iso.extend(["--outline", outline.as_str()]);
            drill.extend(["--outline", outline.as_str()]);
        }
        let c_paths = write(&d.join("c.nc"), &iso, &["isolate", &copper]);
        let c_holes = write(&d.join("c.ncd"), &drill, &["drills", &drills]);
        let w_paths = std::fs::read_to_string(&paths).unwrap();
        let (a, b) = (cut_box(&w_paths), cut_box(&c_paths));
        assert!(
            same(a.0, b.0) && same(a.1, b.1) && same(a.2, b.2) && same(a.3, b.3),
            "{a:?} {b:?}"
        );
        assert_eq!(std::fs::read_to_string(&holes).unwrap(), c_holes);
        if with_outline {
            let (wr, cr) = (d.join("wr.ncd"), d.join("cr.ncd"));
            assert!(w.export_route(&wr), "{:?}", w.status);
            let c_route = write(&cr, &["--mirror", "vertical"], &["route", &outline]);
            assert_eq!(std::fs::read_to_string(&wr).unwrap(), c_route);
        }
        let _ = std::fs::remove_dir_all(&d);
    }
}
