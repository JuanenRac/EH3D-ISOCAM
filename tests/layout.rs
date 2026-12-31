// =============================================================================
// EH3D-ISOCAM - tests/layout.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! Turning the board over, panels and alignment holes, the design rules, and the command line.

use eh3d_gerberviewer::scene::{Bounds, Scene, Shape};
use eh3d_isocam::drc::{check, Kind, Rules};
use eh3d_isocam::drill::{read_drills, Hole};
use eh3d_isocam::transform::{
    alignment_holes, alignment_pattern, lay_out, mirror_holes, mirror_scene, panel_holes,
    panel_offsets, panel_scene, rotate_scene, Axis, Board, HolePattern, Layout,
};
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

fn scene(shapes: Vec<Shape>) -> Scene {
    Scene {
        shapes,
        notes: Vec::new(),
    }
}

fn disc(x: f64, y: f64, r: f64) -> Shape {
    Shape::Disc { x, y, r }
}

fn track(x0: f64, y0: f64, x1: f64, y1: f64, w: f64) -> Shape {
    Shape::Stroke { x0, y0, x1, y1, w }
}

fn hole(x: f64, y: f64, d: f64) -> Hole {
    Hole {
        tool: 1,
        x_mm: x,
        y_mm: y,
        diameter_mm: d,
    }
}

fn bounds(x0: f64, y0: f64, x1: f64, y1: f64) -> Bounds {
    Bounds {
        min_x: x0,
        min_y: y0,
        max_x: x1,
        max_y: y1,
    }
}

fn rules() -> Rules {
    Rules {
        min_width_mm: 0.2,
        min_clearance_mm: 0.2,
        annular_ring_mm: 0.15,
        tool_mm: 0.2,
        holes_on_copper: false,
    }
}

// ---- IC-4 -----------------------------------------------------------------------------------------------------------------------------------------------

#[test]
fn turning_over_twice_gives_the_board_back_and_once_swaps_the_sides() {
    let s = scene(vec![
        disc(1.0, 2.0, 0.5),
        Shape::Rect {
            x: 3.0,
            y: 4.0,
            w: 2.0,
            h: 1.0,
        },
        Shape::Obround {
            x: 5.0,
            y: 1.0,
            w: 1.0,
            h: 3.0,
        },
        track(0.0, 0.0, 4.0, 3.0, 0.3),
        Shape::Region {
            pts: vec![(0.0, 0.0), (2.0, 0.0), (1.0, 3.0)],
        },
    ]);
    let once = mirror_scene(&s, Axis::Vertical, 5.0);
    assert_eq!(once.shapes[0], disc(9.0, 2.0, 0.5));
    assert_eq!(
        once.shapes[1],
        Shape::Rect {
            x: 7.0,
            y: 4.0,
            w: 2.0,
            h: 1.0
        }
    );
    assert_eq!(once.shapes[3], track(10.0, 0.0, 6.0, 3.0, 0.3));
    assert_ne!(once, s);
    assert_eq!(mirror_scene(&once, Axis::Vertical, 5.0), s);
    let flat = mirror_scene(&s, Axis::Horizontal, 2.0);
    assert_eq!(flat.shapes[0], disc(1.0, 2.0, 0.5));
    assert_eq!(
        flat.shapes[1],
        Shape::Rect {
            x: 3.0,
            y: 0.0,
            w: 2.0,
            h: 1.0
        }
    );
    assert_eq!(mirror_scene(&flat, Axis::Horizontal, 2.0), s);
    let h = mirror_holes(&[hole(3.0, 4.0, 0.8)], Axis::Vertical, 5.0);
    assert_eq!((h[0].x_mm, h[0].y_mm, h[0].diameter_mm), (7.0, 4.0, 0.8));
}

#[test]
fn quarter_turns_move_the_shapes_and_swap_the_sides_of_pads() {
    let s = scene(vec![
        Shape::Rect {
            x: 1.0,
            y: 0.0,
            w: 4.0,
            h: 2.0,
        },
        disc(2.0, 0.0, 0.5),
    ]);
    let q1 = rotate_scene(&s, 1, (0.0, 0.0));
    assert_eq!(
        q1.shapes[0],
        Shape::Rect {
            x: 0.0,
            y: 1.0,
            w: 2.0,
            h: 4.0
        }
    );
    assert_eq!(q1.shapes[1], disc(0.0, 2.0, 0.5));
    let q2 = rotate_scene(&s, 2, (0.0, 0.0));
    assert_eq!(q2.shapes[1], disc(-2.0, 0.0, 0.5));
    let q4 = rotate_scene(
        &rotate_scene(
            &rotate_scene(&rotate_scene(&s, 1, (1.0, 1.0)), 1, (1.0, 1.0)),
            1,
            (1.0, 1.0),
        ),
        1,
        (1.0, 1.0),
    );
    assert_eq!(q4, s);
    assert_eq!(
        rotate_scene(&s, 3, (0.0, 0.0)).shapes[1],
        disc(0.0, -2.0, 0.5)
    );
    assert_eq!(rotate_scene(&s, 0, (5.0, 5.0)), s);
}

