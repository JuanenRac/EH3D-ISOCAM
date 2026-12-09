// =============================================================================
// EH3D-ISOCAM - tests/window_checks.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The checks and the report of the job in the window, without a screen: the same findings as the command line, in the language of the window. The window has not been looked at on a
//! screen, and the buttons that call these are not written yet.

use eh3d_isocam::crib;
use eh3d_isocam::lang::Lang;
use eh3d_isocam::window::{Status, Window};
use std::path::PathBuf;

fn sample() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/sample.gtl")
}

fn table() -> Vec<crib::CribTool> {
    let text = std::fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/crib.csv"),
    )
    .unwrap();
    crib::parse_csv(&text).unwrap()
}

#[test]
fn the_window_runs_check_drc_and_preview() {
    let mut w = Window::new(Lang::En);
    // nothing is open: nothing to check, and the window says so
    assert!(w.checks_text().is_none());
    assert_eq!(w.status, Status::NoLayer);
    assert!(w.open(&sample()));
    // the check and the design rules of the command line
    assert_eq!(w.checks_text().as_deref(), Some("Checks: nothing found"));
    // the picture of the paths over the copper is what `preview` draws
    assert!(w.compute());
    assert!(!w.passes.is_empty() && !w.view.drawing.shapes.is_empty());
    // the report of the job, with its tools set against the table of the crib
    let text = w.report_text(Some(&table())).unwrap();
    assert!(text.contains("crib tool 1 (End mill 0.2 mm)"), "{text}");
    assert!(text.contains("Nothing found before the job"), "{text}");
}

#[test]
fn the_checks_and_the_report_follow_the_language_and_the_parameters_of_the_window() {
    let mut w = Window::new(Lang::De);
    assert!(w.open(&sample()));
    assert_eq!(
        w.checks_text().as_deref(),
        Some("Prüfungen: nichts gefunden")
    );
    assert!(w.report_text(None).unwrap().starts_with("Auftrag: "));
    // a tool the crib does not have is told after the parameters change
    w.lang = Lang::Es;
    let i = w
        .fields
        .iter()
        .position(|f| f.key == "fine_tool_mm")
        .unwrap();
    w.set_field(i, "0.15".to_string());
    let text = w.report_text(Some(&table())).unwrap();
    assert!(
        text.contains("el almacén no tiene ninguna que corte ese ancho"),
        "{text}"
    );
    assert!(text.contains("1 avisos antes del trabajo"), "{text}");
    // a value that cannot be used is told by the status and nothing is made of it
    w.set_field(i, "wide".to_string());
    assert!(w.report_text(None).is_none());
    assert!(matches!(w.status, Status::BadValue { .. }));
}

#[test]
fn the_arcs_are_a_parameter_of_the_window_and_the_report_tells_the_saving() {
    let mut w = Window::new(Lang::En);
    assert!(w.open(&sample()));
    let i = w
        .fields
        .iter()
        .position(|f| f.key == "arc_fit_tolerance_mm")
        .expect("the parameter is in the window");
    assert_eq!(w.fields[i].text, "0");
    w.set_field(i, "0.01".to_string());
    let text = w.report_text(None).unwrap();
    assert!(text.contains(" are arcs"), "{text}");
    assert!(
        text.contains("moves instead of") && text.contains("arcs fitted within 0.01 mm"),
        "{text}"
    );
}

/// A layer that stops with no end of file: the reader doubts it was read whole.
const CUT_SHORT: &str = "%FSLAX24Y24*%\n%MOMM*%\n%ADD10C,0.3*%\nD10*\nX00000Y00000D02*\nX50000Y00000D01*\nX00000Y50000D02*\nX50000Y50000D01*\n";

#[test]
fn the_window_refuses_a_layer_that_may_be_cut_short_unless_the_box_is_ticked() {
    let dir = tempfile::tempdir().unwrap();
    let layer = dir.path().join("cut.gtl");
    std::fs::write(&layer, CUT_SHORT).unwrap();
    let out = dir.path().join("cut.nc");
    let mut w = Window::new(Lang::En);
    assert!(w.open(&layer), "{:?}", w.status);
    assert!(matches!(w.status, Status::Unchecked(_)), "{:?}", w.status);
    assert!(w.status.is_problem());
    assert!(!w.export(&out));
    assert!(matches!(w.status, Status::Unchecked(_)), "{:?}", w.status);
    assert!(!out.exists(), "nothing is written");
    w.set_force(true);
    assert!(w.export(&out), "{:?}", w.status);
    assert!(out.exists());
}

