// =============================================================================
// EH3D-ISOCAM - tests/drill_tools.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The list of drill tools (`--drill-tools`, `drill_tools_*`): the diameters of a drill file that does not say them, never supposed. Every file here is made for the test.

use eh3d_isocam::config::Settings;
use eh3d_isocam::drill_tools::{read_drills, ToolList};
use eh3d_isocam::filetype::{detect, FileKind};
use eh3d_isocam::lang::Lang;
use eh3d_isocam::units::Unit;
use eh3d_isocam::window::{Job, Status, Window};
use std::path::Path;
use std::process::Command;

/// A drill body with no header and no definitions, in whole mils.
const BARE: &str = "T1\r\nX01000Y00500\r\nX01200Y00500\r\nT3\r\nX01400Y00900\r\nM00\r\n";

fn tmp(name: &str, content: &str) -> String {
    let path = format!("{}/{name}", env!("CARGO_TARGET_TMPDIR"));
    std::fs::write(&path, content).unwrap();
    path
}

fn settings(lines: &str) -> Settings {
    Settings::parse(lines).unwrap()
}

fn listed(name: &str, list: &str, extra: &str) -> Settings {
    let path = tmp(name, list);
    settings(&format!(
        "drill_tools = {path}\ndrill_format = mils\n{extra}"
    ))
}

#[test]
fn a_bare_drill_body_is_a_drill_file() {
    assert_eq!(detect(BARE), FileKind::Excellon);
    assert_eq!(detect("T1\nX1Y2\n"), FileKind::Unknown);
    assert_eq!(detect("T1\nG01X1Y2\nM00\n"), FileKind::Unknown);
}

#[test]
fn the_list_gives_the_diameters_by_tool_number() {
    let s = listed("plain.txt", "T01 0.8\nT03,1.2\nT05 0\n", "");
    let d = read_drills(BARE, None, &s, Lang::En).unwrap();
    let got: Vec<(u8, f64)> = d.holes.iter().map(|h| (h.tool, h.diameter_mm)).collect();
    assert_eq!(got, [(1, 0.8), (1, 0.8), (3, 1.2)]);
}

#[test]
fn columns_lines_and_units_are_those_of_the_settings() {
    // a heading to skip, words between the columns and a footer past the last line read
    let s = listed(
        "columns.txt",
        "a heading 1 2\nDrill  1 =   32 mil  2 holes\nDrill  3 =   48 mil  1 holes\nDrill  1 = 99 mil\n",
        "drill_tools_skip_lines = 1\ndrill_tools_max_lines = 2\ndrill_tools_tool_column = 2\ndrill_tools_diameter_column = 3\ndrill_tools_units = mil\n",
    );
    let d = read_drills(BARE, None, &s, Lang::En).unwrap();
    assert!((d.holes[0].diameter_mm - 0.8128).abs() < 1e-9);
    assert!((d.holes[2].diameter_mm - 1.2192).abs() < 1e-9);
}

#[test]
fn no_diameter_is_ever_supposed() {
    let fails = |name: &str, list: &str, part: &str| {
        let e = read_drills(BARE, None, &listed(name, list, ""), Lang::En).unwrap_err();
        assert!(e.contains(part), "{list}: {e}");
    };
    fails(
        "missing.txt",
        "1 0.8\n",
        "tool 3 drills 1 holes and is not in",
    );
    fails("zero.txt", "1 0.8\n3 0\n", "diameter of 0");
    fails("twice.txt", "1 0.8\n1 0.9\n3 1\n", "listed twice");
    fails("range.txt", "1 0.8\n3 80\n", "out of range");
    fails("comma.txt", "1 0,8\n3 1\n", "not a diameter");
    fails("unit.txt", "1 0.8mm 12\n3 1\n", "not a diameter");
    fails("none.txt", "1 = \n", "no diameter");
    fails("empty.txt", "no tools here\n", "no tool was found");
}

#[test]
fn a_drill_file_with_its_own_diameters_must_agree() {
    let file = "M48\nMETRIC,TZ\nT1C0.800\n%\nT1\nX1.0Y2.0\nM30\n";
    let agrees = listed("agrees.txt", "1 0.8\n", "");
    assert!(read_drills(file, None, &agrees, Lang::En).is_ok());
    let differs = listed("differs.txt", "1 1.0\n", "");
    let e = read_drills(file, None, &differs, Lang::Es).unwrap_err();
    assert!(e.contains("lista de brocas"), "{e}");
}