#[test]
fn a_panel_repeats_the_board_with_a_gap() {
    let b = bounds(0.0, 0.0, 10.0, 5.0);
    let o = panel_offsets(&b, 2, 3, 2.0).unwrap();
    assert_eq!(o.len(), 6);
    assert_eq!(o[0], (0.0, 0.0));
    assert_eq!(o[1], (12.0, 0.0));
    assert_eq!(o[2], (0.0, 7.0));
    assert_eq!(o[5], (12.0, 14.0));
    let s = scene(vec![disc(1.0, 1.0, 0.5)]);
    let p = panel_scene(&s, &o);
    assert_eq!(p.shapes.len(), 6);
    assert_eq!(p.shapes[5], disc(13.0, 15.0, 0.5));
    let h = panel_holes(&[hole(1.0, 1.0, 0.8)], &o);
    assert_eq!((h.len(), h[3].x_mm, h[3].y_mm), (6, 13.0, 8.0));
    for (c, r, g) in [
        (0, 1, 1.0),
        (1, 0, 1.0),
        (11, 10, 1.0),
        (1, 1, -1.0),
        (1, 1, f64::NAN),
    ] {
        assert!(panel_offsets(&b, c, r, g).is_err(), "{c} {r} {g}");
    }
    assert!(panel_offsets(&Bounds::empty(), 1, 1, 1.0).is_err());
}

#[test]
fn the_alignment_holes_are_where_the_board_finds_them_after_it_is_turned_over() {
    let b = bounds(0.0, 0.0, 40.0, 20.0);
    for (axis, at) in [(Axis::Vertical, 20.0), (Axis::Horizontal, 10.0)] {
        for count in [2, 3] {
            let holes = alignment_holes(&b, 3.0, 5.0, count, axis, 90).unwrap();
            assert_eq!(holes.len(), count);
            let turned = mirror_holes(&holes, axis, at);
            // the same holes, in the same places, whichever way the board lies
            for t in &turned {
                assert!(
                    holes
                        .iter()
                        .any(|h| (h.x_mm - t.x_mm).abs() < 1e-9 && (h.y_mm - t.y_mm).abs() < 1e-9),
                    "{axis:?} {count}: {t:?} is not one of {holes:?}"
                );
            }
            // all of them are outside the board
            for h in &holes {
                assert!(h.x_mm < 0.0 || h.x_mm > 40.0 || h.y_mm < 0.0 || h.y_mm > 20.0);
                assert_eq!((h.tool, h.diameter_mm), (90, 3.0));
            }
        }
    }
    // the third hole tells the board from the same board turned half a turn
    let three = alignment_holes(&b, 3.0, 5.0, 3, Axis::Vertical, 90).unwrap();
    let half_turn: Vec<(f64, f64)> = three
        .iter()
        .map(|h| (40.0 - h.x_mm, 20.0 - h.y_mm))
        .collect();
    assert!(half_turn.iter().any(|p| !three
        .iter()
        .any(|h| (h.x_mm - p.0).abs() < 1e-9 && (h.y_mm - p.1).abs() < 1e-9)));
    assert!(alignment_holes(&Bounds::empty(), 3.0, 5.0, 2, Axis::Vertical, 1).is_err());
    for (d, m, n) in [
        (0.0, 5.0, 2),
        (3.0, 0.0, 2),
        (f64::NAN, 5.0, 2),
        (3.0, 5.0, 1),
        (3.0, 5.0, 4),
    ] {
        assert!(
            alignment_holes(&b, d, m, n, Axis::Vertical, 1).is_err(),
            "{d} {m} {n}"
        );
    }
}

#[test]
fn a_board_is_laid_out_with_its_outline_holes_and_copper_together() {
    let board = Board {
        scene: scene(vec![disc(3.0, 5.0, 1.0)]),
        holes: vec![hole(3.0, 5.0, 0.8)],
        outline: vec![vec![(0.0, 0.0), (20.0, 0.0), (20.0, 10.0), (0.0, 10.0)]],
    };
    let (turned, whole) = lay_out(
        &board,
        &Layout {
            mirror: Some(Axis::Vertical),
            ..Layout::default()
        },
    )
    .unwrap();
    assert_eq!(turned.scene.shapes[0], disc(17.0, 5.0, 1.0));
    assert_eq!((turned.holes[0].x_mm, turned.holes[0].y_mm), (17.0, 5.0));
    assert!(turned.outline[0].contains(&(0.0, 0.0)) && turned.outline[0].contains(&(20.0, 10.0)));
    assert_eq!((whole.min_x, whole.max_x), (0.0, 20.0));
    // a quarter turn makes it 10 wide and 20 high, about the same middle
    let (q, qb) = lay_out(
        &board,
        &Layout {
            quarters: 1,
            ..Layout::default()
        },
    )
    .unwrap();
    assert!(
        (qb.width() - 10.0).abs() < 1e-9 && (qb.height() - 20.0).abs() < 1e-9,
        "{qb:?}"
    );
    assert_eq!(q.scene.shapes.len(), 1);
    // a panel of 2 x 2 is twice as wide and twice as high, plus the gap
    let (p, pb) = lay_out(
        &board,
        &Layout {
            cols: 2,
            rows: 2,
            gap_mm: 3.0,
            ..Layout::default()
        },
    )
    .unwrap();
    assert_eq!(
        (p.scene.shapes.len(), p.holes.len(), p.outline.len()),
        (4, 4, 4)
    );
    assert!(
        (pb.width() - 43.0).abs() < 1e-9 && (pb.height() - 23.0).abs() < 1e-9,
        "{pb:?}"
    );
    assert!(lay_out(
        &board,
        &Layout {
            quarters: 4,
            ..Layout::default()
        }
    )
    .is_err());
    assert!(lay_out(&Board::default(), &Layout::default()).is_err());
    // with no outline the box comes from the copper, and with no copper from the holes
    let only_holes = Board {
        holes: vec![hole(1.0, 1.0, 0.8), hole(5.0, 3.0, 0.8)],
        ..Board::default()
    };
    assert_eq!(only_holes.reference(), bounds(1.0, 1.0, 5.0, 3.0));
}

