// =============================================================================
// EH3D-ISOCAM - tests/design_rules.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The rules of the edge and of the solder mask, the crib read from its JSON file and the buttons of the window, on made-up files.

use eh3d_gerberviewer::scene::{Scene, Shape};
use eh3d_isocam::config::Settings;
use eh3d_isocam::crib;
use eh3d_isocam::lang::{Lang, Msg};
use eh3d_isocam::rules::{check, Kind, MaskFiles};
use eh3d_isocam::window::Window;
use std::path::PathBuf;

fn scene(shapes: Vec<Shape>) -> Scene {
    Scene {
        shapes,
        ..Scene::default()
    }
}

fn pad(x: f64, y: f64) -> Shape {
    Shape::Rect {
        x,
        y,
        w: 2.0,
        h: 1.0,
    }
}

fn board() -> Vec<Vec<(f64, f64)>> {
    vec![vec![(0.0, 0.0), (20.0, 0.0), (20.0, 10.0), (0.0, 10.0)]]
}

#[test]
fn the_rules_are_off_until_they_are_asked_for() {
    let s = Settings::default();
    assert_eq!(s.rule_edge_clearance_mm, 0.0);
    assert_eq!(s.rule_mask_margin_mm, 0.0);
    assert_eq!(s.rule_mask_web_mm, 0.0);
    let found = check(&scene(vec![pad(0.0, 0.0)]), &[], None, &s).unwrap();
    assert!(found.findings.is_empty() && found.not_checked.is_empty());
}

#[test]
fn copper_near_the_edge_is_found_and_copper_far_from_it_is_not() {
    let mut s = Settings::default();
    s.set("rule_edge_clearance_mm", "0.5").unwrap();
    let copper = scene(vec![
        // 0.2 from the left edge
        pad(1.2, 5.0),
        pad(10.0, 5.0),
        // a disc that reaches 0.1 from the top edge
        Shape::Disc {
            x: 10.0,
            y: 9.0,
            r: 0.9,
        },
        // a track that crosses the right edge
        Shape::Stroke {
            x0: 18.0,
            y0: 3.0,
            x1: 22.0,
            y1: 3.0,
            w: 0.2,
        },
    ]);
    let found = check(&copper, &board(), None, &s).unwrap();
    assert_eq!(found.findings.len(), 3, "{:?}", found.findings);
    assert!(found.findings.iter().all(|f| f.kind == Kind::Edge));
    let no_outline = check(&copper, &[], None, &s).unwrap();
    assert!(no_outline.findings.is_empty());
    assert_eq!(no_outline.not_checked.len(), 1);
}

#[test]
fn a_mask_that_does_not_open_a_pad_by_the_margin_is_found() {
    let mut s = Settings::default();
    s.set("rule_mask_margin_mm", "0.05").unwrap();
    let pads = scene(vec![pad(5.0, 5.0), pad(10.0, 5.0), pad(15.0, 5.0)]);
    let mask = scene(vec![
        // wide enough
        Shape::Rect {
            x: 5.0,
            y: 5.0,
            w: 2.2,
            h: 1.2,
        },
        // as large as the pad: no margin
        pad(10.0, 5.0),
        // the third pad has no opening at all
    ]);
    let files = MaskFiles {
        pads: &pads,
        mask: Some(&mask),
    };
    let found = check(&pads, &[], Some(files), &s).unwrap();
    assert_eq!(found.findings.len(), 2, "{:?}", found.findings);
    assert!(found.findings.iter().all(|f| f.kind == Kind::MaskMargin));
    let none = check(&pads, &[], None, &s).unwrap();
    assert_eq!(none.not_checked.len(), 1);
}

#[test]
fn a_round_pad_in_a_round_opening_with_the_margin_passes() {
    let mut s = Settings::default();
    s.set("rule_mask_margin_mm", "0.1").unwrap();
    let disc = |r: f64| scene(vec![Shape::Disc { x: 3.0, y: 3.0, r }]);
    let (pads, mask) = (disc(0.5), disc(0.6));
    let files = MaskFiles {
        pads: &pads,
        mask: Some(&mask),
    };
    assert!(check(&pads, &[], Some(files), &s)
        .unwrap()
        .findings
        .is_empty());
}

#[test]
fn openings_with_too_little_mask_between_them_are_found() {
    let mut s = Settings::default();
    s.set("rule_mask_web_mm", "0.2").unwrap();
    let pads = scene(vec![pad(5.0, 5.0), pad(7.1, 5.0)]);
    let files = MaskFiles {
        pads: &pads,
        mask: Some(&pads),
    };
    let found = check(&pads, &[], Some(files), &s).unwrap();
    assert!(!found.findings.is_empty());
    assert!(found.findings.iter().all(|f| f.kind == Kind::MaskWeb));
}

#[test]
fn the_crib_is_read_from_its_json_file_as_from_its_table() {
    let json = "\u{feff}{\"schema_version\":2,\"next_id\":3,\"tools\":[{\"id\":1,\"name\":\"mill 0.2\",\"kind\":\"end-mill\",\"diameter_mm\":0.2,\"tip_angle_deg\":null,\"flutes\":2},{\"id\":2,\"name\":\"v\",\"kind\":\"v-bit\",\"diameter_mm\":3.0,\"tip_angle_deg\":30}],\"sheets\":[]}";
    let table =
        "id,name,kind,diameter_mm,tip_angle_deg\n1,mill 0.2,end-mill,0.2,\n2,v,v-bit,3,30\n";
    assert_eq!(crib::parse(json).unwrap(), crib::parse(table).unwrap());
    for bad in [
        "{\"tools\":[]}",
        "{\"schema_version\":3,\"tools\":[]}",
        "{\"schema_version\":1,\"tools\":[{\"id\":1,\"name\":\"v\",\"kind\":\"v-bit\",\"diameter_mm\":3}]}",
        "{\"schema_version\":1,\"tools\":[{\"id\":0,\"name\":\"m\",\"kind\":\"end-mill\",\"diameter_mm\":1}]}",
        "{\"schema_version\":1",
    ] {
        assert!(crib::parse(bad).is_err(), "{bad}");
    }
}

#[test]
fn the_buttons_of_the_window_keep_what_the_checks_and_the_report_say() {
    let layer = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/sample.gtl");
    let mut w = Window::new(Lang::En);
    assert!(!w.run_checks());
    assert!(!w.run_report());
    assert!(w.open(&layer));
    assert!(w.run_checks());
    assert!(matches!(w.told, Some((Msg::RunChecks, ref t)) if !t.is_empty()));
    assert!(w.run_report());
    assert!(matches!(w.told, Some((Msg::RunReport, ref t)) if !t.is_empty()));
}