#[test]
fn the_window_writes_a_layer_that_was_read_whole() {
    let dir = tempfile::tempdir().unwrap();
    let layer = dir.path().join("whole.gtl");
    std::fs::write(&layer, format!("{CUT_SHORT}M02*\n")).unwrap();
    let out = dir.path().join("whole.nc");
    let mut w = Window::new(Lang::En);
    assert!(w.open(&layer), "{:?}", w.status);
    assert!(w.export(&out), "{:?}", w.status);
    assert!(out.exists());
}

#[test]
fn the_window_refuses_when_the_drill_file_leaves_a_slot_out_unless_the_box_is_ticked() {
    let dir = tempfile::tempdir().unwrap();
    let layer = dir.path().join("whole.gtl");
    std::fs::write(&layer, format!("{CUT_SHORT}M02*\n")).unwrap();
    let drills = dir.path().join("slot.drl");
    std::fs::write(
        &drills,
        "M48\nMETRIC,TZ\nT01C0.8\n%\nT01\nX20.0Y20.0\nX22.0Y20.0G85X24.0Y20.0\nM30\n",
    )
    .unwrap();
    let out = dir.path().join("slot.nc");
    let mut w = Window::new(Lang::En);
    assert!(w.open(&layer), "{:?}", w.status);
    assert!(w.open_drills(&drills), "{:?}", w.status);
    assert!(!w.export(&out));
    assert!(matches!(w.status, Status::Unchecked(_)), "{:?}", w.status);
    assert!(!out.exists(), "nothing is written");
    w.set_force(true);
    assert!(w.export(&out), "{:?}", w.status);
}

#[test]
fn the_refusal_of_the_window_is_told_in_the_eight_languages() {
    let st = Status::Unchecked("the layer file may be cut short".to_string());
    let mut seen = std::collections::HashSet::new();
    for l in Lang::ALL {
        let text = st.text(l);
        assert!(text.contains("the layer file may be cut short"), "{text}");
        assert!(!text.contains("{0}"), "{text}");
        assert!(
            !text.contains("--force"),
            "the window has a box, not a flag: {text}"
        );
        seen.insert(text);
    }
    assert_eq!(seen.len(), 8);
}

#[test]
fn the_window_refuses_the_drill_file_with_a_slot_left_out_unless_the_box_is_ticked() {
    let dir = tempfile::tempdir().unwrap();
    let drills = dir.path().join("slot.drl");
    std::fs::write(
        &drills,
        "M48\nMETRIC,TZ\nT01C0.8\n%\nT01\nX20.0Y20.0\nX22.0Y20.0G85X24.0Y20.0\nM30\n",
    )
    .unwrap();
    let out = dir.path().join("holes.ncd");
    let mut w = Window::new(Lang::En);
    assert!(w.open_drills(&drills), "{:?}", w.status);
    assert!(!w.export_drills(&out));
    assert!(matches!(w.status, Status::Unchecked(_)), "{:?}", w.status);
    assert!(!out.exists(), "nothing is written");
    w.set_force(true);
    assert!(w.export_drills(&out), "{:?}", w.status);
    assert!(out.exists());
}

#[test]
fn the_window_refuses_the_mask_openings_of_a_layer_that_may_be_cut_short() {
    let dir = tempfile::tempdir().unwrap();
    let layer = dir.path().join("pads.gtl");
    std::fs::write(
        &layer,
        "%FSLAX24Y24*%\n%MOMM*%\n%ADD10C,1.0*%\nD10*\nX00000Y00000D03*\nX50000Y00000D03*\n",
    )
    .unwrap();
    let out = dir.path().join("mask.gts");
    let mut w = Window::new(Lang::En);
    assert!(w.open(&layer), "{:?}", w.status);
    assert!(!w.export_mask(&out));
    assert!(matches!(w.status, Status::Unchecked(_)), "{:?}", w.status);
    assert!(!out.exists(), "nothing is written");
    w.set_force(true);
    assert!(w.export_mask(&out), "{:?}", w.status);
}