#[test]
fn a_tool_that_is_not_defined_is_read_in_a_declared_format_too() {
    let file = "M48\nINCH,TZ\n%\nT1\nX010000Y005000\nM30\n";
    let s = settings(&format!(
        "drill_tools = {}\nexcellon_format = 2.4\n",
        tmp("declared.txt", "1 0.6\n")
    ));
    let d = read_drills(file, None, &s, Lang::En).unwrap();
    assert_eq!(d.holes.len(), 1);
    assert!((d.holes[0].diameter_mm - 0.6).abs() < 1e-9);
}

#[test]
fn the_settings_are_written_and_read_back_and_a_column_of_0_is_refused() {
    let s = settings("drill_tools = a.txt\ndrill_tools_units = inch\ndrill_tools_skip_lines = 7\ndrill_tools_max_lines = 16\ndrill_tools_tool_column = 2\ndrill_tools_diameter_column = 3\n");
    assert_eq!(Settings::parse(&s.to_text()).unwrap(), s);
    assert!(Settings::parse("drill_tools_tool_column = 0\n").is_err());
    assert!(ToolList::parse("", &s, Lang::En).is_err());
}

#[test]
fn the_command_writes_the_diameters_and_refuses_a_list_that_does_not_fit() {
    let input = tmp("job.drl", BARE);
    let good = tmp("good.txt", "1 0.8\n3 1.2\n");
    let short = tmp("short.txt", "1 0.8\n");
    let out = format!("{}/written.ncd", env!("CARGO_TARGET_TMPDIR"));
    let _ = std::fs::remove_file(&out);
    let run = |list: &str| {
        Command::new(env!("CARGO_BIN_EXE_eh3d-isocam"))
            .args(["drills", &input, &out, "--drill-format", "mils"])
            .args(["--drill-tools", list])
            .env("LANG", "en")
            .env_remove("LC_ALL")
            .env_remove("LC_MESSAGES")
            .output()
            .expect("the program runs")
    };
    let refused = run(&short);
    assert!(!refused.status.success());
    assert!(!std::path::Path::new(&out).exists());
    let done = run(&good);
    assert!(done.status.success(), "{:?}", done);
    let written = std::fs::read_to_string(&out).unwrap();
    assert!(
        written.contains("T1C0.0315") && written.contains("T3C0.0472"),
        "{written}"
    );
}

/// A window that already reads the whole mils of `BARE`.
fn mils_window() -> Window {
    let mut w = Window::new(Lang::En);
    w.set_drill_format(settings("drill_format = mils").drill_format);
    w
}

#[test]
fn the_window_reads_the_refused_drill_file_again_with_the_chosen_list() {
    let drills = tmp("window.drl", BARE);
    let short = tmp("window-short.txt", "T1 0.8\n");
    let list = tmp("window-list.txt", "T1 0.8\nT3 1.2\n");
    let diameters = |w: &Window| -> Vec<f64> {
        let d = w.drills.as_ref().expect("holes");
        d.holes.iter().map(|h| h.diameter_mm).collect()
    };
    let mut w = mils_window();
    // a list that leaves a tool out: the drill file is refused with it
    assert!(w.load_drill_tools(Path::new(&short)));
    assert!(!w.run_job(Job::OpenDrills, Path::new(&drills)));
    assert!(w.drills.is_none());
    // picking a list shows it first: nothing is read again until it is loaded
    assert!(w.run_job(Job::OpenDrillTools, Path::new(&list)));
    assert!(w.drills.is_none());
    assert!(w.confirm_drill_tools());
    assert!(w.tool_preview.is_none());
    assert_eq!(
        w.open_name(Job::OpenDrillTools).as_deref(),
        Some("window-list.txt")
    );
    assert_eq!(diameters(&w), [0.8, 0.8, 1.2]);
    // without a list the holes have no diameter: none is kept from the list before
    w.clear_drill_tools();
    assert_eq!(diameters(&w), [0.0, 0.0, 0.0]);
    // a list that does not fit the open drill file takes its holes away, and a better one brings them back
    assert!(w.load_drill_tools(Path::new(&short)));
    assert!(w.drills.is_none());
    assert!(w.status.is_problem());
    assert!(w.load_drill_tools(Path::new(&list)));
    assert_eq!(diameters(&w), [0.8, 0.8, 1.2]);
}

