// =============================================================================
// EH3D-ISOCAM - tests/voronoi.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The Voronoi strategy: a path along the middle of the gap between two pieces of copper, nothing where the tool does not fit or where the copper is far, nothing for a piece with no
//! neighbour, the setting that switches it on and the two settings that cannot be on together.

use eh3d_gerberviewer::scene::{Scene, Shape};
use eh3d_isocam::config::Settings;
use eh3d_isocam::isolate::{Plan, Tool};
use eh3d_isocam::voronoi;

fn plan(tool_mm: f64) -> Plan {
    Plan {
        tools: vec![Tool {
            diameter_mm: tool_mm,
            passes: 1,
            stepover_mm: 0.1,
        }],
        rubout: None,
        res_mm: 0.02,
        trim: false,
    }
}

fn track(x0: f64, x1: f64, y: f64) -> Shape {
    Shape::Stroke {
        x0,
        y0: y,
        x1,
        y1: y,
        w: 0.4,
    }
}

fn scene(shapes: Vec<Shape>) -> Scene {
    Scene {
        shapes,
        notes: Vec::new(),
    }
}

#[test]
fn the_path_runs_along_the_middle_of_the_gap() {
    // two tracks 1.0 mm apart centre to centre: a gap of 0.6 mm, with the middle at y = 0.5
    let s = scene(vec![track(0.0, 5.0, 0.0), track(0.0, 5.0, 1.0)]);
    let v = voronoi::passes(&s, &plan(0.2), 1.0).unwrap();
    assert!(v.narrow.is_empty());
    assert_eq!(v.passes.len(), 1);
    let pass = &v.passes[0];
    assert!(pass.paths.is_empty());
    assert!((pass.diameter_mm - 0.2).abs() < 1e-9);
    assert!(!pass.open.is_empty());
    for run in &pass.open {
        for &(_, y) in run {
            assert!((y - 0.5).abs() <= 0.03, "a point of the path is at y = {y}");
        }
    }
    // it covers the length of the tracks at least
    assert!(v.length_mm >= 5.0, "length {}", v.length_mm);
}

#[test]
fn a_gap_narrower_than_the_tool_is_listed_and_nothing_is_laid_there() {
    // a gap of 0.1 mm for a tool of 0.2 mm
    let s = scene(vec![track(0.0, 5.0, 0.0), track(0.0, 5.0, 0.5)]);
    let v = voronoi::passes(&s, &plan(0.2), 1.0).unwrap();
    // past the ends of the tracks the gap opens and the tool fits, so there may be a path there, but none where the tracks run side by side
    for run in v.passes.iter().flat_map(|p| p.open.iter()) {
        for &(x, _) in run {
            assert!(!(0.2..=4.8).contains(&x), "a path at x = {x}");
        }
    }
    assert_eq!(v.narrow.len(), 1);
    let n = v.narrow[0];
    assert!((n.gap_mm - 0.1).abs() <= 0.04, "gap {}", n.gap_mm);
    assert!((n.y - 0.25).abs() <= 0.03);
    assert!(voronoi::narrow_note(&n, 0.2).contains("no Voronoi path"));
}

#[test]
fn a_piece_with_no_neighbour_has_no_path() {
    let s = scene(vec![track(0.0, 5.0, 0.0)]);
    let v = voronoi::passes(&s, &plan(0.2), 1.0).unwrap();
    assert!(v.passes.is_empty());
    assert!(v.narrow.is_empty());
    assert_eq!(v.length_mm, 0.0);
}

#[test]
fn copper_that_is_farther_than_the_widest_gap_has_no_path() {
    // 3 mm apart: the middle is 1.3 mm from either, a gap of 2.6 mm, beyond the 1 mm asked for
    let s = scene(vec![track(0.0, 5.0, 0.0), track(0.0, 5.0, 3.0)]);
    let v = voronoi::passes(&s, &plan(0.2), 1.0).unwrap();
    assert!(v.passes.is_empty());
    let wide = voronoi::passes(&s, &plan(0.2), 4.0).unwrap();
    assert_eq!(wide.passes.len(), 1);
}

#[test]
fn three_pieces_have_a_path_between_each_pair() {
    let s = scene(vec![
        track(0.0, 5.0, 0.0),
        track(0.0, 5.0, 1.0),
        track(0.0, 5.0, 2.0),
    ]);
    let v = voronoi::passes(&s, &plan(0.2), 1.0).unwrap();
    let mut mids = [false; 2];
    for run in &v.passes[0].open {
        for &(_, y) in run {
            if (y - 0.5).abs() <= 0.03 {
                mids[0] = true;
            }
            if (y - 1.5).abs() <= 0.03 {
                mids[1] = true;
            }
        }
    }
    assert_eq!(mids, [true, true]);
}

#[test]
fn a_setting_outside_its_range_is_refused() {
    let s = scene(vec![track(0.0, 5.0, 0.0), track(0.0, 5.0, 1.0)]);
    assert!(voronoi::passes(&s, &plan(0.2), 0.0).is_err());
    assert!(voronoi::passes(&s, &plan(0.2), 21.0).is_err());
    assert!(voronoi::passes(&s, &plan(0.2), f64::NAN).is_err());
}

#[test]
fn a_layer_with_no_copper_is_refused() {
    assert!(voronoi::passes(&scene(Vec::new()), &plan(0.2), 1.0).is_err());
}

#[test]
fn the_strategy_is_off_by_default_and_the_settings_read_back() {
    let d = Settings::default();
    assert!(!d.voronoi);
    assert!((d.voronoi_max_gap_mm - 1.0).abs() < 1e-12);
    let on = Settings::parse(
        "voronoi = yes\nvoronoi_max_gap_mm = 2.5\nhpgl_arc_fit_tolerance_mm = 0.02\n",
    )
    .unwrap();
    assert!(on.voronoi);
    assert_eq!(on.voronoi_max_gap_mm, 2.5);
    assert_eq!(on.hpgl_arc_fit_tolerance_mm, 0.02);
    let again = Settings::parse(&on.to_text()).unwrap();
    assert!(again.voronoi);
    assert_eq!(again.voronoi_max_gap_mm, 2.5);
    assert_eq!(again.hpgl_arc_fit_tolerance_mm, 0.02);
}

#[test]
fn voronoi_and_forced_isolation_cannot_be_on_together() {
    let e = Settings::parse("voronoi = yes\nforced_isolation = yes\n").unwrap_err();
    assert!(
        e.contains("voronoi") && e.contains("forced_isolation"),
        "{e}"
    );
    assert!(Settings::parse("voronoi_max_gap_mm = 0.01\n").is_err());
    assert!(Settings::parse("hpgl_arc_fit_tolerance_mm = 0.0001\n").is_err());
}