// ---- IC-6 -----------------------------------------------------------------------------------------------------------------------------------------------

#[test]
fn copper_closer_than_the_rule_is_reported_where_it_is() {
    let near = scene(vec![disc(0.0, 0.0, 1.0), disc(2.15, 0.0, 1.0)]);
    let found = check(&near, &[], &rules(), 0.02).unwrap();
    let clearance: Vec<_> = found.iter().filter(|v| v.kind == Kind::Clearance).collect();
    assert_eq!(clearance.len(), 1, "{found:?}");
    assert!(
        (clearance[0].x - 1.075).abs() < 0.2 && clearance[0].y.abs() < 0.2,
        "{:?}",
        clearance[0]
    );
    assert!(clearance[0].describe().contains("clearance"));
    let fine = scene(vec![disc(0.0, 0.0, 1.0), disc(2.5, 0.0, 1.0)]);
    assert!(check(&fine, &[], &rules(), 0.02).unwrap().is_empty());
}

#[test]
fn a_gap_the_tool_cannot_enter_is_told_apart_from_one_the_rule_allows() {
    let gap = scene(vec![disc(0.0, 0.0, 1.0), disc(2.3, 0.0, 1.0)]);
    let r = Rules {
        tool_mm: 0.4,
        ..rules()
    };
    let found = check(&gap, &[], &r, 0.02).unwrap();
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].kind, Kind::ClearanceForTool);
    // a tool no wider than the rule adds nothing
    assert!(check(&gap, &[], &rules(), 0.02).unwrap().is_empty());
}

#[test]
fn copper_narrower_than_the_rule_is_reported_and_a_corner_is_not() {
    // a track of 0.1 mm, one of 0.3 mm, a square pad and a round pad
    let thin = scene(vec![track(0.0, 0.0, 6.0, 0.0, 0.1)]);
    let found = check(&thin, &[], &rules(), 0.02).unwrap();
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].kind, Kind::Width);
    assert!(
        (found[0].x - 3.0).abs() < 0.2 && found[0].y.abs() < 0.1,
        "{:?}",
        found[0]
    );
    let fine = scene(vec![
        track(0.0, 0.0, 6.0, 0.0, 0.3),
        Shape::Rect {
            x: 10.0,
            y: 0.0,
            w: 2.0,
            h: 2.0,
        },
        disc(15.0, 0.0, 1.0),
    ]);
    assert!(check(&fine, &[], &rules(), 0.02).unwrap().is_empty());
    // a neck between two pads
    let neck = scene(vec![
        Shape::Rect {
            x: 0.0,
            y: 0.0,
            w: 2.0,
            h: 2.0,
        },
        track(1.0, 0.0, 4.0, 0.0, 0.1),
        Shape::Rect {
            x: 5.0,
            y: 0.0,
            w: 2.0,
            h: 2.0,
        },
    ]);
    let found = check(&neck, &[], &rules(), 0.02).unwrap();
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].x > 1.0 && found[0].x < 4.0);
}

#[test]
fn the_ring_of_copper_round_a_hole_is_checked() {
    let pad = scene(vec![disc(0.0, 0.0, 0.8)]);
    // a hole of 0.8 leaves 0.4 mm of copper
    assert!(check(&pad, &[hole(0.0, 0.0, 0.8)], &rules(), 0.02)
        .unwrap()
        .is_empty());
    // a hole of 1.4 leaves 0.1 mm, less than 0.15
    let found = check(&pad, &[hole(0.0, 0.0, 1.4)], &rules(), 0.02).unwrap();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].kind, Kind::AnnularRing);
    assert_eq!((found[0].x, found[0].y), (0.0, 0.0));
    // a hole off the middle of its pad
    let found = check(&pad, &[hole(0.3, 0.0, 0.8)], &rules(), 0.02).unwrap();
    assert_eq!(found.len(), 1);
    // a hole in the bare board is not looked at, unless the rule says every hole is on copper
    let bare = hole(30.0, 30.0, 3.0);
    assert!(check(&pad, &[bare], &rules(), 0.02).unwrap().is_empty());
    let strict = Rules {
        holes_on_copper: true,
        ..rules()
    };
    let found = check(&pad, &[bare], &strict, 0.02).unwrap();
    assert_eq!(found[0].kind, Kind::HoleOffCopper);
    // a hole with no diameter cannot be checked, and the rule off lets it pass
    let e = check(&pad, &[hole(0.0, 0.0, 0.0)], &rules(), 0.02).unwrap_err();
    assert!(e.contains("no diameter"), "{e}");
    let no_ring = Rules {
        annular_ring_mm: 0.0,
        ..rules()
    };
    assert!(check(&pad, &[hole(0.0, 0.0, 0.0)], &no_ring, 0.02)
        .unwrap()
        .is_empty());
}