#[test]
fn the_window_keeps_the_list_it_had_when_another_cannot_be_read() {
    let good = tmp("window-good.txt", "T1 0.8\n");
    let bad = tmp("window-bad.txt", "nothing here\n");
    let mut w = mils_window();
    assert!(w.load_drill_tools(Path::new(&good)));
    assert_eq!(w.status, Status::ToolListLoaded(1));
    assert!(!w.load_drill_tools(Path::new(&bad)));
    assert!(w.status.is_problem());
    assert_eq!(
        w.open_name(Job::OpenDrillTools).as_deref(),
        Some("window-good.txt")
    );
    w.clear_drill_tools();
    assert_eq!(w.open_name(Job::OpenDrillTools), None);
}

#[test]
fn the_preview_reads_the_list_with_the_columns_and_units_chosen_before_it_is_loaded() {
    let drills = tmp("preview.drl", BARE);
    // a word, the tool number and the diameter in mils
    let list = tmp("preview.txt", "size tool mil\nDrill 1 32\nDrill 3 48\n");
    let mut w = mils_window();
    assert!(w.run_job(Job::OpenDrills, Path::new(&drills)));
    assert!(w.run_job(Job::OpenDrillTools, Path::new(&list)));
    let p = w.tool_preview.as_ref().expect("the preview");
    assert_eq!(p.lines, ["size tool mil", "Drill 1 32", "Drill 3 48"]);
    // the columns of the settings (1 and 2) find no tool here
    assert!(p.read.is_err(), "{:?}", p.read);
    assert!(!w.confirm_drill_tools());
    assert!(w.tool_preview.is_some());
    assert_eq!(w.open_name(Job::OpenDrillTools), None);
    w.set_preview_columns(Unit::Mil, 2, 3);
    let read = w.tool_preview.as_ref().unwrap().read.clone().unwrap();
    assert_eq!(read.iter().map(|r| r.0).collect::<Vec<_>>(), [1, 3]);
    assert!((read[0].1 - 0.8128).abs() < 1e-9 && (read[1].1 - 1.2192).abs() < 1e-9);
    assert!(w.confirm_drill_tools(), "{:?}", w.status);
    let d = w.drills.as_ref().unwrap();
    assert!((d.holes[2].diameter_mm - 1.2192).abs() < 1e-9);
    // the next list is looked at with what was chosen, and leaving it changes nothing
    assert!(w.run_job(Job::OpenDrillTools, Path::new(&list)));
    let p = w.tool_preview.as_ref().unwrap();
    assert_eq!(
        (p.units, p.tool_column, p.diameter_column),
        (Unit::Mil, 2, 3)
    );
    w.set_preview_columns(Unit::Mm, 0, 1000);
    let p = w.tool_preview.as_ref().unwrap();
    assert_eq!((p.tool_column, p.diameter_column), (1, 100));
    w.cancel_drill_tools();
    assert!(w.tool_preview.is_none());
    assert_eq!(
        w.open_name(Job::OpenDrillTools).as_deref(),
        Some("preview.txt")
    );
    let d = w.drills.as_ref().unwrap();
    assert!((d.holes[2].diameter_mm - 1.2192).abs() < 1e-9);
}

#[test]
fn the_preview_says_why_in_the_language_of_the_window() {
    let list = tmp("preview-empty.txt", "nothing here\n");
    let mut w = mils_window();
    assert!(w.preview_drill_tools(Path::new(&list)));
    let english = w.tool_preview.as_ref().unwrap().read.clone().unwrap_err();
    for lang in Lang::ALL {
        w.lang = lang;
        w.refresh_preview_language();
        let why = w.tool_preview.as_ref().unwrap().read.clone().unwrap_err();
        assert_eq!(why == english, lang == Lang::En, "{why}");
    }
    assert!(!w.preview_drill_tools(Path::new("/no/such/list.txt")));
    assert!(w.status.is_problem());
}