#[test]
fn the_rules_are_checked_and_empty_layers_do_not_panic() {
    let pad = scene(vec![disc(0.0, 0.0, 1.0)]);
    for r in [
        Rules {
            min_width_mm: 0.0,
            ..rules()
        },
        Rules {
            min_clearance_mm: f64::NAN,
            ..rules()
        },
        Rules {
            annular_ring_mm: -1.0,
            ..rules()
        },
        Rules {
            tool_mm: 50.0,
            ..rules()
        },
    ] {
        assert!(check(&pad, &[], &r, 0.02).is_err(), "{r:?}");
    }
    assert!(
        check(&pad, &[], &rules(), 0.5).is_err(),
        "a cell too coarse for the rules"
    );
    assert!(check(&pad, &[], &rules(), 0.0).is_err());
    assert!(check(&scene(vec![]), &[], &rules(), 0.02).is_err());
    let _ = check(
        &scene(vec![Shape::Region { pts: vec![] }]),
        &[],
        &rules(),
        0.02,
    );
}

// ---- the command line -----------------------------------------------------------------------------------------------------------------------------------

fn run(args: &[&str]) -> (bool, String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_eh3d-isocam"))
        .args(args)
        .args(again(args))
        .output()
        .expect("the program starts");
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

fn tmp(name: &str) -> String {
    format!("{}/{name}", env!("CARGO_TARGET_TMPDIR"))
}

const SAMPLE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/examples/sample.gtl");

#[test]
fn the_command_line_writes_and_reads_the_configuration() {
    let (ok, out, _) = run(&["config"]);
    assert!(ok);
    assert_eq!(
        eh3d_isocam::config::Settings::parse(&out).unwrap(),
        eh3d_isocam::config::Settings::default()
    );
    let file = tmp("isocam_test.cfg");
    std::fs::write(&file, "fine_tool_mm = 0.15\ndirection = conventional\n").unwrap();
    let (ok, out, _) = run(&["config", "--config", &file, "--ordering", "optimized"]);
    assert!(ok);
    assert!(
        out.contains("fine_tool_mm = 0.15")
            && out.contains("direction = conventional")
            && out.contains("ordering = optimized")
    );
    let (ok, _, err) = run(&["config", "--config", &tmp("not_there.cfg")]);
    assert!(!ok && err.contains("not_there.cfg"));
    let (ok, _, err) = run(&["config", "--nonsense", "1"]);
    assert!(!ok && err.contains("unknown setting"), "{err}");
    let (ok, _, err) = run(&["config", "--fine-tool-mm"]);
    assert!(!ok && err.contains("needs a value"));
}

#[test]
fn copper_that_is_not_drawn_is_not_isolated_unless_forced() {
    let layer = tmp("isocam_macro.gtl");
    std::fs::write(
        &layer,
        "%FSLAX24Y24*%\n%MOMM*%\n%AMRR*6,0,0,1.6,0.1,0.05,2,0.1,2,0*%\n%ADD10C,0.3*%\n%ADD13RR*%\nD10*\nX20000Y20000D02*\nX200000Y20000D01*\nD13*\nX100000Y100000D03*\nM02*\n",
    )
    .unwrap();
    let out = tmp("isocam_macro.nc");
    // composed, the moire is drawn; without the composition it is not, and nothing is written
    let (_, _, err) = run(&["isolate", &layer, &out]);
    assert!(!err.contains("not drawn"), "{err}");
    let (ok, _, err) = run(&["isolate", &layer, &out, "--compose-layers", "no"]);
    assert!(!ok && err.contains("not drawn"), "{err}");
    let (ok, _, err) = run(&["isolate", &layer, &out, "--compose-layers", "no", "--force"]);
    assert!(ok, "{err}");
}

#[test]
fn a_macro_pad_made_of_circles_is_drawn_and_isolated_without_force() {
    let layer = tmp("isocam_macro_drawn.gtl");
    std::fs::write(
        &layer,
        "%FSLAX24Y24*%\n%MOMM*%\n%AMRR*1,1,1.6,0,0*%\n%ADD10C,0.3*%\n%ADD13RR*%\nD10*\nX20000Y20000D02*\nX200000Y20000D01*\nD13*\nX100000Y100000D03*\nM02*\n",
    )
    .unwrap();
    let out = tmp("isocam_macro_drawn.nc");
    let (ok, _, err) = run(&["isolate", &layer, &out]);
    assert!(ok && !err.contains("not drawn"), "{err}");
}

#[test]
fn isolate_info_and_drc_run_on_the_sample_layer() {
    let (ok, out, err) = run(&[
        "info",
        SAMPLE,
        "--coarse-tool-mm",
        "0.4",
        "--rubout-tool-mm",
        "0.6",
        "--ordering",
        "optimized",
    ]);
    assert!(ok, "{err}");
    assert!(
        out.contains("pass 1") && out.contains("ring") && out.contains("travel through the air"),
        "{out}"
    );
    for ext in ["nc", "plt"] {
        let file = tmp(&format!("isocam_sample.{ext}"));
        let (ok, out, err) = run(&[
            "isolate",
            SAMPLE,
            &file,
            "--coarse-tool-mm",
            "0.4",
            "--trim-fine",
            "no",
            "--direction",
            "conventional",
            "--start-x-mm",
            "30",
        ]);
        assert!(ok, "{err}");
        assert!(out.contains("written"), "{out}");
        let text = std::fs::read_to_string(&file).unwrap();
        assert!(text.len() > 100);
        if ext == "plt" {
            assert!(
                text.starts_with("IN;\r\nSP")
                    && text.contains("SP1;")
                    && text.contains("SP2;")
                    && text.ends_with("PU;\r\nPA0,0;SP;\r\n"),
                "{text}"
            );
        } else {
            assert!(text.contains("M0\n") && text.contains("(change to a tool of"));
        }
    }
    let (ok, _, err) = run(&["isolate", SAMPLE]);
    assert!(!ok && err.contains("output file"));
    let (_, out, _) = run(&["drc", SAMPLE]);
    assert!(out.contains("rules") || out.contains("near ("), "{out}");
    let (ok, _, err) = run(&["isolate", tmp("missing.gtl").as_str(), "x.nc"]);
    assert!(!ok && err.contains("missing.gtl"));
    let (ok, _, err) = run(&["isolate", SAMPLE, &tmp("o.nc"), "--direction", "up"]);
    assert!(!ok && err.contains("climb, conventional"));
    let (ok, _, err) = run(&["frobnicate"]);
    assert!(!ok && err.contains("unknown command"));
}

#[test]
fn drills_are_read_turned_over_and_given_alignment_holes() {
    let input = tmp("isocam_in.ncd");
    std::fs::write(
        &input,
        "M48\n;FILE_FORMAT=3:3\nINCH,TZ\nT1C0.0315\n%\nT1\nX1000Y1000\nX3000Y2000\nM30\n",
    )
    .unwrap();
    let outline = tmp("isocam_outline.gko");
    std::fs::write(&outline, "%FSLAX34Y34*%\n%MOMM*%\n%ADD10C,0.1*%\nD10*\nG01*\nX0Y0D02*\nX1000000Y0D01*\nX1000000Y500000D01*\nX0Y500000D01*\nX0Y0D01*\nM02*\n").unwrap();
    let out = tmp("isocam_out.ncd");
    let (ok, text, err) = run(&[
        "drills",
        &input,
        &out,
        "--outline",
        &outline,
        "--mirror",
        "vertical",
        "--align",
        "--alignment-holes",
        "3",
    ]);
    assert!(ok, "{err}");
    assert!(text.contains("5 holes"), "{text}");
    let back = read_drills(&std::fs::read_to_string(&out).unwrap()).unwrap();
    assert_eq!(back.holes.len(), 5);
    // the board is 100 x 50 mm: the hole at x = 25.4 is at 74.6 once turned over
    assert!(
        back.holes
            .iter()
            .any(|h| (h.x_mm - 74.6).abs() < 0.05 && (h.y_mm - 25.4).abs() < 0.05),
        "{:?}",
        back.holes
    );
    // the alignment holes are outside the board and have their own tool
    let extra: Vec<_> = back.holes.iter().filter(|h| h.tool == 90).collect();
    assert_eq!(extra.len(), 3);
    assert!(extra
        .iter()
        .all(|h| h.x_mm < 0.0 || h.x_mm > 100.0 || h.y_mm < 0.0 || h.y_mm > 50.0));
    // a panel of two
    let (ok, text, err) = run(&[
        "drills",
        &input,
        &out,
        "--outline",
        &outline,
        "--panel-cols",
        "2",
    ]);
    assert!(ok, "{err}");
    assert!(text.contains("4 holes"));
    let (ok, _, err) = run(&["drills", &tmp("nope.ncd"), &out]);
    assert!(!ok && err.contains("nope.ncd"));
}

#[test]
fn the_board_outline_is_routed_to_a_plot_file_and_a_drill_file() {
    let outline = tmp("isocam_route.gko");
    std::fs::write(&outline, "%FSLAX24Y24*%\n%MOMM*%\n%ADD10C,0.1*%\nD10*\nG01*\nX0Y0D02*\nX500000Y0D01*\nX500000Y300000D01*\nX0Y300000D01*\nX0Y0D01*\nM02*\n").unwrap();
    for ext in ["plt", "ncd"] {
        let file = tmp(&format!("isocam_route.{ext}"));
        let (ok, out, err) = run(&[
            "route",
            &outline,
            &file,
            "--route-tool-mm",
            "2",
            "--tab-count",
            "0",
        ]);
        assert!(ok, "{err}");
        assert!(out.contains("1 paths"), "{out}");
        let text = std::fs::read_to_string(&file).unwrap();
        if ext == "ncd" {
            assert!(text.contains("M15") && text.contains("T1C0.0787"), "{text}");
        } else {
            assert!(text.contains("PD"));
        }
    }
    let (ok, _, err) = run(&["route", &outline]);
    assert!(!ok && err.contains("output file"));
}

#[test]
fn six_holes_and_the_special_pattern_are_the_same_turned_over() {
    let b = Bounds {
        min_x: 0.0,
        min_y: 0.0,
        max_x: 100.0,
        max_y: 50.0,
    };
    for (axis, at) in [(Axis::Vertical, 50.0), (Axis::Horizontal, 25.0)] {
        for (pattern, count) in [
            (HolePattern::Normal, 6),
            (HolePattern::Special, 2),
            (HolePattern::Special, 6),
        ] {
            let holes =
                alignment_pattern(&b, 3.0, 5.0, count, axis, 90, pattern, (40.0, 60.0)).unwrap();
            assert_eq!(holes.len(), count);
            for t in &mirror_holes(&holes, axis, at) {
                assert!(
                    holes
                        .iter()
                        .any(|h| (h.x_mm - t.x_mm).abs() < 1e-9 && (h.y_mm - t.y_mm).abs() < 1e-9),
                    "{axis:?} {pattern:?} {count}: {t:?} is not one of {holes:?}"
                );
            }
        }
    }
    let near = |h: &[Hole], x: f64, y: f64| {
        h.iter()
            .any(|h| (h.x_mm - x).abs() < 1e-9 && (h.y_mm - y).abs() < 1e-9)
    };
    // normal, six: the two on the middle line and the four corners, all 5 mm outside the board
    let six = alignment_pattern(
        &b,
        3.0,
        5.0,
        6,
        Axis::Vertical,
        90,
        HolePattern::Normal,
        (40.0, 60.0),
    )
    .unwrap();
    for (x, y) in [
        (-5.0, 25.0),
        (105.0, 25.0),
        (-5.0, -5.0),
        (-5.0, 55.0),
        (105.0, -5.0),
        (105.0, 55.0),
    ] {
        assert!(near(&six, x, y), "({x}, {y}) in {six:?}");
    }
    // special: the pair 40 mm apart about the middle, and four more 60 mm apart level with them
    let pair = alignment_pattern(
        &b,
        3.0,
        5.0,
        2,
        Axis::Vertical,
        90,
        HolePattern::Special,
        (40.0, 60.0),
    )
    .unwrap();
    assert!(near(&pair, 30.0, 25.0) && near(&pair, 70.0, 25.0));
    let special = alignment_pattern(
        &b,
        3.0,
        5.0,
        6,
        Axis::Vertical,
        90,
        HolePattern::Special,
        (40.0, 60.0),
    )
    .unwrap();
    for (x, y) in [(30.0, -5.0), (30.0, 55.0), (70.0, -5.0), (70.0, 55.0)] {
        assert!(near(&special, x, y), "({x}, {y}) in {special:?}");
    }
    let across = alignment_pattern(
        &b,
        3.0,
        5.0,
        6,
        Axis::Horizontal,
        90,
        HolePattern::Special,
        (40.0, 60.0),
    )
    .unwrap();
    assert!(near(&across, 50.0, 5.0) && near(&across, 50.0, 45.0));
    assert!(near(&across, 20.0, 5.0) && near(&across, 80.0, 45.0));
    // the old entry point is the normal pattern
    assert_eq!(
        alignment_holes(&b, 3.0, 5.0, 6, Axis::Vertical, 90).unwrap(),
        six
    );
    for (count, pattern, special) in [
        (3, HolePattern::Special, (40.0, 60.0)),
        (2, HolePattern::Special, (0.0, 60.0)),
        (2, HolePattern::Special, (40.0, f64::NAN)),
        (4, HolePattern::Normal, (40.0, 60.0)),
    ] {
        assert!(
            alignment_pattern(&b, 3.0, 5.0, count, Axis::Vertical, 1, pattern, special).is_err(),
            "{count} {pattern:?} {special:?}"
        );
    }
    assert_eq!(HolePattern::parse("Special"), Ok(HolePattern::Special));
    assert!(HolePattern::parse("round").is_err());
}

#[test]
fn the_cut_gets_bridges_and_the_alignment_holes_come_in_six() {
    let outline = tmp("isocam_tabs.gko");
    std::fs::write(&outline, "%FSLAX24Y24*%\n%MOMM*%\n%ADD10C,0.1*%\nD10*\nG01*\nX0Y0D02*\nX500000Y0D01*\nX500000Y300000D01*\nX0Y300000D01*\nX0Y0D01*\nM02*\n").unwrap();
    let file = tmp("isocam_tabs.ncd");
    let (ok, out, err) = run(&[
        "route",
        &outline,
        &file,
        "--route-tool-mm",
        "2",
        "--tab-count",
        "4",
        "--tab-width-mm",
        "3",
    ]);
    assert!(ok, "{err}");
    assert!(out.contains("4 paths"), "{out}");
    assert!(err.contains("4 bridges"), "{err}");
    let text = std::fs::read_to_string(&file).unwrap();
    assert_eq!(text.matches("M15").count(), 4, "{text}");
    // the bridges kept off the corners are the same number, and a negative clearance is refused with its name
    let clear = tmp("isocam_tabs_clear.ncd");
    let (ok, _, err) = run(&[
        "route",
        &outline,
        &clear,
        "--route-tool-mm",
        "2",
        "--tab-count",
        "4",
        "--tab-width-mm",
        "3",
        "--tab-corner-clearance-mm",
        "6",
    ]);
    assert!(ok && err.contains("4 bridges"), "{err}");
    assert_eq!(
        std::fs::read_to_string(&clear)
            .unwrap()
            .matches("M15")
            .count(),
        4
    );
    let (ok, _, err) = run(&[
        "route",
        &outline,
        &clear,
        "--tab-count",
        "4",
        "--tab-corner-clearance-mm",
        "-1",
    ]);
    assert!(!ok && err.contains("tab_corner_clearance_mm"), "{err}");
    // a bridge narrower than 0.1 mm or pieces shorter than two tools are refused
    let (ok, _, err) = run(&[
        "route",
        &outline,
        &file,
        "--tab-count",
        "2",
        "--tab-width-mm",
        "0.05",
    ]);
    assert!(!ok && err.contains("tab_width_mm"), "{err}");
    let (ok, _, err) = run(&[
        "route",
        &outline,
        &file,
        "--tab-count",
        "2",
        "--tab-min-length-mm",
        "1",
    ]);
    assert!(!ok && err.contains("tab_min_length_mm"), "{err}");
    // six holes, and a special pattern with the distances of the settings
    let input = tmp("isocam_six.ncd");
    std::fs::write(
        &input,
        "M48\n;FILE_FORMAT=3:3\nINCH,TZ\nT1C0.0315\n%\nT1\nX1000Y1000\nM30\n",
    )
    .unwrap();
    let out_file = tmp("isocam_six_out.ncd");
    let (ok, text, err) = run(&[
        "drills",
        &input,
        &out_file,
        "--outline",
        &outline,
        "--align",
        "--alignment-holes",
        "6",
    ]);
    assert!(ok, "{err}");
    assert!(text.contains("7 holes"), "{text}");
    let (ok, text, err) = run(&[
        "drills",
        &input,
        &out_file,
        "--outline",
        &outline,
        "--align",
        "--alignment-holes",
        "6",
        "--alignment-pattern",
        "special",
        "--alignment-special-a-mm",
        "20",
        "--alignment-special-b-mm",
        "10",
    ]);
    assert!(ok, "{err}");
    assert!(text.contains("7 holes"), "{text}");
    let back = read_drills(&std::fs::read_to_string(&out_file).unwrap()).unwrap();
    let extra: Vec<_> = back.holes.iter().filter(|h| h.tool == 90).collect();
    assert_eq!(extra.len(), 6);
    // the board is 50 x 30: the pair is 20 apart about its middle (25, 15)
    assert!(extra
        .iter()
        .any(|h| (h.x_mm - 15.0).abs() < 0.05 && (h.y_mm - 15.0).abs() < 0.05));
    let (ok, _, err) = run(&["drills", &input, &out_file, "--alignment-pattern", "round"]);
    assert!(!ok && err.contains("normal or special"), "{err}");
    let (ok, _, err) = run(&[
        "drills",
        &input,
        &out_file,
        "--alignment-pattern",
        "special",
        "--alignment-holes",
        "3",
    ]);
    assert!(!ok && err.contains("2 or 6"), "{err}");
}

// ---- the layer as its file composes it ----

const HEAD: &str = "%FSLAX24Y24*%\n%MOMM*%\n";
/// A square of copper of 10 mm with a round clearance of 4 mm of diameter in its middle.
const CLEARED_POUR: &str = "%ADD11C,4.0*%\nG01*\nG36*\nX0Y0D02*\nX100000Y0D01*\nX100000Y100000D01*\nX0Y100000D01*\nX0Y0D01*\nG37*\n%LPC*%\nD11*\nX50000Y50000D03*\n";

fn layer_file(name: &str, body: &str) -> String {
    let path = tmp(name);
    std::fs::write(&path, format!("{HEAD}{body}M02*\n")).unwrap();
    path
}

fn layer_of(name: &str, body: &str, s: &eh3d_isocam::config::Settings) -> Scene {
    let path = layer_file(name, body);
    eh3d_isocam::window::read_layer(std::path::Path::new(&path), s)
        .unwrap()
        .scene
}

fn is_copper(scene: &Scene, x: f64, y: f64) -> bool {
    scene.shapes.iter().any(|s| match s {
        Shape::Region { pts } => eh3d_isocam::bitmap::inside_polygon(x, y, pts),
        Shape::Disc { x: cx, y: cy, r } => (x - cx).hypot(y - cy) <= *r,
        _ => false,
    })
}

#[test]
fn every_copy_of_a_repeat_and_of_a_block_aperture_is_copper() {
    let body = "%ADD10C,1.0*%\n%ABD20*%\nD10*\nX0Y0D03*\nX20000Y0D03*\n%AB*%\nD10*\n%SRX3Y2I4.0J3.0*%\nX20000Y20000D03*\n%SR*%\nD20*\nX150000Y100000D03*\n";
    let scene = layer_of("composed_repeat.gtl", body, &Default::default());
    assert!(scene.notes.is_empty(), "{:?}", scene.notes);
    assert_eq!(scene.shapes.len(), 8, "{:?}", scene.shapes);
    for x in [2.0, 6.0, 10.0] {
        for y in [2.0, 5.0] {
            assert!(scene.shapes.contains(&disc(x, y, 0.5)), "{x} {y}");
        }
    }
    for x in [15.0, 17.0] {
        assert!(scene.shapes.contains(&disc(x, 10.0, 0.5)), "{x}");
    }
}

#[test]
fn a_clearance_in_a_pour_is_not_copper_and_the_tool_goes_round_it() {
    let s = eh3d_isocam::config::Settings::default();
    let scene = layer_of("composed_pour.gtl", CLEARED_POUR, &s);
    assert!(scene.notes.is_empty(), "{:?}", scene.notes);
    for (x, y, copper) in [
        (1.0, 1.0, true),
        (7.5, 5.0, true),
        (5.0, 5.0, false),
        (6.5, 5.0, false),
        (3.5, 5.0, false),
    ] {
        assert_eq!(is_copper(&scene, x, y), copper, "({x}, {y})");
    }
    let passes =
        eh3d_isocam::isolate::plan_with_pads(&scene, &s.plan().unwrap(), s.around_pads()).unwrap();
    assert!(
        passes
            .iter()
            .flat_map(|p| p.paths.iter().chain(p.open.iter()))
            .flatten()
            .any(|p| (p.0 - 5.0).hypot(p.1 - 5.0) < 2.0),
        "no path inside the clearance"
    );
}

#[test]
fn an_outline_with_more_corners_than_can_be_cut_is_said_and_not_taken_as_cut() {
    let mut body = String::from("%ADD11C,2.0*%\nG01*\nG36*\n");
    let corners = 20_100;
    for k in 0..=corners {
        let a = std::f64::consts::TAU * f64::from(k % corners) / f64::from(corners);
        let code = if k == 0 { 2 } else { 1 };
        body.push_str(&format!(
            "X{}Y{}D0{code}*\n",
            (100_000.0 * a.cos()).round(),
            (100_000.0 * a.sin()).round()
        ));
    }
    body.push_str("G37*\n%LPC*%\nD11*\nX100000Y0D03*\n");
    let scene = layer_of("composed_huge.gtl", &body, &Default::default());
    assert!(
        scene.notes.iter().any(|n| n.contains("clear polarity")),
        "{:?}",
        scene.notes
    );
}

#[test]
fn isolate_and_the_area_clearing_refuse_what_was_not_composed() {
    let layer = layer_file("composed_cli.gtl", CLEARED_POUR);
    let out = tmp("composed_cli.nc");
    let (ok, _, err) = run(&["isolate", &layer, &out]);
    assert!(ok, "{err}");
    let (ok, _, err) = run(&["isolate", &layer, &out, "--compose-max-cuts", "0"]);
    assert!(!ok && err.contains("not drawn"), "{err}");
    let lines = tmp("composed_cli_lines.nc");
    let area = [
        "rubout-area",
        lines.as_str(),
        layer.as_str(),
        "--area",
        "0,0,10,10",
        "--compose-max-cuts",
        "0",
    ];
    let (ok, _, err) = run(&area);
    assert!(!ok && err.contains("not drawn"), "{err}");
    let (ok, _, err) = run(&[&area[..], &["--force"]].concat());
    assert!(ok, "{err}");
}

#[test]
fn the_silkscreen_is_cut_round_a_hole_and_not_along_the_slit_to_it() {
    let s = eh3d_isocam::config::Settings::default();
    let scene = layer_of("composed_silk.gto", CLEARED_POUR, &s);
    let e = eh3d_isocam::silk::engrave(&scene, &s).unwrap();
    let rings = &e.passes[0].paths;
    assert_eq!(rings.len(), 2, "{rings:?}");
    for ring in rings {
        for i in 0..ring.len() {
            let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
            let (x, y) = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
            let on_square = [x, y, 10.0 - x, 10.0 - y].iter().any(|d| d.abs() < 0.001);
            let on_circle = ((x - 5.0).hypot(y - 5.0) - 2.0).abs() < 0.01;
            assert!(on_square || on_circle, "a cut through ({x}, {y})");
        }
    }
}

#[test]
fn the_margin_of_the_mask_does_not_open_the_slit_to_a_hole() {
    let s = eh3d_isocam::config::Settings::default();
    let mask = layer_of("composed_mask.gts", CLEARED_POUR, &s);
    let job = eh3d_isocam::board::mask_job(&Scene::default(), Some(&mask), 0.1).unwrap();
    let back = eh3d_gerberviewer::scene::from_gerber(&eh3d_parser_gerber::parse(&job.text));
    let middles: Vec<(f64, f64)> = back
        .shapes
        .iter()
        .filter_map(|shape| match shape {
            Shape::Stroke { x0, y0, x1, y1, .. } => Some(((x0 + x1) / 2.0, (y0 + y1) / 2.0)),
            _ => None,
        })
        .collect();
    assert!(middles.len() > 8, "{middles:?}");
    assert!(
        middles.iter().all(|m| (m.0 - 8.5).hypot(m.1 - 5.0) > 0.5),
        "{middles:?}"
    );
}

#[test]
fn a_pad_with_a_hole_keeps_its_opening_of_the_mask() {
    let layer = layer_file(
        "composed_pad.gtl",
        "%ADD10C,2.0X0.5*%\nD10*\nX50000Y50000D03*\n",
    );
    let out = tmp("composed_pad.gts");
    let (ok, said, err) = run(&["mask", &layer, &out]);
    assert!(ok && said.contains("1 openings"), "{said} {err}");
    // the copper itself keeps the hole
    let read =
        eh3d_isocam::window::read_layer(std::path::Path::new(&layer), &Default::default()).unwrap();
    assert!(!is_copper(&read.scene, 5.0, 5.0) && is_copper(&read.scene, 5.7, 5.0));
    assert_eq!(read.pads.shapes, [disc(5.0, 5.0, 1.0)]);
}

#[test]
fn the_keys_of_the_composition_are_read_written_and_checked() {
    use eh3d_isocam::config::Settings;
    let s = Settings::parse(
        "compose_layers = no\nstep_repeat_max_commands = 0\ncompose_max_items = 5\ncompose_max_cuts = 7\n",
    )
    .unwrap();
    let c = s.compose();
    assert_eq!(
        (c.enabled, c.max_repeated, c.max_items, c.max_cuts),
        (false, 0, 5, 7)
    );
    assert_eq!(Settings::parse(&s.to_text()).unwrap(), s);
    let d = Settings::default().compose();
    assert!(d.enabled);
    for bad in [
        "compose_layers = maybe\n",
        "step_repeat_max_commands = -1\n",
        "compose_max_items = 0\n",
        "compose_max_cuts = 10000001\n",
    ] {
        assert!(Settings::parse(bad).is_err(), "{bad}");
    }
}
